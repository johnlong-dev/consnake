mod parse;
mod score;
mod synth;

use std::sync::Arc;

use crate::types::{FoodKind, PowerKind};

pub use synth::{Bed, Sfx};

use synth::{Control, Engine};

pub struct Audio {
    pub muted: bool,
    ctrl: Arc<Control>,
    _stream: Option<rodio::OutputStream>,
    sink: Option<rodio::Sink>,
}

impl Audio {
    pub fn new(muted: bool) -> Self {
        let ctrl = Control::new(muted);
        let mut stream = None;
        let mut sink = None;
        match start_engine(Arc::clone(&ctrl)) {
            Ok((s, k)) => {
                if muted {
                    k.pause();
                }
                stream = Some(s);
                sink = Some(k);
            }
            Err(_) => {
                // No audio device — SFX fall back to terminal BEL.
            }
        }
        Self {
            muted,
            ctrl,
            _stream: stream,
            sink,
        }
    }

    pub fn has_synth(&self) -> bool {
        self.sink.is_some()
    }

    pub fn set_bed(&self, bed: Bed) {
        self.ctrl.set_bed(bed);
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.ctrl
            .muted
            .store(self.muted, std::sync::atomic::Ordering::Relaxed);
        if let Some(s) = &self.sink {
            if self.muted {
                s.pause();
            } else {
                s.play();
            }
        }
    }

    pub fn blip(&self) {
        self.confirm();
    }

    pub fn eat(&self, kind: FoodKind, combo: u32) {
        let _ = kind;
        if self.muted {
            return;
        }
        if self.sink.is_some() {
            if combo <= 1 || combo % 4 == 0 {
                self.ctrl.push_sfx(Sfx::Eat { combo });
            }
            return;
        }
        if combo <= 1 || combo % 4 == 0 {
            bell();
        }
    }

    pub fn power(&self, kind: PowerKind) {
        let _ = kind;
        if self.muted {
            return;
        }
        if self.sink.is_some() {
            self.ctrl.push_sfx(Sfx::Power);
            return;
        }
        bell();
    }

    pub fn die(&self) {
        if self.muted {
            return;
        }
        if self.sink.is_some() {
            self.ctrl.push_sfx(Sfx::Die);
            return;
        }
        bell();
    }

    pub fn ui(&self) {}

    pub fn confirm(&self) {
        if self.muted {
            return;
        }
        if self.sink.is_some() {
            self.ctrl.push_sfx(Sfx::Confirm);
            return;
        }
        bell();
    }
}

fn start_engine(
    ctrl: Arc<Control>,
) -> Result<(rodio::OutputStream, rodio::Sink), Box<dyn std::error::Error>> {
    let song = parse::compile()?;
    let (stream, handle) = rodio::OutputStream::try_default()?;
    let sink = rodio::Sink::try_new(&handle)?;
    sink.set_volume(0.85);
    sink.append(Engine::new(song, ctrl));
    sink.play();
    Ok((stream, sink))
}

pub fn theme_title() -> &'static str {
    score::TITLE
}

fn bell() {
    use std::io::Write;
    let mut out = std::io::stdout();
    let _ = write!(out, "\x07");
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::synth::{Control, Engine};
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    #[test]
    #[ignore]
    fn dump_theme_wav() {
        let song = parse::compile().expect("score");
        let ctrl = Control::new(false);
        ctrl.set_bed(Bed::Play);
        let mut eng = Engine::new(song, ctrl);
        let seconds = 30u32;
        let frames = synth::SR * seconds;
        let mut pcm = Vec::with_capacity(frames as usize * 2);
        for _ in 0..frames * 2 {
            pcm.push(eng.next().unwrap());
        }
        let dir = Path::new("target/preview");
        let _ = fs::create_dir_all(dir);
        write_wav(&dir.join("grid_breach.wav"), synth::SR, 2, &pcm).unwrap();
    }

    fn write_wav(path: &Path, sr: u32, ch: u16, pcm: &[f32]) -> std::io::Result<()> {
        let mut f = fs::File::create(path)?;
        let n = pcm.len() as u32;
        let byte_rate = sr * ch as u32 * 2;
        let data_bytes = n * 2;
        f.write_all(b"RIFF")?;
        f.write_all(&(36 + data_bytes).to_le_bytes())?;
        f.write_all(b"WAVEfmt ")?;
        f.write_all(&16u32.to_le_bytes())?;
        f.write_all(&1u16.to_le_bytes())?;
        f.write_all(&ch.to_le_bytes())?;
        f.write_all(&sr.to_le_bytes())?;
        f.write_all(&byte_rate.to_le_bytes())?;
        f.write_all(&(ch * 2).to_le_bytes())?;
        f.write_all(&16u16.to_le_bytes())?;
        f.write_all(b"data")?;
        f.write_all(&data_bytes.to_le_bytes())?;
        for s in pcm {
            let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
            f.write_all(&v.to_le_bytes())?;
        }
        Ok(())
    }
}
