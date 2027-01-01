//! Aggiornamenti: una volta al giorno si chiede a GitHub qual è l'ultima versione. Si scarica e si installa solo se l'utente dice di sì.
//! Il file si controlla con l'impronta SHA-256 pubblicata insieme alla versione; non si manda nessun dato, solo la richiesta.
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::{mpsc::{channel, Receiver}, OnceLock}, time::{SystemTime, UNIX_EPOCH}};
use crate::sys::web::{fetch, sha256, FILE, MAGIC};

pub const NOW: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "LossoMarco/minimal-rust-hud";
/// Oltre questa misura non è il nostro programma.
pub const MOST: usize = 32 << 20;

/// Una versione pubblicata: numero e impronta del programma per questo sistema.
#[derive(Clone, PartialEq, Debug)]
pub struct News { pub version: String, hash: String }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Step { #[default] Ask, Load(u32), Failed }
enum Word { Latest(Option<News>), Load(u32), Done(bool) }
#[derive(Default)]
pub struct Updater { pub news: Option<News>, pub step: Step, rx: Option<Receiver<Word>>, wait: u32 }

/// Dove sta questo programma. Si guarda una volta all'avvio: in Linux, dopo lo scambio, il sistema indica quello vecchio messo da parte.
pub fn me() -> Option<&'static Path> { static ME: OnceLock<Option<PathBuf>> = OnceLock::new(); ME.get_or_init(|| std::env::current_exe().ok()).as_deref() }
/// Giorni dal 1970.
pub fn today() -> u32 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as u32) }
/// Pagina della versione, per chi vuole leggere cosa cambia o scaricarla a mano.
pub fn page(v: &str) -> String { format!("https://github.com/{REPO}/releases/tag/v{v}") }

/// Numeri di una versione; quella di prova (`0.3.0-beta.1`) viene prima di quella definitiva.
fn number(v: &str) -> Option<([u32; 3], bool)> {
    let (n, pre) = v.split_once('-').map_or((v, false), |x| (x.0, true));
    let mut p = n.split('.').map(|x| x.parse().ok().filter(|_| x.len() < 6));
    let r = [p.next()??, p.next()??, p.next()??];
    p.next().is_none().then_some((r, !pre))
}
fn newer(a: &str, b: &str) -> bool { matches!((number(a), number(b)), (Some(a), Some(b)) if a > b) }
/// Legge la risposta di GitHub. Dentro un testo le virgolette hanno sempre la barra davanti: queste ricerche trovano solo i campi veri.
fn read(json: &str) -> Option<News> {
    // A seconda di come si chiede, GitHub mette o no uno spazio dopo i due punti.
    let json = &json.replace("\": ", "\":");
    let field = |s: &str, k: &str| { let i = s.find(k)? + k.len(); Some(s[i..].split('"').next()?.to_string()) };
    let version = field(json, "\"tag_name\":\"")?.strip_prefix('v')?.to_string();
    number(&version)?;
    let file = &json[json.find(&format!("\"name\":\"{FILE}\""))? + 8..];
    // L'impronta deve essere di questo file, non di quello dopo.
    let file = &file[..file.find("\"browser_download_url\"")?];
    let hash = field(file, "\"digest\":\"sha256:")?;
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| News { version, hash: hash.to_lowercase() })
}
/// Mette `data` al posto di `exe`, anche mentre è in funzione: Windows lascia rinominare un programma aperto, non sovrascriverlo.
fn swap(exe: &Path, data: &[u8]) -> io::Result<()> {
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    let write = || -> io::Result<()> { 
        let mut f = fs::File::create(&new)?;
        // In Linux anche il permesso di essere avviato sta nel file.
        #[cfg(unix)]
        f.set_permissions(fs::metadata(exe)?.permissions())?;
        f.write_all(data)?;
        f.sync_all()
    };
    let put = || -> io::Result<()> {
        write()?;
        let _ = fs::remove_file(&old);
        fs::rename(exe, &old)?;
        // Se qualcosa va storto torna quello di prima.
        fs::rename(&new, exe).inspect_err(|_| { let _ = fs::rename(&old, exe); })
    };
    put().inspect_err(|_| { let _ = fs::remove_file(&new); })
}
/// Toglie la versione di prima, lasciata accanto dall'ultimo aggiornamento.
pub fn clean() { if let Some(p) = me() { let _ = fs::remove_file(p.with_extension("old")); } }

impl Updater {
    fn run(&mut self, f: impl FnOnce(&dyn Fn(Word)) + Send + 'static) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let _ = std::thread::Builder::new().name("aggiornamento".into()).spawn(move || f(&|w| { let _ = tx.send(w); }));
    }
    /// Un controllo al giorno, `checked` è l'ultimo riuscito. Senza rete si riprova dopo un'ora.
    pub fn check(&mut self, checked: u32) {
        self.wait = self.wait.saturating_sub(1);
        if self.rx.is_some() || self.wait > 0 || checked == today() { return }
        self.wait = 3600;
        self.run(|say| say(Word::Latest(fetch("api.github.com", &format!("/repos/{REPO}/releases/latest"), |_| {}).and_then(|b| read(&String::from_utf8_lossy(&b))))));
    }
    /// Si ricontrolla subito, per esempio quando si riaccende l'opzione.
    pub fn soon(&mut self) { self.wait = 0 }
    /// Risposte arrivate. `Some(true)`: controllo riuscito; `Some(false)`: qualcosa da ridisegnare; il secondo campo dice che il programma nuovo è al suo posto.
    pub fn listen(&mut self, skip: &str) -> (Option<bool>, bool) {
        let (mut seen, mut done) = (None, false);
        while let Some(w) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            seen = seen.or(Some(false));
            match w {
                Word::Latest(n) => { self.rx = None; if let Some(n) = n { seen = Some(true); if newer(&n.version, NOW) && n.version != skip { self.news = Some(n); self.step = Step::Ask } } }
                Word::Load(p) => self.step = Step::Load(p),
                Word::Done(ok) => { self.rx = None; done = ok; if !ok { self.step = Step::Failed } }
            }
        }
        (seen, done)
    }
    /// L'utente ha detto di sì: scarica, controlla, sostituisce.
    pub fn install(&mut self) {
        let (Some(n), None) = (self.news.clone(), &self.rx) else { return };
        self.step = Step::Load(0);
        self.run(move |say| {
            let last = std::cell::Cell::new(0);
            let data = fetch("github.com", &format!("/{REPO}/releases/download/v{}/{FILE}", n.version), |p| if last.replace(p) != p { say(Word::Load(p)) });
            let good = data.filter(|d| d.starts_with(MAGIC) && sha256(d).as_deref() == Some(n.hash.as_str()));
            say(Word::Done(good.zip(me()).is_some_and(|(d, exe)| swap(exe, &d).is_ok())));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versioni() {
        for (a, b) in [("0.3.1", "0.3.0"), ("0.10.0", "0.9.9"), ("1.0.0", "0.99.99"), ("0.3.0", "0.3.0-beta.1"), ("0.3.1-beta.1", "0.3.0")] { assert!(newer(a, b) && !newer(b, a), "{a} {b}") }
        for x in ["0.3", "0.3.0.1", "", "a.b.c", "0.3.x", "0.3.9999999", "../0.3.0"] { assert!(number(x).is_none() && !newer(x, "0.0.1"), "{x}") }
        assert!(!newer("0.3.0", "0.3.0") && number(NOW).is_some());
    }
    #[test]
    fn risposta_di_github() {
        let h = "7197f9afde5453c08bf7f5bb23adbbfe50372ffbf585c40a57c0b25e7529da88";
        let json = |tag: &str, first: &str, body: &str| format!(r#"{{"url":"x","tag_name":"{tag}","name":"Minimal Rust HUD","assets":[{first}{{"name":"{FILE}","label":null,"uploader":{{"login":"a"}},"size":1403392,"digest":"sha256:{h}","browser_download_url":"https://github.com/x/hud.exe"}}],"body":"{body}"}}"#);
        let want = Some(News { version: "0.3.1".into(), hash: h.into() });
        assert_eq!(read(&json("v0.3.1", "", "Novità")), want);
        assert_eq!(read(&json("v0.3.1", "", "Novità").replace("\":", "\": ").replace(",\"", ",\n  \"")), want);
        // Un altro file prima, e un testo che prova a confondere.
        let other = format!(r#"{{"name":"note.txt","digest":"sha256:{}","browser_download_url":"y"}},"#, "0".repeat(64));
        assert_eq!(read(&json("v0.3.1", &other, r#"\"tag_name\":\"v9.9.9\" \"name\":\"hud.exe\" \"digest\":\"sha256:00\""#)), want);
        // Senza impronta, o con una versione strana, non si propone niente.
        assert_eq!((read(&json("v0.3.1", "", "").replace("sha256:", "md5:")), read(&json("v0.3.1/../x", "", "")), read(&json("0.3.1", "", "")), read(""), read("{\"message\":\"rate limit\"}")), (None, None, None, None, None));
        assert_eq!(read(&json("v0.3.1", "", "").replace(&format!(r#","digest":"sha256:{h}""#), "")), None);
    }
    /// GitHub vero, con la richiesta vera: `cargo test -- --ignored`. Serve la rete e una versione pubblicata che abbia il nostro file.
    #[test]
    #[ignore]
    fn github_vero() {
        let b = fetch("api.github.com", &format!("/repos/{REPO}/releases/latest"), |_| {}).expect("nessuna risposta");
        assert!(read(&String::from_utf8_lossy(&b)).is_some_and(|n| !newer("0.5.0", &n.version)));
    }
    #[test]
    fn impronta() { assert_eq!(sha256(b"abc").as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")) }
    /// Il file nuovo prende il posto del vecchio, che resta accanto; se non si può, non cambia niente.
    #[test]
    fn scambio() {
        let d = std::env::temp_dir().join(format!("hud-scambio-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let exe = d.join("hud.exe");
        fs::write(&exe, b"uno").unwrap();
        #[cfg(unix)]
        fs::set_permissions(&exe, std::os::unix::fs::PermissionsExt::from_mode(0o750)).unwrap();
        for (new, old) in [("due", "uno"), ("tre", "due")] {
            swap(&exe, new.as_bytes()).unwrap();
            assert_eq!((fs::read_to_string(&exe).unwrap(), fs::read_to_string(d.join("hud.old")).unwrap(), fs::read_dir(&d).unwrap().count()), (new.into(), old.into(), 2));
        }
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&exe).unwrap().permissions()) & 0o777, 0o750);
        fs::remove_file(&exe).unwrap();
        assert!(swap(&exe, b"quattro").is_err() && !d.join("hud.new").exists() && !exe.exists());
        fs::remove_dir_all(&d).unwrap();
    }
}
