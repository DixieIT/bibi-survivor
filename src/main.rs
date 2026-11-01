#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod atmosphere;
mod enemies;
mod hud;
mod level;
mod pets;
mod player;
mod save;
mod upgrades;

use assets::{Assets, MapAssets};
use atmosphere::Atmosphere;
use enemies::Horde;
use hud::{Status, Ui};
use level::Level;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use pets::Companion;
use player::Player;
use upgrades::Upgrades;
use save::{Save, SavedRun, Score};
use upgrades::Offer;

/// Internal resolution; scaled up by whole multiples to the window.
const VIEW_W: f32 = 640.;
const VIEW_H: f32 = 360.;
/// Breather between picking a power-up and the next wave.
const WAVE_PAUSE: f32 = 4.;

enum Phase {
    Fighting,
    /// Wave cleared: the fight is frozen until she picks one of these.
    Choosing(Vec<Offer>),
    /// Time left before the next wave rises.
    Pause(f32),
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    color: Color,
}

/// Fisher-Yates shuffle. macroquad's `ChooseRandom::shuffle` never leaves an item
/// where it was, so the first of a list almost never came up first.
pub fn shuffle<T>(items: &mut [T]) {
    for i in (1..items.len()).rev() {
        items.swap(i, gen_range(0, i + 1));
    }
}

fn burst(particles: &mut Vec<Particle>, at: Vec2, count: usize, push: Vec2, color: Color) {
    for _ in 0..count {
        let spread = vec2(gen_range(-60., 60.), gen_range(-90., 0.));
        let vel = push * gen_range(30., 110.) + spread;
        particles.push(Particle { pos: at, vel, life: gen_range(0.2, 0.45), color });
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Bibi-Survivor".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

/// Puts a run on the board once, when it ends (she died, or a new run replaced it). Runs
/// started past wave 1 with `--wave` don't count. True if it set a new record for the map.
fn record_run(save: &mut Save, map: &str, horde: &Horde, first_wave: u32, recorded: &mut bool) -> bool {
    if *recorded || first_wave > 1 || horde.defeated == 0 {
        return false;
    }
    *recorded = true;
    save.submit(map, Score { wave: horde.wave, defeated: horde.defeated })
}

/// Saves the run as it stands at the start of a wave, so it can be resumed next session.
fn checkpoint(save: &mut Save, map: &str, horde: &Horde, player: &Player, first_wave: u32) {
    if first_wave > 1 {
        return;
    }
    save.run = Some(SavedRun { map: map.to_string(), wave: horde.wave, defeated: horde.defeated, hp: player.hp, upgrades: player.upgrades.clone() });
    save.store();
}

/// A fresh level, sky and heroine on `map`, and the horde from wave `wave`.
fn begin(map: &MapAssets, wave: u32) -> (Level, Atmosphere, Player, Horde) {
    let level = Level::new(map);
    let atmosphere = Atmosphere::new(&map.settings, vec2(VIEW_W, VIEW_H));
    let player = Player::new(level.spawn);
    (level, atmosphere, player, Horde::new(wave))
}

#[macroquad::main(window_conf)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now().to_bits());
    let mut assets = Assets::load();
    let maps = assets::list_maps();
    // `--map <id>` skips the menu and starts that map straight away.
    let args: Vec<String> = std::env::args().collect();
    let start_map = args.iter().position(|a| a == "--map").and_then(|i| args.get(i + 1));
    let mut selected = start_map.and_then(|id| maps.iter().position(|m| &m.id == id)).unwrap_or(0);
    let mut map = assets::load_map(&maps[selected].id);
    let mut in_menu = start_map.is_none();
    // `--wave <n>` starts every run from that wave (for testing later waves).
    let first_wave = args.iter().position(|a| a == "--wave").and_then(|i| args.get(i + 1)?.parse().ok()).unwrap_or(1).max(1);
    let mut level = Level::new(&map);
    let mut atmosphere = Atmosphere::new(&map.settings, vec2(VIEW_W, VIEW_H));
    let mut player = Player::new(level.spawn);
    let mut horde = Horde::new(first_wave);
    let mut particles: Vec<Particle> = Vec::new();
    let mut hitstop = 0.;
    let mut shake = 0.;
    // Screen flash when the player gets hit: red for health, blue for the shield.
    let mut hurt_flash: f32 = 0.;
    let mut flash_color = RED;
    // Text rising over the player's head ("SLASH!", "WAVE 2").
    let mut popup: Option<(String, Color)> = None;
    let mut popup_time: f32 = 0.;
    let mut phase = Phase::Fighting;
    // Rewards still to pick after this one: a fallen boss is worth two.
    let mut extra_picks = 0;
    // Follows whichever pet her upgrades say she has.
    let mut companion = Companion::default();
    let menu_art = hud::MenuArt::new(assets.menu.clone());
    let alpha_fix = hud::AlphaFix::new();
    let mut save = Save::load();
    // Whether this run is on the board yet, and whether it set a record.
    let mut recorded = false;
    let mut new_record = false;
    // A run is going (she's alive): Esc pauses it and the menu offers to resume it.
    let mut live = !in_menu;
    // Menu row under the cursor; with a run to resume, row 0 resumes it.
    let mut cursor = 0;
    // Map of the run in progress (the menu preview may wander off to others).
    let mut selected_run = selected;
    // A run started straight from `--map` isn't saved until its next wave begins, so
    // launching that way doesn't wipe out the run waiting to be resumed.

    let target = render_target(VIEW_W as u32, VIEW_H as u32);
    target.texture.set_filter(FilterMode::Nearest);
    let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., VIEW_W, VIEW_H));
    camera.render_target = Some(target.clone());
    let mut cam_pos = player.pos;

    loop {
        if in_menu {
            if is_key_pressed(KeyCode::Escape) {
                break;
            }
            // The paused run, or else the one saved last session (on a map that still exists).
            let saved = save.run.as_ref().and_then(|r| Some((maps.iter().position(|m| m.id == r.map)?, r.wave)));
            let resume = if live { Some((selected_run, horde.wave)) } else { saved };
            let offset = resume.is_some() as usize;
            let rows = offset + maps.len();
            let pressed = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k));
            let step = pressed(&[KeyCode::S, KeyCode::Down]) as usize + (rows - 1) * pressed(&[KeyCode::W, KeyCode::Up]) as usize;
            cursor = (cursor + step) % rows;
            // The preview follows the cursor.
            let shown = match resume {
                Some((run_map, _)) if cursor == 0 => run_map,
                _ => cursor - offset,
            };
            if shown != selected {
                selected = shown;
                map = assets::load_map(&maps[selected].id);
            }
            let start = pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::J]);
            hud::draw_menu(&menu_art, &maps, cursor, resume.map(|r| r.1), &map, save.best(&maps[selected].id));
            alpha_fix.apply();
            if start && resume.is_some() && cursor == 0 {
                if !live {
                    let run = save.run.clone().expect("a saved run to resume");
                    (level, atmosphere, player, horde) = begin(&map, run.wave);
                    player.hp = run.hp;
                    player.upgrades = run.upgrades;
                    player.restore_shield();
                    player.stamina = player.max_stamina();
                    horde.defeated = run.defeated;
                    phase = Phase::Fighting;
                    particles.clear();
                    cam_pos = player.pos;
                    recorded = false;
                    new_record = false;
                    live = true;
                    selected_run = selected;
                    popup = Some((format!("WAVE {}", horde.wave), Color::from_rgba(240, 110, 120, 255)));
                    popup_time = 1.8;
                }
                in_menu = false;
            } else if start {
                // A new run replaces whatever was going: that one goes on the board as it stood.
                if live {
                    record_run(&mut save, &maps[selected_run].id, &horde, first_wave, &mut recorded);
                } else if let Some(run) = save.run.take_if(|_| first_wave == 1) {
                    save.submit(&run.map, Score { wave: run.wave, defeated: run.defeated });
                }
                (level, atmosphere, player, horde) = begin(&map, first_wave);
                phase = Phase::Fighting;
                particles.clear();
                cam_pos = player.pos;
                in_menu = false;
                recorded = false;
                new_record = false;
                live = true;
                selected_run = selected;
                checkpoint(&mut save, &maps[selected].id, &horde, &player, first_wave);
            }
            next_frame().await;
            continue;
        }
        // Esc pauses: the run waits in the menu, ready to resume.
        if is_key_pressed(KeyCode::Escape) {
            in_menu = true;
            cursor = 0;
            next_frame().await;
            continue;
        }
        if is_key_pressed(KeyCode::F5) {
            record_run(&mut save, &maps[selected].id, &horde, first_wave, &mut recorded);
            recorded = false;
            new_record = false;
            assets = Assets::load();
            map = assets::load_map(&maps[selected].id);
            (level, atmosphere, player, horde) = begin(&map, first_wave);
            phase = Phase::Fighting;
            particles.clear();
            live = true;
            checkpoint(&mut save, &maps[selected].id, &horde, &player, first_wave);
        }

        let dt = get_frame_time().min(1. / 30.);
        if let Phase::Choosing(offers) = &phase {
            let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3];
            let picked = keys.iter().zip(offers).find(|(k, _)| is_key_pressed(**k)).map(|(_, &o)| o);
            if let Some(offer) = picked {
                player.upgrades.take(offer);
                if offer == Offer::Shield {
                    player.restore_shield();
                }
                popup = Some((format!("{}!", offer.title().to_uppercase()), Color::from_rgba(255, 214, 90, 255)));
                popup_time = 1.8;
                burst(&mut particles, player.pos - vec2(0., 12.), 24, Vec2::ZERO, Color::from_rgba(255, 214, 90, 255));
                let more = if extra_picks > 0 { player.upgrades.offers() } else { Vec::new() };
                extra_picks = 0;
                phase = if more.is_empty() { Phase::Pause(WAVE_PAUSE) } else { Phase::Choosing(more) };
            }
        } else if hitstop > 0. {
            hitstop -= dt;
        } else {
            player.set_wave(horde.wave);
            player.update(dt, &level, &assets.player);
            if let Some(dir) = player.take_wave() {
                horde.launch_wave(player.pos, dir, player.upgrades.slash_wave_damage());
            }
            level.update_flow(player.pos);
            let swing = player.swing(&assets.player);
            let events = horde.update(dt, &level, &mut player, swing, &assets);
            let pet = companion.update(dt, &mut player, &mut horde);
            for hit in pet.hits {
                burst(&mut particles, hit, 5, Vec2::ZERO, Color::from_rgba(180, 220, 255, 255));
            }
            if pet.healed {
                burst(&mut particles, player.pos - vec2(0., 11.), 8, Vec2::ZERO, Color::from_rgba(240, 110, 120, 255));
            }
            if horde.take_boss_slain() {
                popup = Some(("COLOSSUS SLAIN!".to_string(), Color::from_rgba(255, 214, 90, 255)));
                popup_time = 1.8;
                shake = 0.4;
            }
            if events.player_hit {
                hitstop = 0.08;
                shake = 0.2;
                hurt_flash = 0.25;
                if player.shield_flash > 0. {
                    flash_color = Color::new(0.3, 0.6, 1., 1.);
                    burst(&mut particles, player.pos - vec2(0., 11.), 14, Vec2::ZERO, Color::from_rgba(150, 210, 255, 255));
                } else {
                    flash_color = Color::new(0.8, 0., 0., 1.);
                }
            }
            for hit in events.hits {
                hitstop = 0.05;
                shake = 0.12;
                burst(&mut particles, hit, 8, vec2(player.facing, 0.), Color::from_rgba(239, 233, 220, 255));
            }
            if let Some(at) = events.healed {
                burst(&mut particles, at - vec2(0., 6.), 10, Vec2::ZERO, Color::from_rgba(240, 110, 120, 255));
            }
            if player.leech(events.landed) {
                burst(&mut particles, player.pos - vec2(0., 11.), 8, Vec2::ZERO, Color::from_rgba(240, 110, 120, 255));
            }
            match &mut phase {
                // No reward if she died before the wave was over.
                Phase::Fighting if player.alive() && horde.wave_cleared() => {
                    // A fallen boss is worth two rewards. Before the first boss (or after it, if
                    // she came without one) she picks a companion instead of a power-up.
                    let boss_down = enemies::boss_wave(horde.wave);
                    extra_picks = boss_down as u32;
                    let offers = if (boss_down || enemies::boss_wave(horde.wave + 1)) && player.upgrades.pet.is_none() {
                        Upgrades::companions()
                    } else {
                        player.upgrades.offers()
                    };
                    phase = if offers.is_empty() { Phase::Pause(WAVE_PAUSE) } else { Phase::Choosing(offers) };
                }
                Phase::Pause(t) => {
                    *t -= dt;
                    if *t <= 0. {
                        horde.start_wave(horde.wave + 1);
                        player.restore_shield();
                        checkpoint(&mut save, &maps[selected].id, &horde, &player, first_wave);
                        let call = if enemies::boss_wave(horde.wave) { format!("WAVE {}: THE COLOSSUS RISES", horde.wave) } else { format!("WAVE {}", horde.wave) };
                        popup = Some((call, Color::from_rgba(240, 110, 120, 255)));
                        popup_time = 1.8;
                        phase = Phase::Fighting;
                    }
                }
                _ => {}
            }
            for p in &mut particles {
                p.vel *= 1. - 4. * dt;
                p.pos += p.vel * dt;
                p.life -= dt;
            }
            particles.retain(|p| p.life > 0.);
        }
        shake -= dt;
        hurt_flash -= dt;
        popup_time -= dt;

        // Camera: follow with a little look-ahead, stay inside the map.
        let half = vec2(VIEW_W, VIEW_H) / 2.;
        let size = level.size();
        let look = player.pos - vec2(-player.facing * 24., 10.);
        cam_pos = cam_pos.lerp(look, 1. - (-5. * dt).exp());
        let mut center = vec2(
            cam_pos.x.clamp(half.x, (size.x - half.x).max(half.x)),
            cam_pos.y.clamp(half.y, (size.y - half.y).max(half.y)),
        );
        if shake > 0. {
            center += vec2(gen_range(-2., 2.), gen_range(-2., 2.));
        }
        camera.target = center.round();

        set_camera(&camera);
        clear_background(BLACK);
        level.draw(&map);
        horde.draw_flame_marks();
        horde.draw_hearts(&assets);
        // Whoever stands lower on screen is in front.
        let mut order: Vec<(Vec2, Option<usize>)> = horde.positions().map(|(p, i)| (p, Some(i))).collect();
        order.push((player.pos, None));
        order.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
        let draw = |who: Option<usize>| match who {
            Some(i) => horde.draw_one(i, &assets),
            None => player.draw(&assets),
        };
        for &(_, who) in &order {
            draw(who);
        }
        // Cut-outs like tree crowns cover whoever is behind them; whoever is in
        // front was painted over too, so draw them again on top. One she's behind turns
        // see-through, so she never disappears.
        for overlay in &mut level.overlays {
            overlay.update_fade(player.pos, dt);
        }
        for overlay in &level.overlays {
            overlay.draw(&map);
            for &(feet, who) in &order {
                if overlay.near(feet) && !overlay.hides(feet) {
                    draw(who);
                }
            }
        }
        horde.draw_arrows(&assets);
        companion.draw(&player);
        // Night, fog and firelight; she carries a faint light of her own.
        let view = Rect::new(camera.target.x - half.x, camera.target.y - half.y, VIEW_W, VIEW_H);
        atmosphere.update(dt, view);
        let glows: Vec<(Vec2, f32)> = std::iter::once((player.pos - vec2(0., 10.), 110.)).chain(horde.glows()).chain(companion.glows(&player)).collect();
        atmosphere.draw(view, &glows);
        for p in &particles {
            draw_rectangle(p.pos.x.round(), p.pos.y.round(), 2., 2., p.color);
        }
        if let Some((text, color)) = popup.as_ref().filter(|_| popup_time > 0.) {
            let rise = (1.8 - popup_time) * 10.;
            let pos = player.pos - vec2(hud::text_width(text) / 2., 38. + rise);
            hud::text_shadowed(text, pos.x.round(), pos.y.round(), 1., *color);
        }

        set_default_camera();
        clear_background(BLACK);
        let scale = (screen_width() / VIEW_W).min(screen_height() / VIEW_H).floor().max(1.);
        let dest = vec2(VIEW_W, VIEW_H) * scale;
        let (view_x, view_y) = (((screen_width() - dest.x) / 2.).floor(), ((screen_height() - dest.y) / 2.).floor());
        draw_texture_ex(
            &target.texture,
            view_x,
            view_y,
            WHITE,
            // Render targets come out upside down with a y-down camera.
            DrawTextureParams { dest_size: Some(dest), flip_y: true, ..Default::default() },
        );
        let ui = Ui::new(Rect::new(view_x, view_y, dest.x, dest.y), VIEW_W);
        let status = Status {
            player: &player,
            wave: horde.wave,
            remaining: horde.remaining(),
            defeated: horde.defeated,
            next_wave: if let Phase::Pause(t) = phase { Some(t) } else { None },
            time: get_time() as f32,
        };
        hud::draw_hud(&ui, &status);
        if let Some((hp, max)) = horde.boss() {
            hud::draw_boss_bar(&ui, hp, max);
        }
        if let Phase::Choosing(offers) = &phase {
            hud::draw_choice(&ui, horde.wave, offers, &player, extra_picks > 0, get_time() as f32);
        }

        if hurt_flash > 0. {
            let c = flash_color;
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(c.r, c.g, c.b, hurt_flash * 0.8));
        }
        if !player.alive() {
            // The run is over: on the board, and nothing left to resume. A `--wave` test
            // run never saved, so it leaves the saved run alone.
            if live {
                new_record = record_run(&mut save, &maps[selected].id, &horde, first_wave, &mut recorded);
                live = false;
                if first_wave == 1 && save.run.take().is_some() {
                    save.store();
                }
            }
            let best = save.best(&maps[selected].id);
            hud::draw_game_over(&ui, horde.wave, horde.defeated, best, new_record, get_time() as f32);
        }
        alpha_fix.apply();

        next_frame().await;
    }
}
