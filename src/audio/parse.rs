use super::score;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Bass,
    Arp,
    Lead,
    Pad,
    Kick,
    Snare,
    Hat,
    OpenHat,
    Crash,
    Tom,
}

#[derive(Clone, Copy, Debug)]
pub struct Ev {
    pub start: u32,
    pub len: u32,
    pub midi: u8,
    pub vel: u8,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub struct Song {
    pub bpm: f32,
    pub loop_steps: u32,
    pub events: Vec<Ev>,
}

pub fn compile() -> Result<Song, String> {
    let loop_steps = score::loop_steps();
    let mut events = Vec::new();
    parse_channel(score::BASS, Kind::Bass, loop_steps, 96, &mut events)?;
    parse_channel(score::ARP, Kind::Arp, loop_steps, 70, &mut events)?;
    parse_channel(score::LEAD, Kind::Lead, loop_steps, 88, &mut events)?;
    parse_channel(score::PAD, Kind::Pad, loop_steps, 48, &mut events)?;
    parse_channel(score::DRUMS, Kind::Kick, loop_steps, 110, &mut events)?;
    events.sort_by_key(|e| e.start);
    Ok(Song {
        bpm: score::BPM,
        loop_steps,
        events,
    })
}

fn parse_channel(
    src: &str,
    default_kind: Kind,
    loop_steps: u32,
    vel: u8,
    out: &mut Vec<Ev>,
) -> Result<(), String> {
    let mut raw: Vec<Ev> = Vec::new();
    let mut t: u32 = 0;
    let mut last: Option<usize> = None;
    for tok in src.split_whitespace() {
        if tok.is_empty() {
            continue;
        }
        if tok == "." {
            t += 1;
            last = None;
            continue;
        }
        if tok == "-" {
            if let Some(i) = last {
                raw[i].len += 1;
            }
            t += 1;
            continue;
        }
        let (kind, midi, dur) = decode(tok, default_kind)?;
        let idx = raw.len();
        raw.push(Ev {
            start: t,
            len: dur.max(1),
            midi,
            vel,
            kind,
        });
        last = Some(idx);
        t += dur.max(1);
    }
    if raw.is_empty() {
        return Ok(());
    }
    let pat_len = t.max(1);
    let mut cursor = 0u32;
    while cursor < loop_steps {
        for e in &raw {
            let start = cursor + e.start;
            if start >= loop_steps {
                continue;
            }
            let mut len = e.len;
            if start + len > loop_steps {
                len = loop_steps - start;
            }
            if len == 0 {
                continue;
            }
            out.push(Ev {
                start,
                len,
                midi: e.midi,
                vel: e.vel,
                kind: e.kind,
            });
        }
        cursor += pat_len;
    }
    Ok(())
}

fn decode(tok: &str, default_kind: Kind) -> Result<(Kind, u8, u32), String> {
    let (head, dur) = match tok.split_once('x') {
        Some((h, d)) => {
            let n: u32 = d
                .parse()
                .map_err(|_| format!("bad duration in token {tok}"))?;
            (h, n.max(1))
        }
        None => (tok, 1u32),
    };
    match head {
        "BD" => Ok((Kind::Kick, 36, dur)),
        "SD" => Ok((Kind::Snare, 38, dur)),
        "CH" => Ok((Kind::Hat, 42, dur)),
        "OH" => Ok((Kind::OpenHat, 46, dur)),
        "CR" => Ok((Kind::Crash, 49, dur)),
        "TM" => Ok((Kind::Tom, 45, dur)),
        _ => {
            let midi = note_midi(head)?;
            Ok((default_kind, midi, dur))
        }
    }
}

fn note_midi(s: &str) -> Result<u8, String> {
    let b = s.as_bytes();
    if b.len() < 2 {
        return Err(format!("bad note {s}"));
    }
    let letter = b[0].to_ascii_uppercase();
    let mut i = 1;
    let sharp = if i < b.len() && b[i] == b'#' {
        i += 1;
        true
    } else if i < b.len() && b[i] == b'b' && letter != b'B' {
        return Err(format!("use sharps not flats: {s}"));
    } else {
        if i < b.len() && b[i] == b'-' {
            i += 1;
        }
        false
    };
    if i >= b.len() || !b[i].is_ascii_digit() {
        return Err(format!("missing octave in {s}"));
    }
    let oct = (b[i] - b'0') as i32;
    let base = match letter {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return Err(format!("bad letter in {s}")),
    };
    let pc = base + if sharp { 1 } else { 0 };
    let midi = (oct + 1) * 12 + pc;
    if midi < 0 || midi > 127 {
        return Err(format!("midi out of range in {s}"));
    }
    Ok(midi as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c4_is_60() {
        assert_eq!(note_midi("C4").unwrap(), 60);
        assert_eq!(note_midi("A4").unwrap(), 69);
        assert_eq!(note_midi("C#2").unwrap(), 37);
        assert_eq!(note_midi("C2").unwrap(), 36);
    }

    #[test]
    fn compile_tiles_to_loop() {
        let s = compile().expect("score");
        assert_eq!(s.loop_steps, score::loop_steps());
        assert!(!s.events.is_empty());
        assert!(s.events.iter().all(|e| e.start < s.loop_steps));
    }

    fn token_steps(src: &str) -> u32 {
        let mut t = 0u32;
        for tok in src.split_whitespace() {
            if tok == "." || tok == "-" {
                t += 1;
                continue;
            }
            let dur = match tok.split_once('x') {
                Some((_, d)) => d.parse().unwrap_or(1),
                None => 1,
            };
            t += dur.max(1);
        }
        t
    }

    #[test]
    fn each_channel_is_exactly_one_loop() {
        let n = score::loop_steps();
        assert_eq!(token_steps(score::BASS), n, "BASS");
        assert_eq!(token_steps(score::ARP), n, "ARP");
        assert_eq!(token_steps(score::LEAD), n, "LEAD");
        assert_eq!(token_steps(score::DRUMS), n, "DRUMS");
        assert_eq!(token_steps(score::PAD), n, "PAD");
    }
}
