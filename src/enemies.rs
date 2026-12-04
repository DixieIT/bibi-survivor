use crate::assets::Assets;
use crate::level::{Level, Swing};
use crate::player::Player;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const SPEED: f32 = 34.;
const MAX_ALIVE: usize = 40;
/// Time between risings: shorter in later waves, down to the minimum.
const SPAWN_EVERY: f32 = 1.3;
const SPAWN_EVERY_MIN: f32 = 0.35;
const SPAWN_SPEEDUP: f32 = 0.1;
const SPAWN_DISTANCE: f32 = 300.;
/// Every wave after the first, skeletons rise with this much more health, move this much
/// faster (up to the cap) and wait this much less between attacks (down to the floor).
const HP_PER_WAVE: f32 = 0.1;
/// The first waves are frailer: wave 1 skeletons have this much less health, wave 2 one less
/// than that, and so on (never below 1).
const EARLY_FRAILTY: i32 = 2;
const SPEED_PER_WAVE: f32 = 0.02;
const MAX_SPEEDUP: f32 = 1.3;
const HASTE_PER_WAVE: f32 = 0.03;
const MIN_COOLDOWN: f32 = 0.7;
const RISE_TIME: f32 = 0.6;
const CORPSE_TIME: f32 = 0.8;
const REACH: f32 = 10.;
const FEET: Vec2 = vec2(8., 4.);
const ATTACK_RANGE: f32 = 15.;
const STRIKE_RANGE: f32 = 20.;
const WINDUP: f32 = 0.45;
const STRIKE: f32 = 0.15;
const ATTACK_COOLDOWN: f32 = 0.9;
const ARCHER_RANGE: f32 = 140.;
const ARCHER_KEEP_AWAY: f32 = 64.;
const AIM: f32 = 0.7;
const LOOSE: f32 = 0.25;
const SHOOT_COOLDOWN: f32 = 1.8;
const ARROW_SPEED: f32 = 170.;
const ARROW_LIFE: f32 = 2.5;
const ARROW_HEIGHT: f32 = 10.;
/// Some archers loose a fan of this many arrows, this far apart (radians).
const VOLLEY: usize = 3;
const VOLLEY_SPREAD: f32 = 0.22;
/// Marksmen shoot heavy golden arrows that hit harder.
const HEAVY_ARROW_DAMAGE: i32 = 2;
const MAGE_RANGE: f32 = 120.;
const MAGE_KEEP_AWAY: f32 = 72.;
const CAST: f32 = 0.9;
const CAST_RECOVER: f32 = 0.3;
const CAST_COOLDOWN: f32 = 3.2;
/// A mage's fireballs fly out in a ring, slower than arrows.
const FIREBALLS: usize = 8;
const FIREBALL_SPEED: f32 = 85.;
const FIREBALL_LIFE: f32 = 3.;
/// From this wave a mage's ring is bigger and, once out this far, stops and circles
/// the mage (following it) for a while.
const ORBIT_FROM_WAVE: u32 = 8;
const ORBIT_FIREBALLS: usize = 12;
const ORBIT_RADIUS: f32 = 44.;
/// Radians per second.
const ORBIT_SPIN: f32 = 2.2;
const ORBIT_TIME: f32 = 3.;
/// Shaman: calls fire down from the sky, from far away and without seeing her. Each
/// call marks one spot under her and the rest around the shaman, which burn after a warning.
const SHAMAN_RANGE: f32 = 180.;
const SHAMAN_KEEP_AWAY: f32 = 110.;
const CALL: f32 = 1.2;
const CALL_RECOVER: f32 = 0.4;
const CALL_COOLDOWN: f32 = 4.5;
const FLAMES: usize = 6;
const FLAME_REACH: f32 = 170.;
const FLAME_WARN: f32 = 0.9;
const FLAME_BURN: f32 = 0.5;
const FLAME_RADIUS: f32 = 13.;
/// A shaman's fire hurts one more every this many waves after shamans first appear;
/// blue fire one more again.
const SHAMAN_FROM_WAVE: u32 = 7;
const SHAMAN_DAMAGE_EVERY: u32 = 4;
/// Chargers: from this far away and in sight, a tank braces, then rushes in a straight line.
/// A sword blow stops the charge and staggers it; so does running into a wall.
const CHARGE_MIN: f32 = 44.;
const CHARGE_MAX: f32 = 150.;
const CHARGE_WINDUP: f32 = 0.7;
const CHARGE_TIME: f32 = 0.75;
const CHARGE_SPEED: f32 = 190.;
const CHARGE_DAMAGE: i32 = 3;
const CHARGE_COOLDOWN: f32 = 4.5;
const STAGGER: f32 = 1.2;
const BONK: f32 = 0.6;
const HEART_CHANCE: f32 = 0.06;
const HEART_HEAL: i32 = 2;
const HEART_LIFE: f32 = 12.;
/// Stronger variants turn up from a wave on, more often every wave, up to a cap:
/// (first wave, chance added per wave, cap).
const VOLLEY_CHANCE: (u32, f32, f32) = (3, 0.12, 0.8);
const HEAVY_CHANCE: (u32, f32, f32) = (6, 0.08, 0.6);
const BLUE_FIRE_CHANCE: (u32, f32, f32) = (9, 0.1, 0.7);
const CHARGER_CHANCE: (u32, f32, f32) = (5, 0.1, 0.6);
/// Every tenth wave the Bone Colossus rises with the rest: a giant tank that always
/// charges and can't be knocked about. Its health grows with each tenth wave.
const BOSS_EVERY: u32 = 10;
const BOSS_HP: i32 = 120;
const BOSS_SCALE: f32 = 2.2;
const BOSS_HEARTS: usize = 3;
const WAVE_SPEED: f32 = 220.;
const WAVE_RANGE: f32 = 110.;

struct Heart {
    pos: Vec2,
    age: f32,
}

/// The slash wave thrown by every swing at slash level 4.
struct SlashWave {
    pos: Vec2,
    dir: Vec2,
    traveled: f32,
    hit: Vec<u32>,
    damage: i32,
}

/// Whether wave `n` brings a boss.
pub fn boss_wave(n: u32) -> bool {
    n % BOSS_EVERY == 0
}

/// The chance of a variant in wave `n`.
fn chance((from, per_wave, cap): (u32, f32, f32), n: u32) -> f32 {
    if n < from { 0. } else { ((n - from + 1) as f32 * per_wave).min(cap) }
}

/// A tank's charge: bracing until `CHARGE_WINDUP` (still turning to follow her), then rushing.
#[derive(Clone, Copy)]
struct Charge {
    t: f32,
    dir: Vec2,
    hit: bool,
}

pub struct Events {
    pub hits: Vec<Vec2>,
    pub player_hit: bool,
    pub healed: Option<Vec2>,
    /// Blows that landed on skeletons this frame (for life steal).
    pub landed: u32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Melee,
    Archer,
    /// Slow, sturdy melee skeleton that hits twice as hard and barely flinches.
    Tank,
    /// Keeps its distance like an archer and casts rings of fireballs.
    Mage,
    /// Keeps further back and calls fire down from the sky in several places.
    Shaman,
    /// The Bone Colossus: a giant tank.
    Boss,
}

impl Kind {
    fn hp(self) -> i32 {
        match self {
            Kind::Melee | Kind::Archer => 3,
            Kind::Tank => 9,
            Kind::Mage => 4,
            // Frail: shamans hit harder as the waves go on, rather than getting sturdier.
            Kind::Shaman => 3,
            Kind::Boss => BOSS_HP,
        }
    }

    /// How big it's drawn and how far it reaches, relative to a plain skeleton.
    fn scale(self) -> f32 {
        if self == Kind::Boss { BOSS_SCALE } else { 1. }
    }

    fn speed(self) -> f32 {
        match self {
            Kind::Tank => SPEED * 0.7,
            Kind::Boss => SPEED * 0.6,
            Kind::Mage => SPEED * 0.9,
            Kind::Shaman => SPEED * 0.85,
            _ => SPEED,
        }
    }

    fn damage(self) -> i32 {
        match self {
            Kind::Tank => 2,
            Kind::Boss => 3,
            _ => 1,
        }
    }

    /// How far a hit throws it back.
    fn knockback(self) -> f32 {
        match self {
            Kind::Tank => 40.,
            Kind::Boss => 8.,
            _ => 140.,
        }
    }

    /// Shooting range and the distance it backs off to, for ranged kinds.
    fn ranged(self) -> Option<(f32, f32)> {
        match self {
            Kind::Archer => Some((ARCHER_RANGE, ARCHER_KEEP_AWAY)),
            Kind::Mage => Some((MAGE_RANGE, MAGE_KEEP_AWAY)),
            Kind::Shaman => Some((SHAMAN_RANGE, SHAMAN_KEEP_AWAY)),
            _ => None,
        }
    }

    /// They all share the skeleton sprite (tanks with a helmet, mages with a book,
    /// shamans with a hood), tinted rust red, violet and ember.
    fn tint(self) -> Color {
        match self {
            Kind::Tank => Color::new(0.92, 0.66, 0.58, 1.),
            Kind::Boss => Color::new(0.78, 0.72, 0.68, 1.),
            Kind::Mage => Color::new(0.82, 0.7, 1., 1.),
            Kind::Shaman => Color::new(1., 0.86, 0.74, 1.),
            _ => WHITE,
        }
    }
}

/// Who rises in wave `n`, before shuffling.
fn roster(n: u32) -> Vec<Kind> {
    let (melee, archers, tanks, mages) = match n {
        1 => (6, 0, 0, 0),
        2 => (8, 2, 0, 0),
        3 => (10, 4, 0, 0),
        4 => (13, 6, 0, 0),
        // From wave 5 tanks and mages join; every wave brings more of everyone.
        _ => (16 + 2 * (n - 5), 8 + (n - 5), 3 + (n - 5), 2 + (n - 5)),
    };
    // Shamans from wave 7, one more every other wave.
    let shamans = if n >= 7 { 1 + (n - 7) / 2 } else { 0 };
    let mut kinds = Vec::new();
    let groups = [(Kind::Melee, melee), (Kind::Archer, archers), (Kind::Tank, tanks), (Kind::Mage, mages), (Kind::Shaman, shamans)];
    for (kind, count) in groups {
        kinds.extend(std::iter::repeat_n(kind, count as usize));
    }
    crate::shuffle(&mut kinds);
    // The boss rises first (the queue is taken from the end).
    if boss_wave(n) {
        kinds.push(Kind::Boss);
    }
    kinds
}

/// A spot a shaman set on fire: a warning mark on the ground, then flames.
struct Flame {
    pos: Vec2,
    age: f32,
    damage: i32,
    blue: bool,
}

struct Arrow {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    /// A mage's fireball rather than an arrow.
    fire: bool,
    damage: i32,
    /// A marksman's heavy golden arrow.
    heavy: bool,
    /// For an orbiting fireball: the mage it will circle, and its angle around it once there.
    caster: Option<u32>,
    orbit: Option<f32>,
}

struct Skeleton {
    id: u32,
    kind: Kind,
    pos: Vec2,
    moving: bool,
    knockback: Vec2,
    speed: f32,
    facing: f32,
    hp: i32,
    max_hp: i32,
    flash: f32,
    last_swing: u32,
    age: f32,
    anim_time: f32,
    dead_for: Option<f32>,
    attack: Option<f32>,
    struck: bool,
    cooldown: f32,
    /// Variants: archers that loose volleys and/or heavy arrows, shamans with blue fire,
    /// tanks that charge.
    volley: bool,
    heavy: bool,
    blue: bool,
    charger: bool,
    charge: Option<Charge>,
    charge_cooldown: f32,
    /// Reeling from a stopped charge: can't act.
    stagger: f32,
}

impl Skeleton {
    /// Its kind's tint, shifted for the stronger variants: gold for marksmen, cold blue
    /// for blue-fire shamans, darker red for chargers.
    fn tint(&self) -> Color {
        match self.kind {
            Kind::Archer if self.heavy => Color::new(1., 0.9, 0.6, 1.),
            Kind::Shaman if self.blue => Color::new(0.72, 0.85, 1., 1.),
            Kind::Tank if self.charger => Color::new(0.85, 0.5, 0.45, 1.),
            kind => kind.tint(),
        }
    }

    fn body(&self) -> Rect {
        let k = self.kind.scale();
        Rect::new(self.pos.x - 6. * k, self.pos.y - 18. * k, 12. * k, 18. * k)
    }

    fn feet_box(pos: Vec2) -> Rect {
        Rect::new(pos.x - FEET.x / 2., pos.y - FEET.y, FEET.x, FEET.y)
    }

    fn take_hit(&mut self, damage: i32, push: Vec2) -> bool {
        self.hp -= damage;
        self.flash = 0.12;
        self.knockback = push * self.kind.knockback();
        // The boss shrugs blows off mid-swing; anyone else loses the attack.
        if self.kind != Kind::Boss {
            self.attack = None;
            self.cooldown = self.cooldown.max(0.5);
        }
        // A blow stops a charge dead and sends the tank reeling.
        if self.charge.take().is_some() {
            self.stagger = STAGGER;
            self.charge_cooldown = CHARGE_COOLDOWN;
            self.knockback = push * Kind::Melee.knockback();
        }
        if self.hp <= 0 {
            self.dead_for = Some(0.);
            self.anim_time = 0.;
            return true;
        }
        false
    }

    fn walk(&mut self, step: Vec2, level: &Level) {
        for axis in [vec2(step.x, 0.), vec2(0., step.y)] {
            if !level.blocked(Self::feet_box(self.pos + axis)) {
                self.pos += axis;
            }
        }
    }
}

pub struct Horde {
    skeletons: Vec<Skeleton>,
    arrows: Vec<Arrow>,
    flames: Vec<Flame>,
    hearts: Vec<Heart>,
    waves: Vec<SlashWave>,
    next_id: u32,
    spawn_timer: f32,
    /// Skeletons of the current wave still to rise.
    queue: Vec<Kind>,
    /// The current wave, from 1.
    pub wave: u32,
    pub defeated: u32,
    /// Set when the boss falls, until `take_boss_slain` reads it.
    boss_slain: bool,
    /// For testing (`--boss-only`): boss waves bring the boss alone, with 1 HP.
    boss_only: bool,
}

impl Horde {
    /// A fresh horde, starting at wave `first`.
    pub fn new(first: u32) -> Self {
        let mut horde = Horde {
            skeletons: Vec::new(),
            arrows: Vec::new(),
            flames: Vec::new(),
            hearts: Vec::new(),
            waves: Vec::new(),
            next_id: 0,
            spawn_timer: 0.,
            queue: Vec::new(),
            wave: 0,
            defeated: 0,
            boss_slain: false,
            boss_only: false,
        };
        horde.start_wave(first);
        horde
    }

    pub fn start_wave(&mut self, n: u32) {
        self.wave = n;
        self.queue = if self.boss_only && boss_wave(n) { vec![Kind::Boss] } else { roster(n) };
        self.spawn_timer = 1.;
    }

    /// Boss waves bring the boss alone (for testing); applies to the current wave too,
    /// if nothing has risen yet.
    pub fn set_boss_only(&mut self, on: bool) {
        self.boss_only = on;
        if self.skeletons.is_empty() {
            self.start_wave(self.wave);
        }
    }

    /// The whole wave has risen and fallen.
    pub fn wave_cleared(&self) -> bool {
        self.queue.is_empty() && self.alive() == 0
    }

    /// Skeletons of this wave still standing or yet to rise.
    pub fn remaining(&self) -> usize {
        self.queue.len() + self.alive()
    }

    pub fn launch_wave(&mut self, from: Vec2, dir: Vec2, damage: i32) {
        self.waves.push(SlashWave { pos: from + dir * 8., dir, traveled: 0., hit: Vec::new(), damage });
    }

    fn defeat(&mut self, at: Vec2, kind: Kind) {
        self.defeated += 1;
        if kind == Kind::Boss {
            self.boss_slain = true;
            for i in 0..BOSS_HEARTS {
                let spread = Vec2::from_angle(i as f32 * std::f32::consts::TAU / BOSS_HEARTS as f32) * 14.;
                self.hearts.push(Heart { pos: at + spread, age: 0. });
            }
        } else if gen_range(0., 1.) < HEART_CHANCE {
            self.hearts.push(Heart { pos: at, age: 0. });
        }
    }

    /// True once after the boss falls.
    pub fn take_boss_slain(&mut self) -> bool {
        std::mem::take(&mut self.boss_slain)
    }

    /// The boss's health, while it stands: (hp, max).
    pub fn boss(&self) -> Option<(i32, i32)> {
        self.skeletons.iter().find(|s| s.kind == Kind::Boss && s.dead_for.is_none()).map(|s| (s.hp, s.max_hp))
    }

    /// The nearest risen skeleton within `range` of `near`, for a companion to go after:
    /// its id and position. With `ranged_first`, archers, mages and shamans come first.
    pub fn target(&self, near: Vec2, range: f32, ranged_first: bool) -> Option<(u32, Vec2)> {
        let candidates = || self.skeletons.iter().filter(|s| s.dead_for.is_none() && s.age >= RISE_TIME && s.pos.distance(near) <= range);
        let closest = |s: &&Skeleton| s.pos.distance_squared(near) as i64;
        let ranged = candidates().filter(|s| s.kind.ranged().is_some()).min_by_key(closest);
        let pick = if ranged_first { ranged.or_else(|| candidates().min_by_key(closest)) } else { candidates().min_by_key(closest) };
        pick.map(|s| (s.id, s.pos))
    }

    /// Where a skeleton stands, while it's still standing.
    pub fn position_of(&self, id: u32) -> Option<Vec2> {
        self.skeletons.iter().find(|s| s.id == id && s.dead_for.is_none()).map(|s| s.pos)
    }

    /// A companion's blow on one skeleton. Where it landed, if the skeleton still stood.
    pub fn strike(&mut self, id: u32, damage: i32, push: Vec2) -> Option<Vec2> {
        let s = self.skeletons.iter_mut().find(|s| s.id == id && s.dead_for.is_none())?;
        let at = s.body().center();
        if s.take_hit(damage, push * 0.4) {
            let (pos, kind) = (s.pos, s.kind);
            self.defeat(pos, kind);
        }
        Some(at)
    }

    /// A wisp bursting at `center`: every risen skeleton within `radius` takes `damage`,
    /// thrown outwards. Where it struck.
    pub fn blast(&mut self, center: Vec2, radius: f32, damage: i32) -> Vec<Vec2> {
        let mut hits = Vec::new();
        let mut kills = Vec::new();
        for s in self.skeletons.iter_mut().filter(|s| s.dead_for.is_none() && s.age >= RISE_TIME) {
            let at = s.body().center();
            if at.distance(center) <= radius + 6. * s.kind.scale() {
                hits.push(at);
                if s.take_hit(damage, (s.pos - center).normalize_or_zero() * 0.4) {
                    kills.push((s.pos, s.kind));
                }
            }
        }
        for (pos, kind) in kills {
            self.defeat(pos, kind);
        }
        hits
    }

    /// Snuffs out the arrows and fireballs within `radius` of `center`. Where.
    pub fn snuff(&mut self, center: Vec2, radius: f32) -> Vec<Vec2> {
        let mut hits = Vec::new();
        for a in &mut self.arrows {
            if (a.pos - vec2(0., ARROW_HEIGHT)).distance(center) < radius {
                a.life = 0.;
                hits.push(center);
            }
        }
        hits
    }

    /// How much stronger this wave is than the first: 0 in wave 1.
    fn later(&self) -> f32 {
        self.wave.saturating_sub(1) as f32
    }

    pub fn alive(&self) -> usize {
        self.skeletons.iter().filter(|s| s.dead_for.is_none()).count()
    }

    pub fn update(
        &mut self,
        dt: f32,
        level: &Level,
        player: &mut Player,
        swing: Option<Swing>,
        assets: &Assets,
    ) -> Events {
        let mut player_hit = false;
        let mut landed = 0;
        let mut kills = Vec::new();
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0. && !self.queue.is_empty() {
            self.spawn_timer = (SPAWN_EVERY - self.wave as f32 * SPAWN_SPEEDUP).max(SPAWN_EVERY_MIN);
            if self.alive() < MAX_ALIVE {
                self.spawn(level, player.pos);
            }
        }

        let die_time = assets.skeleton.anim("die").duration();
        let fire_damage = 1 + (self.wave.saturating_sub(SHAMAN_FROM_WAVE) / SHAMAN_DAMAGE_EVERY) as i32;
        let haste = (1. - HASTE_PER_WAVE * self.later()).max(MIN_COOLDOWN);
        let orbiting = self.wave >= ORBIT_FROM_WAVE;
        let mut hits = Vec::new();
        for s in &mut self.skeletons {
            s.age += dt;
            s.anim_time += dt;
            s.flash = (s.flash - dt).max(0.);
            s.cooldown -= dt;
            s.charge_cooldown -= dt;
            if let Some(t) = &mut s.dead_for {
                *t += dt;
                continue;
            }

            if let Some(sw) = &swing {
                if s.last_swing != sw.id && sw.hitbox.overlaps(&s.body()) {
                    s.last_swing = sw.id;
                    hits.push(s.body().center());
                    landed += 1;
                    let push = if sw.radial { (s.pos - sw.push).normalize_or(vec2(s.facing, 0.)) } else { sw.push };
                    if s.take_hit(sw.damage, push) {
                        kills.push((s.pos, s.kind));
                        continue;
                    }
                }
            }

            if s.knockback.length() > 1. {
                let k = s.knockback * dt;
                s.walk(k, level);
                s.knockback *= (1. - 10. * dt).max(0.);
                continue;
            }
            if s.stagger > 0. {
                s.stagger -= dt;
                continue;
            }
            if s.age < RISE_TIME {
                continue;
            }

            let to_player = player.pos - s.pos;
            let dist = to_player.length();
            let face_player = |s: &mut Skeleton| {
                if to_player.x.abs() > 0.5 {
                    s.facing = to_player.x.signum();
                }
            };
            let toward = if dist > 0.1 { to_player / dist } else { vec2(s.facing, 0.) };
            s.moving = false;
            if let Some(mut c) = s.charge {
                c.t += dt;
                s.charge = Some(c);
                if c.t < CHARGE_WINDUP {
                    c.dir = toward;
                    s.charge = Some(c);
                    face_player(s);
                } else if c.t < CHARGE_WINDUP + CHARGE_TIME {
                    let before = s.pos;
                    s.walk(c.dir * CHARGE_SPEED * dt, level);
                    s.moving = true;
                    if !c.hit && s.pos.distance(player.pos) < 12. * s.kind.scale() {
                        c.hit = true;
                        s.charge = Some(c);
                        let damage = if s.kind == Kind::Boss { CHARGE_DAMAGE + 1 } else { CHARGE_DAMAGE };
                        if player.hurt(s.pos, damage) {
                            player_hit = true;
                        }
                    }
                    // Ran into a wall: stunned.
                    if s.pos.distance(before) < CHARGE_SPEED * dt * 0.3 {
                        s.charge = None;
                        s.stagger = BONK;
                        s.charge_cooldown = CHARGE_COOLDOWN;
                    }
                } else {
                    s.charge = None;
                    s.charge_cooldown = CHARGE_COOLDOWN;
                }
                continue;
            }
            let in_charge_range = (CHARGE_MIN..=CHARGE_MAX).contains(&dist);
            if s.charger && s.attack.is_none() && s.charge_cooldown <= 0. && in_charge_range && player.alive()
                && level.line_clear(s.pos - vec2(0., 2.), player.pos - vec2(0., 2.))
            {
                s.charge = Some(Charge { t: 0., dir: toward, hit: false });
                face_player(s);
                continue;
            }
            if let Some(t) = &mut s.attack {
                *t += dt;
                let t = *t;
                match s.kind {
                    Kind::Melee | Kind::Tank | Kind::Boss => {
                        if t >= WINDUP && !s.struck {
                            s.struck = true;
                            if dist <= STRIKE_RANGE * s.kind.scale() && player.hurt(s.pos, s.kind.damage()) {
                                player_hit = true;
                            }
                        }
                        if t >= WINDUP + STRIKE {
                            s.attack = None;
                            s.cooldown = ATTACK_COOLDOWN * haste;
                        }
                    }
                    Kind::Archer => {
                        if t >= AIM && !s.struck {
                            s.struck = true;
                            let volley = if s.volley { VOLLEY } else { 1 };
                            let damage = if s.heavy { HEAVY_ARROW_DAMAGE } else { 1 };
                            for i in 0..volley {
                                let turn = (i as f32 - (volley - 1) as f32 / 2.) * VOLLEY_SPREAD;
                                let dir = Vec2::from_angle(turn).rotate(toward);
                                self.arrows.push(Arrow {
                                    pos: s.pos + dir * 6.,
                                    vel: dir * ARROW_SPEED,
                                    life: ARROW_LIFE,
                                    fire: false,
                                    damage,
                                    heavy: s.heavy,
                                    caster: None,
                                    orbit: None,
                                });
                            }
                        }
                        if t >= AIM + LOOSE {
                            s.attack = None;
                            s.cooldown = SHOOT_COOLDOWN * haste * gen_range(0.8, 1.2);
                        }
                    }
                    Kind::Mage => {
                        if t >= CAST && !s.struck {
                            s.struck = true;
                            // The ring starts aimed at her, so one fireball always comes straight on.
                            let (count, caster) = if orbiting { (ORBIT_FIREBALLS, Some(s.id)) } else { (FIREBALLS, None) };
                            for i in 0..count {
                                let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / count as f32).rotate(toward);
                                self.arrows.push(Arrow {
                                    pos: s.pos + dir * 6.,
                                    vel: dir * FIREBALL_SPEED,
                                    life: FIREBALL_LIFE,
                                    fire: true,
                                    damage: 1,
                                    heavy: false,
                                    caster,
                                    orbit: None,
                                });
                            }
                        }
                        if t >= CAST + CAST_RECOVER {
                            s.attack = None;
                            s.cooldown = CAST_COOLDOWN * haste * gen_range(0.8, 1.2);
                        }
                    }
                    Kind::Shaman => {
                        if t >= CALL && !s.struck {
                            s.struck = true;
                            let (damage, blue) = (fire_damage + s.blue as i32, s.blue);
                            self.flames.push(Flame { pos: player.pos + vec2(gen_range(-8., 8.), gen_range(-6., 6.)), age: 0., damage, blue });
                            // The others spread around the shaman, one per slice of the circle.
                            let others = FLAMES - 1;
                            for i in 0..others {
                                let angle = (i as f32 + gen_range(0.2, 0.8)) * std::f32::consts::TAU / others as f32;
                                let pos = s.pos + Vec2::from_angle(angle) * gen_range(50., FLAME_REACH);
                                self.flames.push(Flame { pos, age: 0., damage, blue });
                            }
                        }
                        if t >= CALL + CALL_RECOVER {
                            s.attack = None;
                            s.cooldown = CALL_COOLDOWN * haste * gen_range(0.8, 1.2);
                        }
                    }
                }
                continue;
            }

            match s.kind.ranged() {
                None => {
                    if dist <= ATTACK_RANGE * s.kind.scale() && s.cooldown <= 0. && player.alive() {
                        s.attack = Some(0.);
                        s.struck = false;
                        face_player(s);
                        continue;
                    }
                    if dist <= REACH * s.kind.scale() {
                        continue;
                    }
                }
                Some((range, keep_away)) => {
                    // Fireballs fly through walls, so mages don't need to see her.
                    let sees = matches!(s.kind, Kind::Mage | Kind::Shaman) || level.line_clear(s.pos - vec2(0., 2.), player.pos - vec2(0., 2.));
                    if sees && dist <= range {
                        face_player(s);
                        if s.cooldown <= 0. && player.alive() {
                            s.attack = Some(0.);
                            s.struck = false;
                        } else if dist < keep_away {
                            s.walk(-toward * s.speed * 0.8 * dt, level);
                            s.moving = true;
                        }
                        continue;
                    }
                }
            }
            let close = dist < 24. && level.line_clear(s.pos - vec2(0., 2.), player.pos - vec2(0., 2.));
            let target = if close { player.pos } else { level.next_step(s.pos).unwrap_or(player.pos) };
            let dir = (target - s.pos).normalize_or_zero();
            if dir.x.abs() > 0.1 {
                s.facing = dir.x.signum();
            }
            s.walk(dir * s.speed * dt, level);
            s.moving = true;
        }

        let standing: Vec<(u32, Vec2)> = self.skeletons.iter().filter(|s| s.dead_for.is_none()).map(|s| (s.id, s.pos)).collect();
        for a in &mut self.arrows {
            a.life -= dt;
            let center = a.caster.and_then(|id| standing.iter().find(|m| m.0 == id)).map(|m| m.1);
            match (center, a.orbit) {
                // Its mage fell: fly off along the circle's tangent.
                (None, _) => a.caster = None,
                (Some(c), None) if a.pos.distance(c) >= ORBIT_RADIUS => {
                    a.orbit = Some((a.pos - c).to_angle());
                    a.life = ORBIT_TIME;
                }
                (Some(c), Some(angle)) if dt > 0. => {
                    let angle = angle + ORBIT_SPIN * dt;
                    a.orbit = Some(angle);
                    a.vel = (c + Vec2::from_angle(angle) * ORBIT_RADIUS - a.pos) / dt;
                }
                _ => {}
            }
            a.pos += a.vel * dt;
            let flying = a.pos - vec2(0., ARROW_HEIGHT);
            let parried = swing.as_ref().is_some_and(|sw| sw.hitbox.overlaps(&Rect::new(flying.x - 3., flying.y - 3., 6., 6.)));
            if !a.fire && level.blocked(Rect::new(a.pos.x - 1., a.pos.y - 1., 2., 2.)) {
                a.life = 0.;
            } else if parried {
                a.life = 0.;
                hits.push(flying);
            } else if a.pos.distance(player.pos) < 7. && player.hurt(a.pos - a.vel, a.damage) {
                a.life = 0.;
                player_hit = true;
            }
        }
        self.arrows.retain(|a| a.life > 0.);

        for w in &mut self.waves {
            let step = WAVE_SPEED * dt;
            w.pos += w.dir * step;
            w.traveled += step;
            let cut = Rect::new(w.pos.x - 10., w.pos.y - 22., 20., 24.);
            if level.blocked(Rect::new(w.pos.x - 1., w.pos.y - 2., 2., 2.)) {
                w.traveled = WAVE_RANGE;
            }
            for s in self.skeletons.iter_mut().filter(|s| s.dead_for.is_none() && s.age >= RISE_TIME) {
                if !w.hit.contains(&s.id) && cut.overlaps(&s.body()) {
                    w.hit.push(s.id);
                    hits.push(s.body().center());
                    landed += 1;
                    if s.take_hit(w.damage, w.dir) {
                        kills.push((s.pos, s.kind));
                    }
                }
            }
            for a in &mut self.arrows {
                if cut.contains(a.pos - vec2(0., ARROW_HEIGHT)) {
                    a.life = 0.;
                    hits.push(a.pos - vec2(0., ARROW_HEIGHT));
                }
            }
        }
        self.waves.retain(|w| w.traveled < WAVE_RANGE);
        self.arrows.retain(|a| a.life > 0.);

        for f in &mut self.flames {
            f.age += dt;
            let burning = f.age >= FLAME_WARN;
            if burning && f.pos.distance(player.pos) < FLAME_RADIUS && player.hurt(f.pos, f.damage) {
                player_hit = true;
            }
        }
        self.flames.retain(|f| f.age < FLAME_WARN + FLAME_BURN);

        for (at, kind) in kills {
            self.defeat(at, kind);
        }
        let mut healed = None;
        for h in &mut self.hearts {
            h.age += dt;
            if h.pos.distance(player.pos) < 12. && player.heal(HEART_HEAL) {
                healed = Some(h.pos);
                h.age = HEART_LIFE;
            }
        }
        self.hearts.retain(|h| h.age < HEART_LIFE);

        self.separate(level);
        self.skeletons.retain(|s| s.dead_for.map_or(true, |t| t < die_time + CORPSE_TIME));
        Events { hits, player_hit, healed, landed }
    }

    /// Raises the next skeleton of the wave somewhere out of sight (or retries next time).
    fn spawn(&mut self, level: &Level, player: Vec2) {
        let size = level.size();
        for _ in 0..40 {
            let p = vec2(gen_range(0., size.x), gen_range(0., size.y));
            if p.distance(player) > SPAWN_DISTANCE && level.can_spawn_at(p) {
                let Some(kind) = self.queue.pop() else { return };
                let frailty = (EARLY_FRAILTY - self.later() as i32).max(0);
                let growth = if kind == Kind::Shaman { 0. } else { HP_PER_WAVE * self.later() };
                let hp = match kind {
                    // Testing with `--boss-only`: one blow fells it.
                    Kind::Boss if self.boss_only => 1,
                    Kind::Boss => BOSS_HP * (self.wave / BOSS_EVERY).max(1) as i32,
                    _ => ((kind.hp() as f32 * (1. + growth)).round() as i32 - frailty).max(1),
                };
                let roll = |odds| gen_range(0., 1.) < chance(odds, self.wave);
                let speedup = (1. + SPEED_PER_WAVE * self.later()).min(MAX_SPEEDUP);
                self.next_id += 1;
                self.skeletons.push(Skeleton {
                    id: self.next_id,
                    kind,
                    pos: p,
                    moving: false,
                    knockback: Vec2::ZERO,
                    speed: kind.speed() * speedup * gen_range(0.85, 1.15),
                    facing: if player.x < p.x { -1. } else { 1. },
                    hp,
                    max_hp: hp,
                    flash: 0.,
                    last_swing: 0,
                    age: 0.,
                    anim_time: gen_range(0., 1.),
                    dead_for: None,
                    attack: None,
                    struck: false,
                    cooldown: 0.,
                    volley: kind == Kind::Archer && roll(VOLLEY_CHANCE),
                    heavy: kind == Kind::Archer && roll(HEAVY_CHANCE),
                    blue: kind == Kind::Shaman && roll(BLUE_FIRE_CHANCE),
                    charger: kind == Kind::Boss || (kind == Kind::Tank && roll(CHARGER_CHANCE)),
                    charge: None,
                    charge_cooldown: gen_range(1., 3.),
                    stagger: 0.,
                });
                return;
            }
        }
    }

    fn separate(&mut self, level: &Level) {
        const MIN_GAP: f32 = 10.;
        for i in 0..self.skeletons.len() {
            for j in i + 1..self.skeletons.len() {
                if self.skeletons[i].dead_for.is_some() || self.skeletons[j].dead_for.is_some() {
                    continue;
                }
                let delta = self.skeletons[j].pos - self.skeletons[i].pos;
                let d = delta.length();
                if d < MIN_GAP {
                    let push = if d > 0.01 { delta / d } else { vec2(1., 0.) } * (MIN_GAP - d) * 0.5;
                    self.skeletons[i].walk(-push, level);
                    self.skeletons[j].walk(push, level);
                }
            }
        }
    }

    pub fn positions(&self) -> impl Iterator<Item = (Vec2, usize)> + '_ {
        self.skeletons.iter().enumerate().map(|(i, s)| (s.pos, i))
    }

    pub fn draw_one(&self, i: usize, assets: &Assets) {
        let s = &self.skeletons[i];
        let sheet = &assets.skeleton;
        let (anim, alpha) = match s.dead_for {
            Some(t) => {
                let anim = sheet.anim("die");
                (anim, 1. - ((t - anim.duration()) / CORPSE_TIME).clamp(0., 1.))
            }
            None => {
                let name = match (s.kind, s.attack) {
                    (Kind::Archer, None) => "archer_walk",
                    (Kind::Archer, Some(t)) if t < AIM => "archer_aim",
                    (Kind::Archer, Some(_)) => "archer_shoot",
                    (Kind::Tank | Kind::Boss, _) => "tank_walk",
                    (Kind::Mage, None) => "mage_walk",
                    (Kind::Mage, Some(_)) => "mage_cast",
                    (Kind::Shaman, None) => "shaman_walk",
                    (Kind::Shaman, Some(_)) => "shaman_call",
                    (Kind::Melee, _) => "walk",
                };
                (sheet.anim(name), (s.age / RISE_TIME).min(1.))
            }
        };
        let k = s.kind.scale();
        if s.dead_for.is_none() {
            draw_texture_ex(
                &assets.shadow,
                (s.pos.x - 5. * k).round(),
                (s.pos.y - 2. * k).round(),
                Color::new(1., 1., 1., 0.3 * alpha),
                DrawTextureParams { dest_size: Some(vec2(10., 3.) * k), ..Default::default() },
            );
        }
        let standing = s.dead_for.is_none() && (s.age < RISE_TIME || !s.moving);
        let frame = if standing && s.attack.is_none() { 1.min(anim.frames - 1) } else { anim.frame_at(s.anim_time) };
        let (lean, mut tint) = match (s.kind, s.attack) {
            // A charger paws the ground (flashing), then leans into the rush.
            (Kind::Tank | Kind::Boss, _) if s.charge.is_some_and(|c| c.t < CHARGE_WINDUP) => {
                let t = s.charge.map_or(0., |c| c.t);
                let flash = if (t * 12.) as i32 % 2 == 0 { Color::new(1., 0.45, 0.35, 1.) } else { s.tint() };
                (-2., flash)
            }
            (Kind::Tank | Kind::Boss, _) if s.charge.is_some() => (5., Color::new(1., 0.55, 0.4, 1.)),
            (Kind::Tank | Kind::Boss, _) if s.stagger > 0. => (((s.stagger * 30.).sin() * 1.5).round(), Color::new(0.75, 0.75, 0.8, 1.)),
            (Kind::Melee | Kind::Tank | Kind::Boss, Some(t)) if t < WINDUP => (-2. * t / WINDUP, Color::new(1., 0.85, 0.55, 1.)),
            (Kind::Melee | Kind::Tank | Kind::Boss, Some(_)) => (4., s.tint()),
            // A mage glows brighter as the spell gathers.
            (Kind::Mage, Some(t)) if t < CAST => (0., Color::new(1., 0.55 + 0.4 * t / CAST, 0.3, 1.)),
            // A shaman flickers like embers while calling.
            (Kind::Shaman, Some(t)) if t < CALL => (0., Color::new(1., 0.65 + 0.2 * (t * 18.).sin(), 0.4, 1.)),
            _ => (0., s.tint()),
        };
        if s.flash > 0. {
            tint = Color::new(1., 0.4, 0.4, 1.);
        }
        tint.a = alpha;
        let sink = if s.dead_for.is_none() { (1. - s.age / RISE_TIME).max(0.) * 8. } else { 0. };
        let feet = s.pos + vec2(lean * k * s.facing, sink * k);
        sheet.draw_scaled(anim, frame, feet, s.facing, tint, k);

        // The boss's health is on a big bar on screen instead.
        if s.dead_for.is_none() && s.age >= RISE_TIME && s.kind != Kind::Boss {
            let top = (s.pos.y - sheet.frame.y - 3.).round();
            let left = (s.pos.x - 6.).round();
            draw_rectangle(left - 1., top - 1., 14., 4., Color::from_rgba(30, 20, 26, 220));
            draw_rectangle(left, top, 12. * s.hp as f32 / s.max_hp as f32, 2., Color::from_rgba(214, 64, 58, 255));
        }
    }

    /// Warning marks where fire is about to fall, under everyone.
    pub fn draw_flame_marks(&self) {
        for f in self.flames.iter().filter(|f| f.age < FLAME_WARN) {
            let t = f.age / FLAME_WARN;
            let blink = if (f.age * 10.) as i32 % 2 == 0 { 1. } else { 0.7 };
            let (fill, ring) = if f.blue {
                (Color::new(0.15, 0.4, 0.95, 0.35 * blink), Color::new(0.4, 0.7, 1., 0.8 * blink))
            } else {
                (Color::new(0.9, 0.3, 0.1, 0.35 * blink), Color::new(1., 0.45, 0.15, 0.8 * blink))
            };
            draw_ellipse(f.pos.x, f.pos.y, FLAME_RADIUS * t, FLAME_RADIUS * t * 0.5, 0., fill);
            draw_ellipse_lines(f.pos.x, f.pos.y, FLAME_RADIUS, FLAME_RADIUS * 0.5, 0., 1., ring);
        }
    }

    /// Fireballs and burning spots light up the dark: (position, radius).
    pub fn glows(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        let fireballs = self.arrows.iter().filter(|a| a.fire).map(|a| (a.pos - vec2(0., ARROW_HEIGHT), 34.));
        let flames = self.flames.iter().filter(|f| f.age >= FLAME_WARN).map(|f| (f.pos - vec2(0., 8.), 52.));
        fireballs.chain(flames)
    }

    pub fn draw_hearts(&self, assets: &Assets) {
        let sheet = &assets.skeleton;
        let anim = sheet.anim("heart");
        for h in &self.hearts {
            if h.age > HEART_LIFE - 3. && (h.age * 8.) as i32 % 2 == 0 {
                continue;
            }
            draw_texture_ex(
                &assets.shadow,
                (h.pos.x - 4.).round(),
                (h.pos.y - 2.).round(),
                Color::new(1., 1., 1., 0.3),
                DrawTextureParams { dest_size: Some(vec2(8., 3.)), ..Default::default() },
            );
            let bob = ((h.age * 4.).sin() * 1.5).round();
            sheet.draw(anim, 0, h.pos - vec2(0., 2. + bob), 1., WHITE);
        }
    }

    pub fn draw_arrows(&self, assets: &Assets) {
        let sheet = &assets.skeleton;
        let anim = sheet.anim("arrow");
        for a in &self.arrows {
            let alpha = (a.life / 0.2).min(1.);
            draw_texture_ex(
                &assets.shadow,
                (a.pos.x - 3.).round(),
                (a.pos.y - 1.).round(),
                Color::new(1., 1., 1., 0.2 * alpha),
                DrawTextureParams { dest_size: Some(vec2(6., 2.)), ..Default::default() },
            );
            let flying = a.pos - vec2(0., ARROW_HEIGHT);
            if a.fire {
                let flicker = 0.5 + 0.5 * (a.life * 30.).sin();
                draw_circle(flying.x.round(), flying.y.round(), 3.5 + flicker * 0.5, Color::new(0.95, 0.35, 0.1, 0.85 * alpha));
                draw_circle(flying.x.round(), flying.y.round(), 1.8, Color::new(1., 0.9, 0.5, alpha));
                continue;
            }
            let angle = a.vel.y.atan2(a.vel.x);
            if a.heavy {
                // A golden glint trailing behind the heavy arrows.
                let back = a.vel.normalize_or_zero() * 5.;
                draw_circle((flying.x - back.x).round(), (flying.y - back.y).round(), 2., Color::new(1., 0.8, 0.25, 0.45 * alpha));
                sheet.draw_rotated(anim, 0, flying, angle, Color::new(1., 0.78, 0.25, alpha));
            } else {
                sheet.draw_rotated(anim, 0, flying, angle, Color::new(1., 1., 1., alpha));
            }
        }
        // Burning spots: a scorched patch and a flickering column of fire.
        for f in self.flames.iter().filter(|f| f.age >= FLAME_WARN) {
            let t = (f.age - FLAME_WARN) / FLAME_BURN;
            let fade = 1. - t * t;
            let scorch = if f.blue { Color::new(0.05, 0.1, 0.3, 0.5 * fade) } else { Color::new(0.35, 0.08, 0.04, 0.5 * fade) };
            draw_ellipse(f.pos.x, f.pos.y, FLAME_RADIUS, FLAME_RADIUS * 0.5, 0., scorch);
            let height = 26. * (t * 6.).min(1.);
            for k in 0..6 {
                let up = k as f32 / 5.;
                let sway = ((f.age * 25. + k as f32 * 1.7).sin() * 2.).round();
                let r = (FLAME_RADIUS * 0.8 * (1. - up * 0.75)).max(1.5);
                let color = if f.blue {
                    Color::new(0.2 + 0.6 * up, 0.45 + 0.45 * up, 1., 0.85 * fade)
                } else {
                    Color::new(1., 0.25 + 0.65 * up, 0.08 + 0.3 * up, 0.85 * fade)
                };
                draw_circle((f.pos.x + sway).round(), (f.pos.y - height * up).round(), r, color);
            }
        }
        for w in &self.waves {
            let alpha = 0.8 * (1. - w.traveled / WAVE_RANGE);
            let start = w.dir.y.atan2(w.dir.x).to_degrees() - 70.;
            let center = w.pos - w.dir * 6. - vec2(0., 10.);
            draw_arc(center.x, center.y, 12, 11., start, 3., 140., Color::new(1., 0.9, 0.55, alpha));
            let inner = center - w.dir * 3.;
            draw_arc(inner.x, inner.y, 12, 9., start, 2., 140., Color::new(1., 1., 1., alpha * 0.6));
        }
    }
}
