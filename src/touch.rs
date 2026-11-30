//! On-screen touch controls, for phones (e.g. a flip phone's cover screen).
//!
//! Left half of the screen: a floating joystick that appears where the thumb lands.
//! Pushing it all the way out sprints. Right half: tap to attack.
//! A small button in the top-right corner goes back to the menu.

use macroquad::prelude::*;
use std::sync::Mutex;

/// Joystick radius as a fraction of the shorter screen side.
const STICK_RADIUS: f32 = 0.13;
/// Below this fraction of the radius the stick is ignored.
const DEAD_ZONE: f32 = 0.18;
/// Past this fraction of the radius the player sprints.
const SPRINT_AT: f32 = 0.85;

#[derive(Clone, Copy, Default)]
pub struct TouchInput {
    /// Movement direction (one of 8, unit length), or zero.
    pub dir: Vec2,
    pub sprint: bool,
    /// A new touch on the attack side this frame.
    pub attack: bool,
    /// A new touch on the menu button this frame.
    pub menu: bool,
    /// Any new touch this frame, with its position.
    pub tap: Option<Vec2>,
}

struct Stick {
    id: u64,
    origin: Vec2,
    pos: Vec2,
}

#[derive(Default)]
struct State {
    stick: Option<Stick>,
    input: TouchInput,
    /// True once any touch was seen: show the on-screen controls from then on.
    used: bool,
}

static STATE: Mutex<State> = Mutex::new(State { stick: None, input: TouchInput {
    dir: Vec2::ZERO,
    sprint: false,
    attack: false,
    menu: false,
    tap: None,
}, used: false });

fn radius() -> f32 {
    screen_width().min(screen_height()) * STICK_RADIUS
}

/// Distance kept from the screen edges so nothing lands under rounded corners
/// or camera cut-outs (the Flip7 cover screen has both). Zero without touch.
pub fn safe_margin() -> f32 {
    if !in_use() {
        return 0.;
    }
    screen_width().min(screen_height()) * 0.06
}

/// Where the menu button sits (screen coordinates): center and radius.
pub fn menu_button() -> (Vec2, f32) {
    let r = radius() * 0.34;
    let m = screen_width().min(screen_height()) * 0.06;
    (vec2(screen_width() - m - r * 1.2, m + r * 1.2), r)
}

/// Reads this frame's touches. Call once per frame, before `input()`.
pub fn update() {
    let mut s = STATE.lock().unwrap();
    let mut input = TouchInput::default();
    let all = touches();
    if !all.is_empty() {
        s.used = true;
    }
    let (menu_at, menu_r) = menu_button();
    for t in &all {
        if t.phase != TouchPhase::Started {
            continue;
        }
        input.tap = Some(t.position);
        if t.position.distance(menu_at) < menu_r * 1.8 {
            input.menu = true;
        } else if t.position.x < screen_width() / 2. {
            if s.stick.is_none() {
                s.stick = Some(Stick { id: t.id, origin: t.position, pos: t.position });
            }
        } else {
            input.attack = true;
        }
    }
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
                if v.length() > DEAD_ZONE {
                    // Snap to 8 directions, like the keyboard, so swings aim cleanly.
                    let step = std::f32::consts::FRAC_PI_4;
                    let angle = (v.y.atan2(v.x) / step).round() * step;
                    input.dir = vec2(angle.cos(), angle.sin());
                    if input.dir.x.abs() < 1e-3 {
                        input.dir.x = 0.;
                    }
                    if input.dir.y.abs() < 1e-3 {
                        input.dir.y = 0.;
                    }
                    input.sprint = v.length() >= SPRINT_AT;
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
    let s = STATE.lock().unwrap();
    if !s.used {
        return;
    }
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
    // Attack hint on the right.
    let m = screen_width().min(screen_height()) * 0.06;
    let at = vec2(screen_width() - m - r * 0.9, screen_height() - m - r * 0.9);
    draw_circle(at.x, at.y, r * 0.8, faint);
    draw_circle_lines(at.x, at.y, r * 0.8, 2., solid);
    let size = (r * 0.5) as u16;
    let w = measure_text("ATK", None, size, 1.).width;
    draw_text("ATK", at.x - w / 2., at.y + size as f32 * 0.3, size as f32, solid);
    // Menu button.
    let (m, mr) = menu_button();
    draw_circle(m.x, m.y, mr, faint);
    for i in -1..=1 {
        let y = m.y + i as f32 * mr * 0.35;
        draw_line(m.x - mr * 0.45, y, m.x + mr * 0.45, y, 2., solid);
    }
}

/// True if touch controls have been used (to pick on-screen hints).
pub fn in_use() -> bool {
    STATE.lock().unwrap().used
}
