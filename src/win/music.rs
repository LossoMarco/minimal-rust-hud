//! Spotify in Windows: lo stesso elenco da cui si comandano i tasti multimediali. Gli altri programmi che suonano si ignorano.
use crate::music::{Cmd, Pic, Song};
use std::{sync::Arc, time::{Instant, SystemTime, UNIX_EPOCH}};
use windows::core::*;
use windows::Media::Control::*;
use windows::Win32::System::{Com::{CoInitializeEx, IStream, COINIT_MULTITHREADED}, WinRT::CreateStreamOverRandomAccessStream};

#[derive(Default)]
pub struct Player { man: Option<GlobalSystemMediaTransportControlsSessionManager>, retry: u32, cover: Option<(String, Option<Arc<Pic>>)>, tries: u32 }
impl Player {
    fn session(&mut self) -> Option<GlobalSystemMediaTransportControlsSession> {
        if self.man.is_none() {
            // Nelle versioni di Windows che non ce l'hanno si riprova di rado.
            self.retry = self.retry.wrapping_add(1);
            if self.retry % 30 != 1 { return None }
            unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
            self.man = GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|r| r.join()).ok();
        }
        let all = self.man.as_ref()?.GetSessions().inspect_err(|_| self.man = None).ok()?;
        all.into_iter().find(|s| s.SourceAppUserModelId().is_ok_and(|n| n.to_string_lossy().to_lowercase().contains("spotify")))
    }
    pub fn read(&mut self) -> Option<Song> {
        let s = self.session()?;
        let info = s.TryGetMediaPropertiesAsync().and_then(|r| r.join()).ok()?;
        let (title, artist) = (info.Title().ok()?.to_string_lossy(), info.Artist().unwrap_or_default().to_string_lossy());
        if title.trim().is_empty() { return None }
        let key = format!("{title}\n{artist}");
        if self.cover.as_ref().is_none_or(|c| c.0 != key) { (self.cover, self.tries) = (Some((key, None)), 0) }
        // La copertina arriva un attimo dopo il titolo: si riprova per qualche secondo.
        if let Some((_, c @ None)) = &mut self.cover { if self.tries < 8 { self.tries += 1; *c = cover(&info).ok().map(Arc::new) } }
        let playing = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).ok() == Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
        let (mut pos, mut len) = (0.0, 0.0);
        if let Ok(t) = s.GetTimelineProperties() {
            let secs = |t: i64| t as f32 / 1e7;
            let (from, to, at) = (t.StartTime().map_or(0, |t| t.duration), t.EndTime().map_or(0, |t| t.duration), t.Position().map_or(0, |t| t.duration));
            (pos, len) = (secs(at - from), secs(to - from).max(0.0));
            // Windows dice dov'era all'ultimo aggiornamento: se suona, da allora è andato avanti.
            if let (true, Ok(at)) = (playing, t.LastUpdatedTime()) {
                let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i128);
                pos += ((now - at.unix_nanos()) as f32 / 1e9).clamp(0.0, len);
            }
        }
        Some(Song { title, artist, playing, cover: self.cover.as_ref().and_then(|c| c.1.clone()), pos, len, at: Instant::now(), quiet: false })
    }
    pub fn send(&mut self, c: Cmd) {
        let Some(s) = self.session() else { return };
        let _ = match c { Cmd::Toggle => s.TryTogglePlayPauseAsync(), Cmd::Back => s.TrySkipPreviousAsync(), Cmd::Next => s.TrySkipNextAsync() }.and_then(|r| r.join());
    }
}
fn cover(info: &GlobalSystemMediaTransportControlsSessionMediaProperties) -> Result<Pic> {
    let s = info.Thumbnail()?.OpenReadAsync()?.join()?;
    super::image::cover(&unsafe { CreateStreamOverRandomAccessStream::<_, IStream>(&s) }?)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Con Spotify aperto: `cargo test spotify_vero -- --ignored --nocapture`. Legge soltanto, e non scrive cosa si sta ascoltando.
    #[test]
    #[ignore]
    fn spotify_vero() {
        let mut p = Player::default();
        let t = Instant::now();
        let s = p.read().expect("Spotify è aperto?");
        let first = t.elapsed();
        let t = Instant::now();
        for _ in 0..20 { p.read(); }
        println!("suona {}, {} di {:.0} s, artista {}, copertina {:?}, prima lettura {first:?}, le altre {:?}", s.playing, s.now(), s.len, !s.artist.is_empty(), s.cover.as_ref().map(|c| c.side), t.elapsed() / 20);
        assert!(s.len > 0.0 && s.pos <= s.len && s.cover.is_some());
        if let Some(d) = std::env::var_os("HUD_COPERTINA") { let c = s.cover.unwrap(); std::fs::write(d, [&(c.side as u32).to_le_bytes()[..], &(c.side as u32).to_le_bytes(), &c.px].concat()).unwrap() }
    }
}
