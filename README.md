<pre align="center">
  ██████╗ ██████╗ ███╗   ██╗███████╗███╗   ██╗ █████╗ ██╗  ██╗███████╗
 ██╔════╝██╔═══██╗████╗  ██║██╔════╝████╗  ██║██╔══██╗██║ ██╔╝██╔════╝
 ██║     ██║   ██║██╔██╗ ██║███████╗██╔██╗ ██║███████║█████╔╝ █████╗
 ██║     ██║   ██║██║╚██╗██║╚════██║██║╚██╗██║██╔══██║██╔═██╗ ██╔══╝
 ╚██████╗╚██████╔╝██║ ╚████║███████║██║ ╚████║██║  ██║██║  ██╗███████╗
  ╚═════╝ ╚═════╝ ╚═╝  ╚═══╝╚══════╝╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝
</pre>

<p align="center">
<strong>Cyberpunk snake for the terminal.</strong><br/>
Breach the grid. Eat the packets. Don't get caught.
</p>

<p align="center">
truecolor · CRT scanlines · shrinking rooms · portals · hunters · arcade tags
</p>

<p align="center">
<a href="https://github.com/johnlong-dev/consnake/actions/workflows/ci.yml"><img src="https://github.com/johnlong-dev/consnake/actions/workflows/ci.yml/badge.svg" alt="ci"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-00f6ff.svg" alt="MIT"></a>
<a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.70%2B-b8ff3c.svg" alt="Rust"></a>
</p>

---

<img width="1454" height="867" alt="Screenshot 2026-08-28 at 19 00 28" src="https://github.com/user-attachments/assets/0a3b35ab-fc3c-4db4-917b-4728cbc3f703" />


## Jack in

```bash
git clone https://github.com/johnlong-dev/consnake.git
cd consnake
cargo run --release
```

Or install the binary onto your PATH:

```bash
cargo install --git https://github.com/johnlong-dev/consnake
consnake --mode overload --skin matrix
consnake --help
```

Flags after `--` if you launch via Cargo:

```bash
cargo run --release -- --skip-boot --mode heist --skin venom --speed insane
```

**You want a truecolor terminal.** CONSNAKE paints 24-bit neon, half-block pixels, scanlines, and chroma punch. Use **iTerm2**, **Kitty**, **WezTerm**, or **Windows Terminal**. Stretch the window to at least **64×20**. Stock macOS Terminal.app will look muddy.

Saves live in `~/.consnake/` (`config.json` + `scores.json`). Config is written on quit.

---

## Flags

| Flag | Values |
|---|---|
| `--skip-boot` | skip the BIOS POST and drop onto the title grid |
| `--mode` | `classic` · `firewall` · `heist` · `overload` |
| `--skin` | `cyanwire` · `venom` · `matrix` · `solar` · `ghost` |
| `--speed` | `chill` · `normal` · `insane` |
| `-h` / `--help` | print usage and jack out |

Omitted flags keep whatever you last saved in config (or the factory defaults: CLASSIC / CYANWIRE / NORMAL).

---

## Controls

| Action | Keys |
|---|---|
| Move | **WASD** · **arrows** · **HJKL** |
| Breach / confirm | **Enter** · **Space** |
| Pause / back | **P** · **Esc** |
| Restart | **R** |
| Mute the BEL | **M** |
| Disconnect | **Q** · **Ctrl+C** (from the title screen) |

Menus: up/down to move, left/right to cycle MODE / SKIN / SPEED.

**Game over** is arcade cabinet: three-letter tag, left/right to pick a slot, up/down (or WASD) to spin the glyph, Enter to lock it into the Hall of Worms.

Any key skips the boot BIOS.

---

## Four ways to die

| Mode | What it is | Score |
|---|---|---|
| **CLASSIC** | Wrap the walls. Clean packets. The original sin. | ×1 |
| **FIREWALL** | Solid walls. Clip the edge and you trip the alarm. No second chances. | ×2 |
| **HEIST** | The room shrinks. Cores flee. Steal them before the walls eat you. | ×3 |
| **OVERLOAD** | Portals. Hunters. Chaos. Ghost to phase. Don't get packet-sniffed. | ×4 |

Speed is its own death wish: **CHILL** / **NORMAL** / **INSANE**. The grid also tightens its tick as you feed.

---

## Packets

| Food | Points | Notes |
|---|---|---|
| **BYTE** | +10 | standard packets. snack-sized. |
| **CLUSTER** | +30 | gold triple-node. grows you faster. |
| **CORE** | +80 | they flee. chase them. |
| **VOLT** | +20 | speed snack. eat enough and the world gets meaner. |

Chain eats within **~2.5 seconds** to build **COMBO**. Combo multiplies every packet. Drop it and the chain dies.

---

## Powerups

| Chip | What it does |
|---|---|
| **GHOST** | phase through yourself (and hunters) |
| **MAGNET** | packets drift toward the head |
| **OVERCLOCK** | the world slows. you don't. |
| **FORK** | score ×2 while it lasts |

They spawn rare. Grab them. The HUD burns the remaining seconds.

---

## Skins

| Skin | Vibe |
|---|---|
| **CYANWIRE** | factory neon. ice-blue spine, magenta eyes. |
| **VENOM** | hot magenta, poison trail. |
| **MATRIX** | phosphor green. the rain remembers. |
| **SOLAR** | gold / orange burn. |
| **GHOST** | ice-white, almost not there. |

Cycle them on the title screen or pass `--skin`. A swatch under the menu shows the current blood type.

---

## Ranks

Your peak score writes a title at CONNECTION LOST:

| Score | Rank |
|---|---|
| 0–99 | SCRIPT KIDDIE |
| 100–299 | PACKET RAT |
| 300–699 | SOCKET JOCKEY |
| 700–1499 | ROOTKIT ROOKIE |
| 1500–2999 | FIREWALL PHANTOM |
| 3000–5999 | ZERO-DAY SNAKE |
| 6000–9999 | L33T WORM |
| 10000–19999 | KERNEL DRAGON |
| 20000+ | GHOST IN THE SHELL |

The Hall of Worms keeps the top **20** runs: tag, score, mode, peak combo, length.

---

## Saves

```
~/.consnake/config.json    skin, mode, speed, mute, CRT, particles, shake
~/.consnake/scores.json    hall of worms
```

On Windows, `USERPROFILE` is used if `HOME` is unset. Config is flushed when you disconnect.

---

## Audio

**GRID BREACH** is a looping in-process chiptune (pulse bass, sequencer arp, detuned saw lead, analog-ish drums). Terminals don't have a MIDI port, so CONSNAKE synthesizes the score itself over the default audio device. No files to install. Mute with **M**.

If the machine has no output device, SFX fall back to a single terminal **BEL** (combo milestones and death only). UI navigation stays silent.

---

## License

MIT. See [LICENSE](LICENSE).

<p align="center">
<code>WASD</code> to slither · <code>ENTER</code> to breach · <code>Q</code> to jack out
</p>
