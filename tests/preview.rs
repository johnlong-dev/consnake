//! Offline frame dump so we can actually look at the game without a TTY.
use std::fs;
use std::path::Path;

use rand::SeedableRng;

use consnake::game::World;
use consnake::render::buffer::Framebuf;
use consnake::render::effects::PostFx;
use consnake::render::paint_world;
use consnake::render::particles::ParticleSystem;
use consnake::types::*;
use consnake::ui;

fn write_ppm(path: &Path, w: u32, h: u32, rgb: &[u8], scale: u32) {
    let sw = w * scale;
    let sh = h * scale;
    let mut body = String::new();
    body.push_str(&format!("P3\n{sw} {sh}\n255\n"));
    for y in 0..sh {
        for x in 0..sw {
            let sx = (x / scale) as usize;
            let sy = (y / scale) as usize;
            let i = (sy * w as usize + sx) * 3;
            body.push_str(&format!("{} {} {}\n", rgb[i], rgb[i + 1], rgb[i + 2]));
        }
    }
    fs::write(path, body).unwrap();
}

fn dump(name: &str, fb: &Framebuf) {
    let dir = Path::new("target/preview");
    let _ = fs::create_dir_all(dir);
    let (w, h, rgb) = fb.raster_rgb();
    write_ppm(&dir.join(format!("{name}.ppm")), w, h, &rgb, 6);
}

#[test]
fn dump_preview_frames() {
    let cols = 100u16;
    let rows = 32u16;
    let layout = Layout::compute(cols, rows);
    let mut fx = PostFx::default();
    fx.crt = true;
    let mut particles = ParticleSystem::new();
    let mut rng = rand::rngs::SmallRng::seed_from_u64(7);

    // Boot
    let mut fb = Framebuf::new(cols, rows);
    ui::paint_boot(&mut fb, 2.1);
    dump("01_boot", &fb);

    // Live demo + title
    let mut demo = World::new(
        layout.grid_w,
        layout.grid_h,
        Mode::Classic,
        Speed::Chill,
        42,
    );
    for _ in 0..50 {
        demo.auto_steer();
        demo.update(0.12);
        let _ = demo.drain_events();
    }
    let mut fb = Framebuf::new(cols, rows);
    paint_world(
        &mut fb,
        &demo,
        &layout,
        Skin::Cyanwire,
        &fx,
        &particles,
        3.2,
        true,
    );
    ui::paint_title(&mut fb, 2.4, 0, Mode::Heist, Skin::Venom, 12345);
    dump("02_title", &fb);

    // Classic play with combo juice
    let mut world = World::new(
        layout.grid_w,
        layout.grid_h,
        Mode::Classic,
        Speed::Normal,
        99,
    );
    world.combo = 6;
    world.combo_t = 1.8;
    world.score = 2460;
    for _ in 0..30 {
        world.auto_steer();
        world.update(0.1);
        let evs = world.drain_events();
        for e in evs {
            if let GameEvent::Ate { pos, .. } = e {
                let (x, y) = layout.cell_to_px(pos);
                particles.burst(&mut rng, x, y, consnake::palette::CYAN, 16, 28.0);
                particles.ring(x, y, consnake::palette::CYAN_HOT);
            }
        }
    }
    particles.update(0.05);
    fx.eat_juice(6, consnake::palette::CYAN);
    fx.update(0.016, 4.0);
    let mut fb = Framebuf::new(cols, rows);
    paint_world(
        &mut fb,
        &world,
        &layout,
        Skin::Cyanwire,
        &fx,
        &particles,
        4.0,
        true,
    );
    ui::paint_hud(&mut fb, &world, &layout, Skin::Cyanwire, 9000, false);
    dump("03_play_classic", &fb);

    // Overload: portals + hunters
    let mut over = World::new(
        layout.grid_w,
        layout.grid_h,
        Mode::Overload,
        Speed::Normal,
        123,
    );
    for _ in 0..40 {
        over.auto_steer();
        over.update(0.1);
        let _ = over.drain_events();
    }
    let mut fb = Framebuf::new(cols, rows);
    paint_world(
        &mut fb,
        &over,
        &layout,
        Skin::Matrix,
        &fx,
        &ParticleSystem::new(),
        5.5,
        true,
    );
    ui::paint_hud(&mut fb, &over, &layout, Skin::Matrix, 400, false);
    dump("04_play_overload", &fb);

    // Heist shrink walls
    let mut heist = World::new(layout.grid_w, layout.grid_h, Mode::Heist, Speed::Normal, 7);
    heist.inset = 2;
    let mut fb = Framebuf::new(cols, rows);
    paint_world(
        &mut fb,
        &heist,
        &layout,
        Skin::Solar,
        &fx,
        &ParticleSystem::new(),
        8.0,
        true,
    );
    ui::paint_hud(&mut fb, &heist, &layout, Skin::Solar, 1200, false);
    dump("05_play_heist", &fb);

    // Death / game over
    let mut dead = World::new(
        layout.grid_w,
        layout.grid_h,
        Mode::Firewall,
        Speed::Insane,
        3,
    );
    for _ in 0..20 {
        dead.auto_steer();
        dead.update(0.1);
        let _ = dead.drain_events();
    }
    dead.alive = false;
    dead.death = Some(Death::Firewall);
    dead.death_t = 0.45;
    dead.score = 4800;
    dead.combo_peak = 11;
    fx.death_juice();
    fx.update(0.05, 9.0);
    let mut fb = Framebuf::new(cols, rows);
    paint_world(
        &mut fb,
        &dead,
        &layout,
        Skin::Venom,
        &fx,
        &ParticleSystem::new(),
        9.0,
        true,
    );
    ui::paint_hud(&mut fb, &dead, &layout, Skin::Venom, 4800, false);
    ui::paint_gameover(&mut fb, &dead, "ACE", true, 1.2, 1, 1);
    dump("06_gameover", &fb);

    ui::paint_help(&mut fb);
    dump("07_help", &fb);

    let board = consnake::persist::Scoreboard {
        entries: vec![consnake::persist::ScoreEntry {
            name: "ACE".into(),
            score: 12000,
            mode: Mode::Overload,
            combo: 14,
            length: 42,
            when: "2026-08-28 12:00 UTC".into(),
        }],
    };
    let mut fb = Framebuf::new(cols, rows);
    ui::paint_scores(&mut fb, &board, 1.0);
    dump("08_scores", &fb);
}
