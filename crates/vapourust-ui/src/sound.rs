//! Lightweight procedural UI sound effects (Steam Deck style ticks & chimes).

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Sender};

/// UI sound effect triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiSound {
    Nav,
    Confirm,
    Back,
    DrawerOpen,
    DrawerClose,
    Notice,
}

impl UiSound {
    fn filename(self) -> &'static str {
        match self {
            Self::Nav => "nav.wav",
            Self::Confirm => "confirm.wav",
            Self::Back => "back.wav",
            Self::DrawerOpen => "drawer_open.wav",
            Self::DrawerClose => "drawer_close.wav",
            Self::Notice => "notice.wav",
        }
    }

    fn steam_deck_filename(self) -> &'static str {
        match self {
            Self::Nav => "deck_ui_navigation.wav",
            Self::Confirm => "deck_ui_default_activation.wav",
            Self::Back => "deck_ui_out_of_game_detail.wav",
            Self::DrawerOpen => "deck_ui_side_menu_fly_in.wav",
            Self::DrawerClose => "deck_ui_side_menu_fly_out.wav",
            Self::Notice => "deck_ui_show_modal.wav",
        }
    }

    /// Generates a short 16-bit mono 22050 Hz PCM WAV buffer for this sound.
    pub fn to_wav_bytes(self) -> Vec<u8> {
        let sample_rate: u32 = 22_050;
        let samples: Vec<i16> = match self {
            Self::Nav => synth_tone(sample_rate, 680.0, 520.0, 26, 0.07),
            Self::Confirm => {
                let mut a = synth_tone(sample_rate, 520.0, 660.0, 42, 0.08);
                a.extend(synth_tone(sample_rate, 780.0, 880.0, 55, 0.07));
                a
            }
            Self::Back => synth_tone(sample_rate, 480.0, 320.0, 48, 0.07),
            Self::DrawerOpen => synth_tone(sample_rate, 360.0, 540.0, 60, 0.06),
            Self::DrawerClose => synth_tone(sample_rate, 500.0, 340.0, 52, 0.06),
            Self::Notice => synth_tone(sample_rate, 600.0, 600.0, 65, 0.07),
        };
        encode_wav(sample_rate, &samples)
    }
}

fn synth_tone(sample_rate: u32, f_start: f32, f_end: f32, ms: u32, gain: f32) -> Vec<i16> {
    let count = ((sample_rate as u64 * ms as u64) / 1000) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    for i in 0..count {
        let t = i as f32 / count.max(1) as f32;
        let freq = f_start + (f_end - f_start) * t;
        // Smooth attack & exponential decay envelope
        let attack = (t * 8.0).min(1.0);
        let decay = (1.0 - t).powf(1.6);
        let env = attack * decay * gain;
        phase += 2.0 * std::f32::consts::PI * freq / sample_rate as f32;
        let sample = (phase.sin() * env * i16::MAX as f32) as i16;
        out.push(sample);
    }
    out
}

fn encode_wav(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    buf.extend_from_slice(&1u16.to_le_bytes()); // mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    buf.extend_from_slice(&2u16.to_le_bytes()); // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}

/// Non-blocking audio player backed by a single worker thread and cached WAV files.
pub struct SoundPlayer {
    tx: Option<Sender<UiSound>>,
    pub enabled: bool,
}

impl SoundPlayer {
    /// Initializes sound playback with synthesized fallback WAV files.
    pub fn new(enabled: bool) -> Self {
        Self::with_steam_root(enabled, None)
    }

    /// Initializes sound playback, preferring official Steam Deck WAV files from `steam_root`.
    pub fn with_steam_root(enabled: bool, steam_root: Option<PathBuf>) -> Self {
        if std::env::var("VAPOURUST_TEST_MODE").as_deref() == Ok("1") {
            return Self { tx: None, enabled };
        }

        let steam_sounds_dir = resolve_steam_sounds_dir(steam_root);
        let cache_dir = resolve_sound_cache_dir();
        if let Some(dir) = &cache_dir {
            let _ = std::fs::create_dir_all(dir);
            for sound in [
                UiSound::Nav,
                UiSound::Confirm,
                UiSound::Back,
                UiSound::DrawerOpen,
                UiSound::DrawerClose,
                UiSound::Notice,
            ] {
                let path = dir.join(sound.filename());
                if !path.exists() {
                    let _ = std::fs::write(&path, sound.to_wav_bytes());
                }
            }
        }

        let player_cmd = find_audio_player();
        let (tx, rx) = mpsc::channel::<UiSound>();
        if let (Some(dir), Some(cmd)) = (cache_dir, player_cmd) {
            std::thread::Builder::new()
                .name("vapourust-ui-audio".to_string())
                .spawn(move || {
                    let mut active_children: Vec<Child> = Vec::new();
                    while let Ok(sound) = rx.recv() {
                        // Drain queued sounds so rapid clicks don't pile up
                        let mut latest = sound;
                        while let Ok(newer) = rx.try_recv() {
                            latest = newer;
                        }
                        // Reap finished child processes to avoid zombies
                        active_children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
                        // Cap concurrent overlapping sounds
                        if active_children.len() >= 8 {
                            if let Some(mut oldest) = active_children.drain(..1).next() {
                                let _ = oldest.kill();
                                let _ = oldest.wait();
                            }
                        }
                        let path = steam_sounds_dir
                            .as_ref()
                            .map(|s| s.join(latest.steam_deck_filename()))
                            .filter(|p| p.is_file())
                            .unwrap_or_else(|| dir.join(latest.filename()));
                        let mut command = Command::new(cmd);
                        match cmd {
                            "pw-play" => {
                                command.args(["--volume", "0.35"]);
                            }
                            "paplay" => {
                                command.arg("--volume=23000");
                            }
                            _ => {}
                        }
                        if let Ok(child) = command
                            .arg(&path)
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            .spawn()
                        {
                            active_children.push(child);
                        }
                    }
                })
                .ok();
            Self {
                tx: Some(tx),
                enabled,
            }
        } else {
            Self { tx: None, enabled }
        }
    }

    /// Plays a UI sound asynchronously if enabled.
    pub fn play(&self, sound: UiSound) {
        if !self.enabled {
            return;
        }
        if let Some(tx) = &self.tx {
            let _ = tx.send(sound);
        }
    }
}

fn resolve_steam_sounds_dir(steam_root: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(root) = steam_root {
        let candidate = root.join("steamui/sounds");
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        for rel in [
            ".local/share/Steam/steamui/sounds",
            ".steam/steam/steamui/sounds",
        ] {
            let candidate = PathBuf::from(&home).join(rel);
            if candidate.is_dir() {
                return Some(candidate);
            }
        }
    }
    None
}

fn resolve_sound_cache_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("vapourust/sounds"));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".cache/vapourust/sounds"))
}

fn find_audio_player() -> Option<&'static str> {
    for bin in ["pw-play", "paplay", "aplay"] {
        let ok = Command::new("which")
            .arg(bin)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if ok {
            return Some(bin);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_bytes_have_valid_riff_header() {
        for s in [
            UiSound::Nav,
            UiSound::Confirm,
            UiSound::Back,
            UiSound::DrawerOpen,
            UiSound::DrawerClose,
            UiSound::Notice,
        ] {
            let bytes = s.to_wav_bytes();
            assert!(bytes.len() > 44);
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
        }
    }
}
