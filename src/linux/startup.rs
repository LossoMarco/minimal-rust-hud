//! Avvio insieme alla sessione grafica: un file nella cartella che tutti gli ambienti leggono all'accesso.
use std::{fs, io, path::PathBuf};

fn file() -> PathBuf { super::config_dir().join("autostart/minimal-rust-hud.desktop") }
pub fn is_on() -> bool { file().exists() }
/// Nel percorso alcuni segni hanno un significato loro e vanno protetti.
fn entry(exe: &str) -> String {
    let exe: String = exe.chars().flat_map(|c| match c { '"' | '`' | '$' | '\\' => vec!['\\', '\\', c], '%' => vec!['%', '%'], c => vec![c] }).collect();
    format!("[Desktop Entry]\nType=Application\nName=Minimal Rust HUD\nExec=\"{exe}\" --avvio\nTerminal=false\nX-GNOME-Autostart-enabled=true\n")
}
pub fn set(on: bool) -> io::Result<()> {
    let f = file();
    if !on { return fs::remove_file(f) }
    fs::create_dir_all(f.parent().unwrap_or(&f))?;
    fs::write(f, entry(&crate::update::me().ok_or(io::ErrorKind::NotFound)?.to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percorso_protetto() {
        assert!(entry("/home/io/i miei/hud").contains("Exec=\"/home/io/i miei/hud\" --avvio\n"));
        assert!(entry("/a$b/50%").contains(r#"Exec="/a\\$b/50%%" --avvio"#));
    }
}
