//! On-screen touch controls, for phones (e.g. a flip phone's cover screen).
//!
//! Left half of the screen: a floating, analog joystick that appears where the thumb
//! lands and follows it past the rim.
//! Pushing it near the rim sprints (with hysteresis). Right half: tap to attack, or
//! tap the DASH / VORTEX buttons once those power-ups are unlocked.
//! Android's back gesture (handled in main.rs) goes back to the menu.

use macroquad::prelude::*;
use std::sync::Mutex;

/// Joystick radius as a fraction of the shorter screen side.
const STICK_RADIUS: f32 = 0.13;
/// Below this fraction of the radius the stick is ignored.
const DEAD_ZONE: f32 = 0.18;
/// Past this fraction of the radius the player starts sprinting...
const SPRINT_AT: f32 = 0.85;
/// ...and keeps sprinting until the thumb comes back under this one (hysteresis,
/// so a thumb resting near the threshold doesn't flicker between walk and sprint).
const SPRINT_UNTIL: f32 = 0.7;

#[derive(Clone, Copy, Default)]
pub struct TouchInput {
    /// Movement direction (analog, unit length), or zero inside the dead zone.
    pub dir: Vec2,
    pub sprint: bool,
    /// A new touch on the attack side this frame.
    pub attack: bool,
    /// A new touch on the dash button this frame.
    pub dash: bool,
    /// A new touch on the vortex button this frame.
    pub vortex: bool,
    /// Any new touch this frame, with its position.
    pub tap: Option<Vec2>,
}

struct Stick {
    id: u64,
    origin: Vec2,
    pos: Vec2,
    sprinting: bool,
}

#[derive(Default)]
struct State {
    stick: Option<Stick>,
    input: TouchInput,
    /// True once any touch was seen: show the on-screen controls from then on.
    used: bool,
    /// Unlocked abilities and their recharge (0 = ready, 1 = just used).
    dash: Option<f32>,
    vortex: Option<f32>,
    /// Fingers already seen. A quick tap can start and end within one slow frame,
    /// so it first shows up already Ended: that still counts as a tap.
    seen: Vec<u64>,
}

static STATE: Mutex<State> = Mutex::new(State { stick: None, input: TouchInput {
    dir: Vec2::ZERO,
    sprint: false,
    attack: false,
    dash: false,
    vortex: false,
    tap: None,
}, used: false, dash: None, vortex: None, seen: Vec::new() });

fn radius() -> f32 {
    screen_width().min(screen_height()) * STICK_RADIUS
}

/// Gap kept between the HUD and the screen edges on phones, so nothing lands under
/// rounded corners or camera cut-outs (the Flip7 cover screen has both). Zero on desktop.
pub fn safe_inset() -> f32 {
    if !in_use() {
        return 0.;
    }
    screen_width().min(screen_height()) * 0.05
}

/// Attack, dash and vortex buttons (screen coordinates): center and radius each.
fn buttons() -> [(Vec2, f32); 3] {
    let r = radius();
    let m = screen_width().min(screen_height()) * 0.06;
    let atk = vec2(screen_width() - m - r * 0.9, screen_height() - m - r * 0.9);
    [
        (atk, r * 0.8),
        (atk + vec2(-r * 1.6, r * 0.55), r * 0.46),
        (atk + vec2(-r * 1.6, -r * 0.55), r * 0.46),
    ]
}

/// Which abilities have buttons, and how far along their recharge is
/// (`None` = not unlocked yet). Call once per frame.
pub fn set_abilities(dash: Option<f32>, vortex: Option<f32>) {
    let mut s = STATE.lock().unwrap();
    s.dash = dash;
    s.vortex = vortex;
}

/// Reads this frame's touches. Call once per frame, before `input()`.
pub fn update() {
    let mut s = STATE.lock().unwrap();
    let mut input = TouchInput::default();
    let all = touches();
    if !all.is_empty() {
        s.used = true;
    }
    let [_, (dash_at, dash_r), (vortex_at, vortex_r)] = buttons();
    for t in &all {
        let fresh = t.phase == TouchPhase::Started || (t.phase == TouchPhase::Ended && !s.seen.contains(&t.id));
        if !fresh {
            continue;
        }
        input.tap = Some(t.position);
        if t.position.x < screen_width() / 2. {
            // A tap that already ended can't steer the stick.
            if s.stick.is_none() && t.phase == TouchPhase::Started {
                s.stick = Some(Stick { id: t.id, origin: t.position, pos: t.position, sprinting: false });
            }
        } else if s.dash.is_some() && t.position.distance(dash_at) < dash_r * 1.25 {
            input.dash = true;
        } else if s.vortex.is_some() && t.position.distance(vortex_at) < vortex_r * 1.25 {
            input.vortex = true;
        } else {
            input.attack = true;
        }
    }
    s.seen = all
        .iter()
        .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
        .map(|t| t.id)
        .collect();
    // Follow the joystick finger; drop the stick when it lifts.
    if let Some(stick) = s.stick.as_mut() {
        match all.iter().find(|t| t.id == stick.id) {
            Some(t) if !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) => {
                stick.pos = t.position;
                let r = radius();
                let offset = stick.pos - stick.origin;
                let len = offset.length();
                // Drag the origin along when the thumb goes past the rim.
                if len > r {
                    stick.origin = stick.pos - offset / len * r;
                }
                let v = (stick.pos - stick.origin) / r;
                let len = v.length();
                if len > DEAD_ZONE {
                    input.dir = v / len;
                    stick.sprinting = if stick.sprinting { len >= SPRINT_UNTIL } else { len >= SPRINT_AT };
                    input.sprint = stick.sprinting;
                } else {
                    stick.sprinting = false;
                }
            }
            _ => s.stick = None,
        }
    }
    s.input = input;
}

/// This frame's touch input.
pub fn input() -> TouchInput {
    STATE.lock().unwrap().input
}

/// Draws the joystick and buttons (screen coordinates), once touch has been used.
pub fn draw() {
    if !in_use() {
        return;
    }
    let s = STATE.lock().unwrap();
    let r = radius();
    let faint = Color::new(1., 1., 1., 0.18);
    let solid = Color::new(1., 1., 1., 0.45);
    match &s.stick {
        Some(stick) => {
            draw_circle_lines(stick.origin.x, stick.origin.y, r, 3., solid);
            let knob = stick.origin + (stick.pos - stick.origin).clamp_length_max(r);
            draw_circle(knob.x, knob.y, r * 0.42, solid);
        }
        None => {
            let m = screen_width().min(screen_height()) * 0.06;
            let at = vec2(m + r * 1.1, screen_height() - m - r * 1.1);
            draw_circle_lines(at.x, at.y, r, 2., faint);
            draw_circle(at.x, at.y, r * 0.42, faint);
        }
    }
    // Attack on the right, with dash and vortex next to it once unlocked.
    let [(atk, atk_r), (dash_at, dash_r), (vortex_at, vortex_r)] = buttons();
    let label = |text: &str, at: Vec2, r: f32, color: Color| {
        let size = (r * 0.62) as u16;
        let w = measure_text(text, None, size, 1.).width;
        draw_text(text, at.x - w / 2., at.y + size as f32 * 0.3, size as f32, color);
    };
    draw_circle(atk.x, atk.y, atk_r, faint);
    draw_circle_lines(atk.x, atk.y, atk_r, 2., solid);
    label("ATK", atk, atk_r * 0.8, solid);
    for (cooldown, at, br, name) in [(s.dash, dash_at, dash_r, "DASH"), (s.vortex, vortex_at, vortex_r, "VORTEX")] {
        let Some(cooldown) = cooldown else { continue };
        let ready = cooldown <= 0.;
        draw_circle(at.x, at.y, br, if ready { Color::new(1., 0.84, 0.35, 0.22) } else { faint });
        if !ready {
            // Recharge sweeps round the rim.
            let sides = 32;
            let done = ((1. - cooldown.clamp(0., 1.)) * sides as f32) as i32;
            for i in 0..done {
                let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 / sides as f32 * std::f32::consts::TAU;
                let a1 = a0 + std::f32::consts::TAU / sides as f32;
                draw_line(at.x + a0.cos() * br, at.y + a0.sin() * br, at.x + a1.cos() * br, at.y + a1.sin() * br, 3., solid);
            }
        } else {
            draw_circle_lines(at.x, at.y, br, 2., Color::new(1., 0.84, 0.35, 0.7));
        }
        label(name, at, br * 0.62, if ready { Color::new(1., 0.9, 0.6, 0.85) } else { solid });
    }
}

/// True if touch controls have been used (to pick on-screen hints).
pub fn in_use() -> bool {
    // Phones have no keyboard: show touch controls and hints from the start.
    cfg!(target_os = "android") || STATE.lock().unwrap().used
}
