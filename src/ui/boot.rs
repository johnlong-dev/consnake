use crate::palette::*;
use crate::render::buffer::Framebuf;

use super::chrome::{self, ch_len, clip_str};

struct Sys {
    addr: &'static str,
    name: &'static str,
}

const SYS: [Sys; 6] = [
    Sys {
        addr: "0x0100",
        name: "NEURAL LINK",
    },
    Sys {
        addr: "0x01C4",
        name: "GRID DRIVER",
    },
    Sys {
        addr: "0x0288",
        name: "PACKET STACK",
    },
    Sys {
        addr: "0x03F0",
        name: "RENDER PIPE",
    },
    Sys {
        addr: "0x04A8",
        name: "AUDIO DSP",
    },
    Sys {
        addr: "0x05E0",
        name: "SCORE EEPROM",
    },
];

const SPIN: [char; 4] = ['|', '/', '-', '\\'];

pub fn paint_boot(fb: &mut Framebuf, t: f32) {
    chrome::backdrop(fb, t);
    chrome::screen_chrome(
        fb,
        "CONSNAKE BIOS v2.0.26",
        "SYS.0x7C00",
        "PRESS ANY KEY TO SKIP",
        "NEXUS-7",
        CYAN,
    );

    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let wide = cols >= 88;
    let tall = rows >= 26;

    let cpu_row = 2;
    if cpu_row < rows - 2 {
        let head = if cols >= 70 {
            "CPU  NEXUS-7    MEM  64K    VEC  0x7C00    POST"
        } else {
            "CPU NEXUS-7  MEM 64K  VEC 0x7C00"
        };
        chrome::puts(fb, 3, cpu_row, head, MUTED, None, false);
        let ready = t > 0.12;
        chrome::puts(
            fb,
            3 + ch_len(head) + 1,
            cpu_row,
            if ready { "OK" } else { ".." },
            if ready { GREEN } else { DIM },
            None,
            ready,
        );
    }

    chrome::scan_rule(fb, 3, t, CYAN_DIM);

    let sys_top = 4;
    for (i, sys) in SYS.iter().enumerate() {
        let appear = 0.14 + 0.18 * i as f32;
        if t < appear {
            continue;
        }
        let row = sys_top + i as i32;
        if row >= rows - 3 {
            break;
        }
        chrome::puts(fb, 3, row, sys.addr, CYAN_DIM, None, false);
        chrome::puts(fb, 12, row, sys.name, WHITE, None, false);
        let done = t > appear + 0.32;
        let col = 12 + ch_len(sys.name);
        if done {
            chrome::puts(fb, col, row, "  ............  ", DIM, None, false);
            chrome::puts(fb, col + 16, row, "OK", GREEN, None, true);
        } else {
            let sp = SPIN[(((t - appear) * 14.0) as usize) % 4];
            chrome::puts(fb, col, row, "  ............  ", DIM, None, false);
            chrome::put(fb, col + 16, row, sp, GOLD, None, true);
        }
    }

    let bar_t = ((t - 0.4) / 2.2).clamp(0.0, 1.0);
    let bar_row = sys_top + SYS.len() as i32 + 1;
    if bar_row < rows - 2 {
        let max_w = (cols - 22).clamp(8, 42);
        chrome::progress_bar(fb, 3, bar_row, max_w, bar_t, t);
        let pct = (bar_t * 100.0) as i32;
        let phase = if bar_t < 0.18 {
            "POST"
        } else if bar_t < 0.40 {
            "ENUM"
        } else if bar_t < 0.68 {
            "LINK"
        } else if bar_t < 0.88 {
            "MAP"
        } else if bar_t < 1.0 {
            "ARM"
        } else {
            "READY"
        };
        let tag = format!(" {pct:3}%  {phase}");
        chrome::puts(
            fb,
            5 + max_w,
            bar_row,
            &tag,
            if bar_t >= 1.0 {
                GREEN
            } else {
                MUTED.lerp(CYAN, bar_t)
            },
            None,
            bar_t >= 1.0,
        );
    }

    let dump_row = bar_row + 2;
    if dump_row < rows - 2 {
        paint_hex_dump(fb, 3, dump_row, t, wide, tall);
    }

    if wide && tall {
        paint_sidebar(fb, t);
    }

    if t > 2.6 && bar_row + 1 < rows - 2 {
        let pulse = 0.55 + 0.45 * ((t * 8.0).sin().abs());
        chrome::center(
            fb,
            rows - 3,
            "LINK ESTABLISHED",
            CYAN.lerp(WHITE, pulse),
            None,
            true,
        );
    }

    if t > 2.4 {
        let g = ((t - 2.4) * 4.0).clamp(0.0, 1.0);
        let flash = if g < 0.22 {
            g / 0.22
        } else {
            ((1.0 - g) / 0.78).max(0.0)
        };
        fb.glitch_rows(t, g * 0.85);
        fb.fill_rect_mix(0, 0, fb.px_w(), fb.px_h(), CYAN, flash * 0.22);
        if flash > 0.45 {
            fb.chroma_split(1);
        }
    }
}

fn paint_hex_dump(fb: &mut Framebuf, x: i32, y: i32, t: f32, wide: bool, tall: bool) {
    let rows = fb.rows as i32;
    let cols = fb.cols as i32;
    let lines = if tall { 4 } else { 2 };
    let ascii = b"CONSNAKE GRID OK NEXUS PACKET WORM ROOT ";
    for n in 0..lines {
        let row = y + n;
        if row >= rows - 2 {
            break;
        }
        let addr = 0x7C00 + n * 8;
        let mut bytes = String::new();
        let mut glyphs = String::new();
        for k in 0..8 {
            let idx = ((n * 8 + k) as usize + (t * 3.0) as usize) % ascii.len();
            let b = if chrome::hash01(t * 0.7, (n * 8 + k) as f32) > 0.9 {
                (chrome::hash01(t, k as f32 + n as f32) * 255.0) as u8
            } else {
                ascii[idx]
            };
            bytes.push_str(&format!("{b:02X} "));
            let ch = if (0x20..0x7F).contains(&b) {
                b as char
            } else {
                '.'
            };
            glyphs.push(ch);
        }
        let line = if wide {
            format!("0x{addr:04X}  {bytes} |{glyphs}|")
        } else {
            format!("0x{addr:04X}  {bytes}")
        };
        chrome::puts(
            fb,
            x,
            row,
            &clip_str(&line, cols - x - 2),
            MUTED.lerp(CYAN, 0.15),
            None,
            false,
        );
    }
}

fn paint_sidebar(fb: &mut Framebuf, t: f32) {
    let cols = fb.cols as i32;
    let rows = fb.rows as i32;
    let x = cols - 28;
    if x < 40 {
        return;
    }
    chrome::puts(fb, x, 4, "MAP  0xA000", MAGENTA, None, true);
    chrome::puts(fb, x, 5, "─────────────", DIM, None, false);
    let labels = [
        ("VRAM", "2BPP"),
        ("IRQ", "ARMED"),
        ("UART", "9600"),
        ("RNG", "SEED"),
        ("CRT", "HOT"),
    ];
    for (i, (k, v)) in labels.iter().enumerate() {
        let row = 6 + i as i32;
        if row >= rows - 3 {
            break;
        }
        chrome::puts(fb, x, row, k, DIM, None, false);
        let flicker = chrome::hash01((t * 6.0).floor(), i as f32) > 0.08;
        chrome::puts(
            fb,
            x + 8,
            row,
            v,
            if flicker { GREEN } else { DIM },
            None,
            false,
        );
    }
    let tick = ((t * 19.0) as u32) & 0xFFFF;
    chrome::puts(
        fb,
        x,
        12.min(rows - 3),
        &format!("CLK  {tick:04X}"),
        CYAN_DIM,
        None,
        false,
    );
}
