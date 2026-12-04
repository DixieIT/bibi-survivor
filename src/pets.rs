use crate::assets::Assets;
use crate::enemies::Horde;
use crate::player::Player;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

/// A companion chosen after the first boss, levelled up like any power-up.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pet {
    /// Bites the nearest skeleton and heals her as much as it bit.
    Bat,
    /// Little ghost fires circling her: they snuff out arrows and fireballs, and burst when
    /// skeletons come close, burning everyone around. A guard, not a hunter.
    Wisp,
    /// Hunts the ones that keep their distance (archers, mages, shamans) with heavy dives.
    Raven,
}

pub const MAX_PET_LEVEL: u32 = 3;
const BAT_DAMAGE: [i32; 3] = [1, 2, 3];
const BAT_EVERY: [f32; 3] = [3., 2.6, 2.2];
const BAT_RANGE: f32 = 140.;
/// Two wisps at first, three from the next level. Each bursts over this radius when
/// skeletons come that close to it, then needs a while to flare up again.
const WISP_COUNT: [usize; 3] = [2, 3, 3];
const WISP_DAMAGE: [i32; 3] = [2, 2, 3];
const WISP_EVERY: [f32; 3] = [3.5, 3., 2.5];
const WISP_BURST: f32 = 22.;
/// How long the ring of a burst shows.
const WISP_FLASH: f32 = 0.3;
/// How close an arrow or fireball must pass an orbiting wisp to be snuffed out.
const WISP_SNUFF: f32 = 8.;
const WISP_ORBIT: f32 = 30.;
/// Radians per second.
const WISP_SPIN: f32 = 2.2;
const WISP_FPS: f32 = 10.;
const RAVEN_DAMAGE: [i32; 3] = [3, 5, 7];
const RAVEN_EVERY: [f32; 3] = [3., 2.5, 2.];
const RAVEN_RANGE: f32 = 230.;
/// How fast bat and raven fly to a target and back (px/s).
const FLY_SPEED: f32 = 260.;
/// Bat and raven sheets: 16x16 frames (the bat halved from a 32x32 sheet by averaging, the
/// raven drawn by tools/make_raven.py), and how fast they flap (frames per second).
const PET_FRAME: f32 = 16.;
const BAT_FPS: f32 = 12.;
const RAVEN_FPS: f32 = 9.;

impl Pet {
    pub const ALL: [Pet; 3] = [Pet::Bat, Pet::Wisp, Pet::Raven];

    pub fn name(self) -> &'static str {
        match self {
            Pet::Bat => "Bat",
            Pet::Wisp => "Will-o'-wisp",
            Pet::Raven => "Raven",
        }
    }

    /// What it does at `level` (1 to MAX_PET_LEVEL).
    pub fn describe(self, level: u32) -> String {
        let i = (level.clamp(1, MAX_PET_LEVEL) - 1) as usize;
        match self {
            Pet::Bat => format!("Bites for {} damage every {}s and heals you as much", BAT_DAMAGE[i], BAT_EVERY[i]),
            Pet::Wisp => format!(
                "{} wisps guard you: snuff out arrows, burst for {} damage up close",
                WISP_COUNT[i],
                WISP_DAMAGE[i]
            ),
            Pet::Raven => format!("Dives at archers, mages and shamans for {} damage every {}s", RAVEN_DAMAGE[i], RAVEN_EVERY[i]),
        }
    }
}

/// Bat and raven: resting by her, flying out to a target, flying back.
#[derive(Clone, Copy)]
enum Flight {
    Resting,
    Out(u32),
    Back,
}

#[derive(Clone, Copy, Default)]
struct Wisp {
    pos: Vec2,
    /// Until it can burst again.
    cooldown: f32,
    /// Time left on the ring of its last burst.
    flash: f32,
}

/// What the companion did this frame, for sparks and the heal burst.
#[derive(Default)]
pub struct PetEvents {
    pub hits: Vec<Vec2>,
    pub healed: bool,
}

/// The companion in play, following whatever pet her upgrades say she has.
#[derive(Default)]
pub struct Companion {
    pet: Option<Pet>,
    pos: Vec2,
    /// How it moved last frame, to turn the bat the way it flies.
    vel: Vec2,
    flight: Option<Flight>,
    cooldown: f32,
    time: f32,
    wisps: Vec<Wisp>,
}

impl Companion {
    pub fn update(&mut self, dt: f32, player: &mut Player, horde: &mut Horde) -> PetEvents {
        let mut events = PetEvents::default();
        let pet = player.upgrades.pet;
        if pet != self.pet {
            *self = Companion { pet, pos: player.pos - vec2(0., 20.), flight: Some(Flight::Resting), cooldown: 1., ..Default::default() };
        }
        let Some(pet) = pet else { return events };
        self.time += dt;
        let level = player.upgrades.pet_level.clamp(1, MAX_PET_LEVEL);
        let i = (level - 1) as usize;
        if !player.alive() {
            return events;
        }
        if pet == Pet::Wisp {
            self.update_wisps(dt, player.pos, level, horde, &mut events);
            return events;
        }

        // Bat and raven perch by her shoulder, then fly out at a target and come back.
        let lift = vec2(12., -24.);
        let perch = player.pos + vec2(-player.facing * lift.x, lift.y + (self.time * 4.).sin() * 2.);
        let before = self.pos;
        self.cooldown -= dt;
        let flight = self.flight.unwrap_or(Flight::Resting);
        let step = FLY_SPEED * dt;
        self.flight = Some(match flight {
            Flight::Resting => {
                self.pos = self.pos.lerp(perch, 1. - (-8. * dt).exp());
                let target = if self.cooldown <= 0. {
                    match pet {
                        Pet::Bat => horde.target(player.pos, BAT_RANGE, false),
                        _ => horde.target(player.pos, RAVEN_RANGE, true),
                    }
                } else {
                    None
                };
                match target {
                    Some((id, _)) => Flight::Out(id),
                    None => Flight::Resting,
                }
            }
            Flight::Out(id) => match horde.position_of(id) {
                // The skeleton fell before it got there.
                None => Flight::Back,
                Some(at) => {
                    let goal = at - vec2(0., 12.);
                    let to = goal - self.pos;
                    if to.length() > step {
                        self.pos += to.normalize() * step;
                        Flight::Out(id)
                    } else {
                        self.pos = goal;
                        let (damage, every) = match pet {
                            Pet::Bat => (BAT_DAMAGE[i], BAT_EVERY[i]),
                            _ => (RAVEN_DAMAGE[i], RAVEN_EVERY[i]),
                        };
                        if let Some(hit) = horde.strike(id, damage, to.normalize_or_zero()) {
                            events.hits.push(hit);
                            if pet == Pet::Bat && player.heal(damage) {
                                events.healed = true;
                            }
                        }
                        self.cooldown = every;
                        Flight::Back
                    }
                }
            },
            Flight::Back => {
                let to = perch - self.pos;
                if to.length() > step {
                    self.pos += to.normalize() * step;
                    Flight::Back
                } else {
                    Flight::Resting
                }
            }
        });
        if dt > 0. {
            self.vel = (self.pos - before) / dt;
        }
        events
    }

    /// Wisp `k`'s place in the circle around her.
    fn slot(&self, around: Vec2, k: usize, count: usize) -> Vec2 {
        let angle = self.time * WISP_SPIN + k as f32 * std::f32::consts::TAU / count as f32;
        around - vec2(0., 12.) + Vec2::from_angle(angle) * vec2(WISP_ORBIT, WISP_ORBIT * 0.7)
    }

    fn update_wisps(&mut self, dt: f32, around: Vec2, level: u32, horde: &mut Horde, events: &mut PetEvents) {
        let i = (level - 1) as usize;
        let count = WISP_COUNT[i];
        // A new one starts in its place, ready a little later than the others.
        while self.wisps.len() < count {
            let k = self.wisps.len();
            let pos = self.slot(around, k, count);
            self.wisps.push(Wisp { pos, cooldown: 0.6 + k as f32 * 0.5, flash: 0. });
        }
        for k in 0..count {
            let slot = self.slot(around, k, count);
            let w = &mut self.wisps[k];
            w.cooldown -= dt;
            w.flash -= dt;
            w.pos = w.pos.lerp(slot, 1. - (-12. * dt).exp());
            events.hits.extend(horde.snuff(w.pos, WISP_SNUFF));
            // It only flares up at skeletons that come close: it guards her, it doesn't hunt.
            if w.cooldown <= 0. {
                let burnt = horde.blast(w.pos, WISP_BURST, WISP_DAMAGE[i]);
                if !burnt.is_empty() {
                    events.hits.push(w.pos);
                    events.hits.extend(burnt);
                    w.cooldown = WISP_EVERY[i];
                    w.flash = WISP_FLASH;
                }
            }
        }
    }

    /// Wisps light up the dark; bat and raven carry a faint light so they can be seen.
    /// (position, radius).
    pub fn glows(&self) -> Vec<(Vec2, f32)> {
        match self.pet {
            None => Vec::new(),
            Some(Pet::Wisp) => self.wisps.iter().map(|w| (w.pos, 44.)).collect(),
            Some(_) => vec![(self.pos, 85.)],
        }
    }

    pub fn draw(&self, assets: &Assets) {
        match self.pet {
            None => {}
            Some(Pet::Wisp) => {
                for (k, w) in self.wisps.iter().enumerate() {
                    // The ring of its last burst, spreading out and fading.
                    if w.flash > 0. {
                        let t = 1. - w.flash / WISP_FLASH;
                        draw_circle_lines(w.pos.x.round(), w.pos.y.round(), WISP_BURST * (0.4 + 0.6 * t), 1.5, Color::new(0.5, 0.9, 1., 1. - t));
                    }
                    // Dimmed while it gathers itself to burst again.
                    let tint = if w.cooldown > 0. { Color::new(0.75, 0.75, 0.75, 0.8) } else { WHITE };
                    let frame = (self.time * WISP_FPS + k as f32 * 1.3) as u32 % 4;
                    let source = Rect::new(frame as f32 * PET_FRAME, 0., PET_FRAME, PET_FRAME);
                    let corner = (w.pos - PET_FRAME / 2.).round();
                    draw_texture_ex(&assets.wisp, corner.x, corner.y, tint, DrawTextureParams { source: Some(source), ..Default::default() });
                }
            }
            Some(pet) => {
                // Sheet rows: facing us, flying right, flying away, flying left. Resting, it faces us.
                let (sheet, fps) = if pet == Pet::Bat { (&assets.bat, BAT_FPS) } else { (&assets.raven, RAVEN_FPS) };
                let moving = !matches!(self.flight, Some(Flight::Resting) | None);
                let row = match self.vel {
                    _ if !moving => 0,
                    v if v.x.abs() > v.y.abs() => if v.x > 0. { 1 } else { 3 },
                    v if v.y < 0. => 2,
                    _ => 0,
                };
                let frame = (self.time * fps) as u32 % 4;
                let source = Rect::new(frame as f32 * PET_FRAME, row as f32 * PET_FRAME, PET_FRAME, PET_FRAME);
                draw_shadow(self.pos + vec2(0., 22.));
                let corner = (self.pos - PET_FRAME / 2.).round();
                draw_texture_ex(sheet, corner.x, corner.y, WHITE, DrawTextureParams { source: Some(source), ..Default::default() });
            }
        }
    }
}

fn draw_shadow(at: Vec2) {
    draw_ellipse(at.x.round(), at.y.round(), 4., 1.5, 0., Color::new(0., 0., 0., 0.25));
}
