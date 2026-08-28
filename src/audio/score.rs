//! GRID BREACH — CONSNAKE theme
//!
//! Key: C# natural minor (Aeolian) — C# D# E F# G# A B.
//! Tempo: 138 BPM, 4/4, 16-bar loop (256 sixteenths). Pulse sits between
//! a boss-menu idle and a hot chase; the downbeat never lets go.
//!
//! Mode mixture: Dorian D# as neighbor / approach (arp seams, lead climbs).
//! Chromatic approaches E–E#–F# and B–C–C# in the bass walk-ins.
//! Bar 12 is a single Picardy flash — C# major (C# E# G#) — then the grid
//! slams back to a G# dominant pedal so the loop can reload.
//!
//! Form (16 bars):
//!   1–4   A   verse     C#m | A | E | B     bass+drums+arp; lead ghosted
//!   5–8   A'  verse     C#m | A | E | B     hook in; hats denser; fill on 8
//!   9–12  B   chorus    C#m | A | E | C#    full stack, pad opens, Picardy
//!   13–14     break     G# pedal under i / iv (C#m / F#m) fragments
//!   15–16     pickup    i–VII then a rising run; bar 16 beat 4 is the anacrusis
//!
//! Epic spine: i–VI–III–VII in C#m (C#m – A – E – B), one chord per bar.
//! Break is V pedal (G#), not a new key — tension, not a modulation.
//!
//! Hook (hum this):  E4  G#4  C#5  B4  |  G#4  F#4  E4
//!   bars 5–6 as written; bars 7–8 sequenced up a diatonic 3rd
//!   (G#4 B4 E5 D#5 …); bars 9–10 the same hook an octave up.
//! Last lead pitch is B5 so the loop's C#2 / C#m is the resolution.
//!
//! Counterpoint: when the lead climbs (5, 7, 11, 16) the bass holds a root
//! or walks down. No parallel octaves longer than a beat.
//!
//! Loop seam: tick 0 is kick + C#2. Bar 16 ends on B1 (bass) / B5 (lead) /
//! G#2 (pad) — no hanging tie across the wrap. Chromatic B→C# does the rest.

pub const TITLE: &str = "GRID BREACH";
pub const BPM: f32 = 138.0;
pub const LOOP_BARS: u32 = 16;
pub const BEATS_PER_BAR: u32 = 4;
pub const STEPS_PER_BEAT: u32 = 4;

/// Total 16th-note steps in the loop. Engine uses this.
pub const fn loop_steps() -> u32 {
    LOOP_BARS * BEATS_PER_BAR * STEPS_PER_BEAT
}

/// Token DSL, whitespace-separated. One token = one 16th UNLESS the note uses `xN`.
///
/// Grammar:
///   `.`              rest (1 step)
///   `-`              tie/extend the previous note by 1 step
///   `C#2` `D-3` `F#4`  note, 1 step. Sharp is `#`. Natural/flat-as-sharp only (use D# not Eb).
///                    Octave is a single digit 1..=7. MIDI: C4 = 60, A4 = 69, C2 = 36.
///   `C#2x4`          same note held 4 steps (prefer this over C#2 - - - for long notes)
///   Drums only: `BD` kick, `SD` snare, `CH` closed hat, `OH` open hat, `CR` crash, `TM` tom
///
/// Each channel string's *step length* (sum of token durations) MUST equal `loop_steps()`.

pub const BASS: &str = r#"
C#2x2 C#2x2 G#2x2 C#3x2 C#2x2 G#2x2 C#3x2 B1x2
A1x2 A1x2 E2x2 A2x2 A1x2 E2x2 A2x2 C#2x2
E2x2 E2x2 B2x2 E3x2 E2x2 B2x2 G#2x2 D#2x2
B1x2 B1x2 F#2x2 B2x2 B1x2 A1x2 G#1x2 B1x2

C#2x4 C#2x2 G#2x2 C#2x2 B1x2 A1x2 G#1x2
A1x2 A1x2 E2x2 A2x2 A1x2 E2x2 C#2x2 E2x2
E2x4 B1x2 E2x2 D#2x2 C#2x2 B1x2 A1x2
B1x2 B1x2 F#2x2 A1x2 B1x4 C2x2 B1x2

C#2x2 C#2 G#1 C#2x2 G#2x2 C#3x2 C#2x2 G#2x2 B1x2
A1x2 A1 C#2 A1x2 E2x2 A2x2 A1x2 E2x2 C#2x2
E2x2 E2 B1 E2x2 B2x2 E3x2 E2x2 B2x2 D#2x2
C#2x4 G#2x2 C#3x4 G#2x2 C#2x4

G#1x2 G#2x2 G#1x2 D#2x2 G#1x2 G#2x2 G#1x2 D#2x2
G#1x2 G#2x2 F#1x2 F#2x2 G#1x2 A1x2 G#1x2 F#1x2
C#2x2 C#2x2 G#2x2 C#3x2 B1x2 B1x2 F#2x2 B1x2
A1x2 E2x2 G#1x2 E2x2 F#1x2 D#2x2 B1x2 B1x2
"#;

pub const ARP: &str = r#"
. C#4 E3 G#3 . C#4 E3 G#3 . C#4 E3 G#3 . B3 E3 G#3
. A3 C#3 E3 . A3 C#3 E3 . A3 C#3 E3 . G#3 C#3 E3
. E4 G#3 B3 . E4 G#3 B3 . E4 G#3 B3 . D#4 G#3 B3
. B3 D#3 F#3 . B3 D#3 F#3 . B3 D#3 F#3 . A3 D#3 F#3

C#3 E3 G#3 C#4 E3 G#3 C#4 E4 C#3 E3 G#3 C#4 D#4 C#4 B3 G#3
A2 C#3 E3 A3 C#3 E3 A3 C#4 A2 C#3 E3 A3 B3 A3 G#3 E3
E3 G#3 B3 E4 G#3 B3 E4 G#4 E3 G#3 B3 E4 F#4 E4 D#4 B3
B2 D#3 F#3 B3 D#3 F#3 B3 D#4 B2 D#3 F#3 B3 C#4 B3 A3 F#3

C#3 C#4 E3 E4 G#3 G#4 C#4 C#5 C#3 C#4 E3 E4 G#3 G#4 B3 B4
A2 A3 C#3 C#4 E3 E4 A3 A4 A2 A3 C#3 C#4 E3 E4 G#3 G#4
E3 E4 G#3 G#4 B3 B4 E4 E5 E3 E4 G#3 G#4 B3 B4 D#4 D#5
C#3 C#4 E#3 E#4 G#3 G#4 C#4 C#5 C#3 C#4 E#3 E#4 G#3 G#4 C#4 C#5

. G#3 . D#4 . G#4 . D#4 . G#3 . E4 . D#4 . B3
. . G#3 . . D#4 . . . G#3 . . E3 . F#3 .
C#3x2 E3x2 G#3x2 C#4x2 C#3 E3 G#3 C#4 E3 G#3 B3 C#4
E3 F#3 G#3 A3 B3 C#4 D#4 E4 F#4 G#4 A4 B4 G#3 B3 D#4 F#4
"#;

pub const LEAD: &str = r#"
. . . . . . . . . . . . . . . .
. . . . C#5x2 . . G#4x4 . . . .
. . . . . . . . . . . . . . . .
. . . . . . . . B3x2 C#4x2 E4x2 G#4x2

E4x2 G#4 C#5x4 B4x4 G#4x2 F#4x2 E4
. . A4x2 C#5x2 B4x4 A4x2 G#4x2 F#4x2
G#4x2 B4 E5x4 D#5x4 B4x2 A4x2 G#4
. . C#5x2 E5x2 D#5x4 C#5x2 B4x2 A4x2

E5x2 G#5 C#6x4 B5x4 G#5x2 F#5x2 E5
. . A5x2 C#6x2 B5x4 A5x2 G#5x2 F#5x2
G#5x2 B5x2 C#6x4 D#6x4 E6x2 D#6x2
E#5x2 G#5x2 C#6x8 G#5x4

G#4x8 . . . . E4x2 F#4x2
. . . . G#4x4 B4x4 G#4x2 F#4x2
E4x2 G#4 C#5x4 B4x2 G#4x2 F#4x2 E4x2 .
. . E4 F#4 G#4 A4 B4 C#5 D#5 E5 F#5 G#5 B5x4
"#;

pub const DRUMS: &str = r#"
BD CR CH CH SD CH CH CH BD CH CH CH SD CH CH BD
BD CH CH CH SD CH CH CH BD CH CH CH SD CH OH BD
BD CH CH CH SD CH CH CH BD CH CH CH SD CH CH BD
BD CH CH CH SD CH CH CH BD CH CH CH SD CH OH BD

BD CH CH CH SD CH OH CH BD CH CH CH SD CH OH BD
BD CH CH CH SD CH OH CH BD CH CH CH SD CH OH BD
BD CH CH CH SD CH OH CH BD CH CH CH SD CH OH BD
BD CH CH CH SD CH OH CH TM SD TM SD TM SD TM SD

BD CR OH CH SD CH OH BD BD CH OH CH SD CH OH BD
BD CH OH CH SD CH OH BD BD CH OH CH SD CH OH BD
BD CH OH CH SD CH OH BD BD CH OH CH SD CH OH BD
BD CH OH CH SD CH OH BD BD CH OH CH SD CH CR BD

BD . . . . . CH . BD . . . . . . .
BD . . . SD . CH . BD . . . SD . . .
BD CH CH CH SD CH CH CH BD CH CH CH SD CH OH BD
BD CH CH CH SD CH OH CH TM SD TM SD TM SD CR BD
"#;

pub const PAD: &str = r#"
C#3x8 E3x8
A2x8 C#3x8
E3x8 G#3x8
B2x8 D#3x8

E3x8 G#3x8
C#3x8 E3x8
G#3x8 B3x8
D#3x8 F#3x8

C#4x8 G#4x8
A3x8 E4x8
E4x8 B4x8
C#4x8 E#4x8

G#3x16
G#3x8 F#3x8
C#3x8 B2x8
A2x8 G#2x8
"#;
