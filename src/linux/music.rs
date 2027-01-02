//! Spotify in Linux: risponde a MPRIS, il modo comune con cui lì si comandano i programmi che suonano. La copertina sta in rete, quindi non si prende.
use super::dbus::{self, Arg};
use crate::music::{Cmd, Song};
use std::time::Instant;

const WHO: &str = "org.mpris.MediaPlayer2.spotify";
const PATH: &str = "/org/mpris/MediaPlayer2";
const FACE: &str = "org.mpris.MediaPlayer2.Player";

#[derive(Default)]
pub struct Player;
impl Player {
    pub fn read(&mut self) -> Option<Song> { parse(&dbus::call(WHO, PATH, "org.freedesktop.DBus.Properties", "GetAll", &[Arg::S(FACE)])?) }
    pub fn send(&mut self, c: Cmd) { dbus::call(WHO, PATH, FACE, match c { Cmd::Toggle => "PlayPause", Cmd::Back => "Previous", Cmd::Next => "Next" }, &[]); }
}
fn parse(b: &[u8]) -> Option<Song> {
    let v = dbus::value(b, "a{sv}")?;
    let m = v.get("Metadata")?;
    let text = |k| m.get(k).map(|v| v.text()).unwrap_or_default();
    let secs = |v: Option<&dbus::Val>| v.and_then(|v| v.num()).map_or(0.0, |n| (n as f64 / 1e6) as f32).max(0.0);
    let title = text("xesam:title");
    if title.trim().is_empty() { return None }
    Some(Song { title, artist: text("xesam:artist"), playing: v.get("PlaybackStatus")?.text() == "Playing", cover: None, pos: secs(v.get("Position")), len: secs(m.get("mpris:length")), at: Instant::now(), quiet: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::dbus::tests::{dict, txt};
    #[test]
    fn risposta_di_spotify() {
        let list = |v: &[&str]| { let mut b = vec![]; for s in v { while b.len() % 4 != 0 { b.push(0) } b.extend(txt(s)) } [(b.len() as u32).to_le_bytes().to_vec(), b].concat() };
        let meta = dict(&[("mpris:trackid", "o", txt("/com/spotify/track/1")), ("mpris:length", "t", 232_000_000u64.to_le_bytes().to_vec()), ("xesam:artist", "as", list(&["Nora Vale", "Un Altro"])), ("xesam:autoRating", "d", vec![0; 8]), ("xesam:title", "s", txt("Luci di mezzanotte"))]);
        // Il contenuto di un dizionario comincia sempre a un multiplo di otto: dopo la lunghezza può servire spazio.
        let all = |status: &str| { let mut b = dict(&[("PlaybackStatus", "s", txt(status)), ("Position", "x", 134_000_000i64.to_le_bytes().to_vec())]); while b.len() % 8 != 0 { b.push(0) } b.extend(txt("Metadata")); b.extend([5, b'a', b'{', b's', b'v', b'}', 0]); while b.len() % 4 != 0 { b.push(0) } b.extend(&meta[..4]); while b.len() % 8 != 0 { b.push(0) } b.extend(&meta[8..]); let n = b.len() as u32 - 8; b[..4].copy_from_slice(&n.to_le_bytes()); b };
        let s = parse(&all("Playing")).unwrap();
        assert_eq!((s.title.as_str(), s.artist.as_str(), s.playing, s.pos, s.len), ("Luci di mezzanotte", "Nora Vale, Un Altro", true, 134.0, 232.0));
        assert!(!parse(&all("Paused")).unwrap().playing);
        assert!(parse(&dict(&[("PlaybackStatus", "s", txt("Stopped"))])).is_none());
    }
}
