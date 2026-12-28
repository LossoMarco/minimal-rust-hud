//! Avvio con Windows: una copia in Programmi (modificabile solo da amministratori) lanciata dall'Utilità di pianificazione.
//! La chiave "Esecuzione automatica" non basta: chiederebbe la conferma di amministratore a ogni accesso.
use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::{Authorization::ConvertSidToStringSidW, *};
use windows::Win32::System::{Com::CoTaskMemFree, Threading::*};
use windows::Win32::UI::Shell::*;

const TASK: &str = "HUD";

fn known(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s.map(PathBuf::from)
    }
}
fn folder() -> Option<PathBuf> { known(&FOLDERID_ProgramFiles).map(|p| p.join("HUD")) }
/// La definizione dell'attività resta accanto alla copia: se c'è, l'avvio automatico è attivo.
fn definition() -> Option<PathBuf> { folder().map(|p| p.join("avvio.xml")) }
pub fn is_on() -> bool { definition().is_some_and(|p| p.exists()) }

/// Codice dell'utente attuale, valido anche con account di dominio o aziendali.
fn sid() -> Option<String> {
    unsafe {
        let mut t = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).ok()?;
        let (mut b, mut n) = ([0u64; 32], 0);
        let r = GetTokenInformation(t, TokenUser, Some(b.as_mut_ptr() as _), size_of_val(&b) as u32, &mut n);
        let _ = CloseHandle(t);
        r.ok()?;
        let mut s = PWSTR::null();
        ConvertSidToStringSidW((*(b.as_ptr() as *const TOKEN_USER)).User.Sid, &mut s).ok()?;
        let out = s.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(s.0 as _)));
        out
    }
}
fn xml(sid: &str, exe: &str) -> String {
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
    format!(r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts the gaming HUD at sign-in.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{sid}</UserId><Delay>PT5S</Delay></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{exe}</Command><Arguments>--avvio</Arguments></Exec></Actions>
</Task>
"#)
}
fn schtasks(args: &[&str]) -> std::result::Result<(), String> {
    let exe = known(&FOLDERID_System).ok_or("system folder not found")?.join("schtasks.exe");
    let o = Command::new(exe).args(args).creation_flags(CREATE_NO_WINDOW.0).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(()) } else { Err(format!("Task Scheduler: code {}", o.status.code().unwrap_or(-1))) }
}

/// Attiva o disattiva; servono i permessi di amministratore.
pub fn set(on: bool) -> std::result::Result<(), String> {
    let (dir, def) = (folder().ok_or("Program Files not found")?, definition().ok_or("Program Files not found")?);
    let (exe, me) = (dir.join("hud.exe"), std::env::current_exe().map_err(|e| e.to_string())?);
    if on {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        if me != exe { fs::copy(&me, &exe).map_err(|e| e.to_string())?; }
        let text = xml(&sid().ok_or("unknown user")?, &exe.to_string_lossy());
        let bytes: Vec<u8> = std::iter::once(0xfeff).chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect();
        fs::write(&def, bytes).map_err(|e| e.to_string())?;
        let r = schtasks(&["/Create", "/TN", TASK, "/XML", &def.to_string_lossy(), "/F"]);
        if r.is_err() { let _ = fs::remove_file(&def); }
        r
    } else {
        // Se l'attività è già stata tolta a mano va bene lo stesso.
        if schtasks(&["/Query", "/TN", TASK]).is_ok() { schtasks(&["/Delete", "/TN", TASK, "/F"])? }
        fs::remove_file(&def).map_err(|e| e.to_string())?;
        if me != exe { let _ = fs::remove_file(&exe); let _ = fs::remove_dir(&dir); }
        Ok(())
    }
}
/// Aperta una versione più recente di quella in Programmi: la si aggiorna, così al prossimo avvio parte quella nuova.
pub fn update() {
    let (Some(dir), Ok(me)) = (folder(), std::env::current_exe()) else { return };
    let exe = dir.join("hud.exe");
    let time = |p: &PathBuf| fs::metadata(p).and_then(|m| m.modified()).ok();
    if is_on() && me != exe && time(&me) > time(&exe) { let _ = fs::copy(&me, &exe); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definizione_attivita() {
        let s = sid().unwrap();
        assert!(s.starts_with("S-1-"), "{s}");
        let x = xml(&s, r"C:\A & B\hud.exe");
        assert!(x.contains(r"C:\A &amp; B\hud.exe") && x.matches(&s).count() == 2 && x.contains("HighestAvailable"));
        assert!(folder().unwrap().ends_with("HUD"));
    }
}
