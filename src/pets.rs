use crate::enemies::Horde;
use crate::player::Player;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

/// A companion chosen before the first boss, levelled up like any power-up.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pet {
    /// Bites the nearest skeleton and heals her as much as it bit.
    Bat,
    /// Little fires circling her: they burn skeletons they touch and snuff out arrows and fireballs.
    Wisp,
    /// Hunts the ones that keep their distance (archers, mages, shamans) with heavy dives.
    Raven,
}

pub const MAX_PET_LEVEL: u32 = 3;
const BAT_DAMAGE: [i32; 3] = [1, 2, 3];
const BAT_EVERY: [f32; 3] = [3., 2.6, 2.2];
const BAT_RANGE: f32 = 140.;
const WISP_DAMAGE: [i32; 3] = [1, 1, 2];
const WISP_RADIUS: f32 = 28.;
const WISP_SIZE: f32 = 6.;
/// Radians per second.
const WISP_SPIN: f32 = 2.6;
const RAVEN_DAMAGE: [i32; 3] = [2, 3, 5];
const RAVEN_EVERY: [f32; 3] = [3., 2.5, 2.];
const RAVEN_RANGE: f32 = 230.;
/// How fast bat and raven fly to a target and back (px/s).
const FLY_SPEED: f32 = 260.;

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
            Pet::Wisp => format!("{} fire{} circling you: {} damage on touch, burns arrows and fireballs", i + 1, if i == 0 { "" } else { "s" }, WISP_DAMAGE[i]),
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
    flight: Option<Flight>,
    cooldown: f32,
    time: f32,
}

impl Companion {
    pub fn update(&mut self, dt: f32, player: &mut Player, horde: &mut Horde) -> PetEvents {
        let mut events = PetEvents::default();
        let pet = player.upgrades.pet;
        if pet != self.pet {
            *self = Companion { pet, pos: player.pos - vec2(0., 20.), flight: Some(Flight::Resting), cooldown: 1., time: 0. };
        }
        let Some(pet) = pet else { return events };
        self.time += dt;
        let level = player.upgrades.pet_level.clamp(1, MAX_PET_LEVEL);
        let i = (level - 1) as usize;
        if !player.alive() {
            return events;
        }
        if pet == Pet::Wisp {
            for center in self.wisps(player.pos, level) {
                events.hits.extend(horde.scorch(center, WISP_SIZE, WISP_DAMAGE[i]));
            }
            return events;
        }

        // Bat and raven perch by her shoulder, then fly out at a target and come back.
        let perch = player.pos + vec2(-player.facing * 12., -24. + (self.time * 4.).sin() * 2.);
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
        events
    }

    /// Where each wisp is, circling her.
    fn wisps(&self, around: Vec2, level: u32) -> Vec<Vec2> {
        (0..level)
            .map(|k| {
                let angle = self.time * WISP_SPIN + k as f32 * std::f32::consts::TAU / level as f32;
                around - vec2(0., 10.) + Vec2::from_angle(angle) * vec2(WISP_RADIUS, WISP_RADIUS * 0.7)
            })
            .collect()
    }

    /// Wisps light up the dark; bat and raven carry a faint light so they can be seen.
    /// (position, radius).
    pub fn glows(&self, player: &Player) -> Vec<(Vec2, f32)> {
        match self.pet {
            None => Vec::new(),
            Some(Pet::Wisp) => self.wisps(player.pos, player.upgrades.pet_level.max(1)).into_iter().map(|p| (p, 40.)).collect(),
            Some(_) => vec![(self.pos, 85.)],
        }
    }

    pub fn draw(&self, player: &Player) {
        match self.pet {
            None => {}
            Some(Pet::Wisp) => {
                for (k, p) in self.wisps(player.pos, player.upgrades.pet_level.max(1)).into_iter().enumerate() {
                    let flicker = (self.time * 14. + k as f32 * 2.).sin();
                    draw_circle(p.x.round(), p.y.round(), 4.5 + flicker * 0.5, Color::new(0.35, 0.8, 1., 0.35));
                    draw_circle(p.x.round(), p.y.round(), 3., Color::new(0.55, 0.92, 1., 0.9));
                    draw_circle(p.x.round(), (p.y - 1.).round(), 1.5, Color::new(0.95, 1., 1., 1.));
                }
            }
            Some(pet) => {
                let flap = (self.time * if pet == Pet::Bat { 14. } else { 9. }) as i32 % 2 == 0;
                let rows: &[&str] = match (pet, flap) {
                    (Pet::Bat, true) => &BAT_UP,
                    (Pet::Bat, false) => &BAT_DOWN,
                    (_, true) => &RAVEN_UP,
                    (_, false) => &RAVEN_DOWN,
                };
                let facing = if matches!(self.flight, Some(Flight::Resting)) { player.facing } else { 1. };
                draw_shadow(self.pos + vec2(0., 22.));
                draw_bitmap(rows, self.pos, facing < 0., pet);
            }
        }
    }
}

// k outline, b body, w highlight, r eye.
const BAT_UP: [&str; 6] = ["k.......k", "bk.....kb", "bbk.k.kbb", ".bbkbkbb.", "..bbrbb..", "...kkk..."];
const BAT_DOWN: [&str; 6] = [".........", "....k....", "...kbk...", ".kbbrbbk.", "bbk.b.kbb", "k...k...k"];
const RAVEN_UP: [&str; 6] = ["kk.....kk", ".bk...kb.", "..bkkkb..", "..kbbbkrk", "...bbbkkw", "....kk..."];
const RAVEN_DOWN: [&str; 6] = [".........", "....kkk..", "...kbbbkr", ".kbbbbbkw", "bk..bb...", "k...kk..."];

fn draw_bitmap(rows: &[&str], center: Vec2, flip: bool, pet: Pet) {
    // Light enough to stand out on the dark ground: a violet bat, a slate-blue raven.
    let body = if pet == Pet::Bat { Color::from_rgba(132, 92, 156, 255) } else { Color::from_rgba(92, 100, 128, 255) };
    let (w, h) = (rows[0].len() as f32, rows.len() as f32);
    let origin = (center - vec2(w, h) / 2.).round();
    for (j, row) in rows.iter().enumerate() {
        for (i, b) in row.bytes().enumerate() {
            let c = match b {
                b'k' => Color::from_rgba(14, 10, 14, 255),
                b'b' => body,
                b'w' => Color::from_rgba(240, 200, 90, 255),
                b'r' => Color::from_rgba(230, 60, 50, 255),
                _ => continue,
            };
            let x = if flip { w - 1. - i as f32 } else { i as f32 };
            draw_rectangle(origin.x + x, origin.y + j as f32, 1., 1., c);
        }
    }
}

fn draw_shadow(at: Vec2) {
    draw_ellipse(at.x.round(), at.y.round(), 4., 1.5, 0., Color::new(0., 0., 0., 0.25));
}
