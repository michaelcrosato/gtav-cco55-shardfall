//! An on-screen controller for touch screens (phones, tablets): a game that plays on a
//! controller plays by touch too, with every button it reads on the screen and two thumbs for
//! its sticks.
//!
//! - **Sticks.** A thumb that lands on the left half of the screen, away from the buttons, is
//!   the left stick: it centres where it lands and follows a thumb that runs past its edge. The
//!   right half is the right stick (the camera) the same way.
//! - **Buttons.** The face buttons sit bottom right with R1 and R2 above them; the D-pad sits
//!   left, above the left thumb, with L1 and L2 above it; L3 and R3 are beside the shoulder
//!   buttons, Options top right and the touchpad's press beside it. Each shows the glyph the
//!   game's prompts use, so "△ Get in" names the button to press. A press is never lost, however
//!   short: it counts on the next frame the game reads ([`TouchPad::take`]).
//! - **The game's own taps.** A finger that lands on something the UI kit draws to be tapped (a
//!   menu row, a phone tile; [`crate::Ui::tappable_at`]) is the UI's, unless it lands on a button.
//!
//! Positions are egui points (CSS pixels in the browser). The host lays the pad out for its
//! screen ([`TouchPad::layout`]), feeds it the fingers ([`TouchPad::down`], [`TouchPad::moved`],
//! [`TouchPad::up`]), merges [`TouchPad::take`] into the controller it reads, and hands
//! [`TouchPad::view`] to the kit to draw ([`crate::HostInfo::touch_pad`]).

use std::collections::BTreeMap;

use egui::{Color32, Pos2, Rect, Shape, Stroke, pos2, vec2};
use glam::Vec2;
use pav_core::input::{PadState, pad};
use pav_core::present::PadButton;

use crate::paint::Cx;

/// A stick's reach in points at scale 1: full deflection at its edge.
const STICK_R: f32 = 52.0;
/// Deflection under this (of 1) is none: a resting thumb doesn't drift.
const DEAD: f32 = 0.08;
/// A finger counts as on a button this far past its edge (of its radius).
const SLOP: f32 = 1.2;

/// A button on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Button {
    /// The controller bit it presses (`pav_core::input::pad`).
    pub bit: u32,
    pub center: Pos2,
    pub r: f32,
}

/// A stick a thumb holds: where it landed and where it is (within the stick's reach).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stick {
    pub anchor: Pos2,
    pub knob: Pos2,
}

/// What the kit draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub buttons: Vec<Button>,
    /// The buttons held now, drawn pressed.
    pub held: u32,
    pub left: Option<Stick>,
    pub right: Option<Stick>,
    /// Where the left thumb rests (a faint ring while no thumb holds the stick).
    pub left_home: Pos2,
    /// The sticks' reach in points.
    pub stick_r: f32,
}

impl View {
    /// An upright screen (taller than wide): the pad fills the bottom, and the HUD's bottom
    /// corners and centred lines go above it.
    pub fn upright(&self, screen: Rect) -> bool {
        screen.height() > screen.width()
    }

    /// The top of the pad's controls in the screen's lower half: what goes above the pad on an
    /// upright screen sits above this.
    pub fn top(&self, screen: Rect) -> f32 {
        let low = self.buttons.iter().filter(|b| b.center.y > screen.center().y).map(|b| b.center.y - b.r);
        low.fold(self.left_home.y - self.stick_r, f32::min)
    }

    /// The left edge of the right thumb's buttons (the face buttons, R1, R2, R3).
    pub fn right_thumb_left(&self) -> f32 {
        const RIGHT: u32 = pad::SOUTH | pad::EAST | pad::WEST | pad::NORTH | pad::R1 | pad::R2 | pad::R3;
        self.buttons.iter().filter(|b| b.bit & RIGHT != 0).map(|b| b.center.x - b.r).fold(f32::INFINITY, f32::min)
    }

    /// The right edge of the buttons in the screen's top-left quarter (the L buttons, sideways).
    pub fn top_left_right(&self, screen: Rect) -> f32 {
        let c = screen.center();
        let tl = self.buttons.iter().filter(|b| b.center.x < c.x && b.center.y < c.y).map(|b| b.center.x + b.r);
        tl.fold(screen.left(), f32::max)
    }

    /// The right edge of the left thumb's resting place (its stick's ring).
    pub fn left_thumb_right(&self) -> f32 {
        self.left_home.x + self.stick_r
    }

    /// Where a bar of `size` goes along the bottom, clear of the pad: centred between the
    /// thumbs where it fits (a sideways screen), else at the top left.
    pub fn bar_spot(&self, screen: Rect, size: egui::Vec2, margin: f32) -> Rect {
        let band = screen.bottom() - size.y - 2.0 * margin;
        let mid = screen.center().x;
        let low = |b: &&Button| b.center.y + b.r > band;
        let left = self.buttons.iter().filter(|b| b.center.x < mid).filter(low).map(|b| b.center.x + b.r);
        let left = left.fold(self.left_thumb_right(), f32::max);
        let right = self.buttons.iter().filter(|b| b.center.x >= mid).filter(low).map(|b| b.center.x - b.r);
        let right = right.fold(screen.right(), f32::min);
        if right - left >= size.x + 2.0 * margin {
            let x = ((left + right - size.x) * 0.5).clamp(left + margin, right - margin - size.x);
            Rect::from_min_size(pos2(x, screen.bottom() - margin - size.y), size)
        } else {
            Rect::from_min_size(screen.min + vec2(margin, margin), size)
        }
    }
}

/// What a finger holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    Button(u32),
    Left,
    Right,
    /// The UI's (a menu row): the host gives it to egui.
    Ui,
    /// A second thumb on a stick already held: nothing.
    Nothing,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    hold: Hold,
    anchor: Pos2,
    pos: Pos2,
}

/// The on-screen controller's state: its layout, the fingers on it and the presses not yet read.
#[derive(Clone, Debug)]
pub struct TouchPad {
    screen: Rect,
    scale: f32,
    buttons: Vec<Button>,
    left_home: Pos2,
    fingers: BTreeMap<u64, Finger>,
    /// Presses since the last `take`: a tap shorter than a frame still counts.
    pressed: u32,
}

impl Default for TouchPad {
    fn default() -> Self {
        Self { screen: Rect::ZERO, scale: 1.0, buttons: Vec::new(), left_home: Pos2::ZERO, fingers: BTreeMap::new(), pressed: 0 }
    }
}

impl TouchPad {
    pub fn new() -> Self {
        Self::default()
    }

    /// A pad laid out for a `w` x `h` screen at the origin (captures: one point a pixel).
    pub fn sized(w: f32, h: f32) -> Self {
        let mut p = Self::new();
        p.layout(Rect::from_min_size(Pos2::ZERO, vec2(w, h)));
        p
    }

    /// Lays the pad out for `screen` (egui points). Cheap when the screen is unchanged.
    pub fn layout(&mut self, screen: Rect) {
        if screen == self.screen && !self.buttons.is_empty() {
            return;
        }
        self.screen = screen;
        let (w, h) = (screen.width(), screen.height());
        let s = (w.min(h) / 380.0).clamp(0.8, 1.5);
        self.scale = s;
        let m = 14.0 * s;
        // Face buttons and triggers; the D-pad, the stick clicks, Options and the touchpad.
        let rb = 25.0 * s;
        let rs = 19.0 * s;
        let d = 2.0 * rb + 8.0 * s;
        let e = 2.0 * rs + 6.0 * s;
        let at = |x: f32, y: f32| screen.min + vec2(x, y);
        let mut b = Vec::with_capacity(16);
        let mut push = |bit: u32, center: Pos2, r: f32| b.push(Button { bit, center, r });
        // The face buttons, bottom right; R2 (the throttle, the trigger) and R1 above them.
        let c = at(w - m - rb - d, h - m - rb - d);
        push(pad::NORTH, c + vec2(0.0, -d), rb);
        push(pad::SOUTH, c + vec2(0.0, d), rb);
        push(pad::WEST, c + vec2(-d, 0.0), rb);
        push(pad::EAST, c + vec2(d, 0.0), rb);
        let rt = rb * 1.15;
        let right_row = c.y - d - rb - 10.0 * s - rt;
        let r2 = pos2(screen.max.x - m - rt, right_row);
        let r1 = r2 - vec2(2.0 * rt + 10.0 * s, 0.0);
        push(pad::R2, r2, rt);
        push(pad::R1, r1, rb);
        push(pad::R3, r1 - vec2(rt + rb + 10.0 * s, 0.0), rs);
        // The D-pad above where the left thumb rests; L2 and L1 above it.
        let home = at(m + STICK_R * s + 6.0 * s, h - m - STICK_R * s);
        let dc = pos2(screen.min.x + m + rs + e, home.y - STICK_R * s - 12.0 * s - rs - e);
        push(pad::UP, dc + vec2(0.0, -e), rs);
        push(pad::DOWN, dc + vec2(0.0, e), rs);
        push(pad::LEFT, dc + vec2(-e, 0.0), rs);
        push(pad::RIGHT, dc + vec2(e, 0.0), rs);
        let left_row = dc.y - e - rs - 10.0 * s - rt;
        let l2 = pos2(screen.min.x + m + rt, left_row);
        let l1 = l2 + vec2(2.0 * rt + 10.0 * s, 0.0);
        push(pad::L2, l2, rt);
        push(pad::L1, l1, rb);
        push(pad::L3, l1 + vec2(rt + rb + 10.0 * s, 0.0), rs);
        // Options top right, the touchpad's press (the map) beside it (the top centre is the
        // title's and the banners').
        let options = pos2(screen.max.x - m - rs, screen.min.y + m + rs);
        push(pad::START, options, rs);
        push(pad::TOUCHPAD, options - vec2(2.0 * rs + 10.0 * s, 0.0), rs);
        self.buttons = b;
        self.left_home = home;
        // Fingers already down keep what they hold; a button moved away lets go of nothing.
    }

    /// The button under `p`: the nearest one within reach.
    fn button_at(&self, p: Pos2) -> Option<Button> {
        self.buttons
            .iter()
            .filter(|b| b.center.distance(p) <= b.r * SLOP)
            .min_by(|a, b| a.center.distance(p).total_cmp(&b.center.distance(p)))
            .copied()
    }

    /// A finger lands at `p`. `tappable`: the UI kit has something to tap there. Returns
    /// whether the pad took it (false: the host gives it to egui).
    pub fn down(&mut self, id: u64, p: Pos2, tappable: bool) -> bool {
        let held = |hold: Hold| self.fingers.values().any(|f| f.hold == hold);
        let hold = if let Some(b) = self.button_at(p) {
            self.pressed |= b.bit;
            Hold::Button(b.bit)
        } else if tappable {
            Hold::Ui
        } else {
            let side = if p.x < self.screen.center().x { Hold::Left } else { Hold::Right };
            if held(side) { Hold::Nothing } else { side }
        };
        self.fingers.insert(id, Finger { hold, anchor: p, pos: p });
        hold != Hold::Ui
    }

    /// A finger moves. Returns whether it is the UI's (the host passes it on to egui).
    pub fn moved(&mut self, id: u64, p: Pos2) -> bool {
        let reach = STICK_R * self.scale;
        let Some(f) = self.fingers.get_mut(&id) else { return false };
        f.pos = p;
        if matches!(f.hold, Hold::Left | Hold::Right) {
            // A thumb past the stick's edge drags the stick along.
            let d = p - f.anchor;
            if d.length() > reach {
                f.anchor = p - d.normalized() * reach;
            }
        }
        f.hold == Hold::Ui
    }

    /// A finger lifts (or the browser cancelled it). Returns whether it was the UI's.
    pub fn up(&mut self, id: u64) -> bool {
        self.fingers.remove(&id).is_some_and(|f| f.hold == Hold::Ui)
    }

    /// Lets go of every finger and drops the presses not yet read. The window lost focus, so a
    /// finger's lift may never arrive (a notification pulled down, another app, the hub's page).
    pub fn release(&mut self) {
        self.fingers.clear();
        self.pressed = 0;
    }

    /// Whether a finger is on the pad (a button or a stick).
    pub fn active(&self) -> bool {
        self.fingers.values().any(|f| !matches!(f.hold, Hold::Ui | Hold::Nothing))
    }

    fn held(&self) -> u32 {
        self.fingers.values().fold(0, |acc, f| if let Hold::Button(bit) = f.hold { acc | bit } else { acc })
    }

    fn stick(&self, which: Hold) -> Vec2 {
        let reach = STICK_R * self.scale.max(0.1);
        let Some(f) = self.fingers.values().find(|f| f.hold == which) else { return Vec2::ZERO };
        let d = f.pos - f.anchor;
        // Screen y grows down; a stick's grows up.
        let v = (Vec2::new(d.x, -d.y) / reach).clamp_length_max(1.0);
        if v.length() < DEAD { Vec2::ZERO } else { v }
    }

    /// The controller as the pad holds it now, with every press since the last call.
    pub fn take(&mut self) -> PadState {
        let held = self.held();
        let pressed = std::mem::take(&mut self.pressed);
        let trigger = |bit: u32| if held & bit != 0 { 1.0 } else { 0.0 };
        PadState {
            held,
            pressed,
            stick_l: self.stick(Hold::Left),
            stick_r: self.stick(Hold::Right),
            l2: trigger(pad::L2),
            r2: trigger(pad::R2),
        }
    }

    /// What the kit draws.
    pub fn view(&self) -> View {
        let reach = STICK_R * self.scale;
        let stick = |which: Hold| {
            self.fingers.values().find(|f| f.hold == which).map(|f| {
                let d = f.pos - f.anchor;
                let d = if d.length() > reach { d.normalized() * reach } else { d };
                Stick { anchor: f.anchor, knob: f.anchor + d }
            })
        };
        View {
            buttons: self.buttons.clone(),
            held: self.held(),
            left: stick(Hold::Left),
            right: stick(Hold::Right),
            left_home: self.left_home,
            stick_r: reach,
        }
    }
}

/// The glyph a controller bit shows.
fn glyph(bit: u32) -> Option<PadButton> {
    use PadButton::*;
    Some(match bit {
        pad::SOUTH => South,
        pad::EAST => East,
        pad::WEST => West,
        pad::NORTH => North,
        pad::L1 => L1,
        pad::R1 => R1,
        pad::L2 => L2,
        pad::R2 => R2,
        pad::L3 => L3,
        pad::R3 => R3,
        pad::START => Start,
        pad::SELECT => Select,
        pad::TOUCHPAD => Touchpad,
        _ => return None,
    })
}

impl Cx<'_> {
    /// Draws the on-screen controller over everything else (`HostInfo::touch_pad`).
    pub(crate) fn touch_pad(&self, v: &View) {
        let cx = self.faded(0.68);
        let ring = Stroke::new(2.0, Color32::from_white_alpha(150));
        // The left stick: its ring where the thumb landed and the knob where it is, or, while no
        // thumb holds it, faintly where the thumb rests. The right one shows only while held.
        match v.left {
            Some(s) => stick_ring(&cx, s, v.stick_r, ring),
            None => {
                cx.p.circle_stroke(v.left_home, v.stick_r, Stroke::new(1.5, Color32::from_white_alpha(70)));
                cx.p.circle_filled(v.left_home, v.stick_r * 0.42, Color32::from_white_alpha(28));
            }
        }
        if let Some(s) = v.right {
            stick_ring(&cx, s, v.stick_r, ring);
        }
        for b in &v.buttons {
            let held = v.held & b.bit != 0;
            // A dark disc behind each, so it reads on any picture; a held one lights up.
            let back = if held { Color32::from_white_alpha(120) } else { Color32::from_black_alpha(110) };
            cx.p.circle_filled(b.center, b.r, back);
            cx.p.circle_stroke(b.center, b.r, Stroke::new(1.5, Color32::from_white_alpha(if held { 230 } else { 120 })));
            let arrow = match b.bit {
                pad::UP => Some(vec2(0.0, -1.0)),
                pad::DOWN => Some(vec2(0.0, 1.0)),
                pad::LEFT => Some(vec2(-1.0, 0.0)),
                pad::RIGHT => Some(vec2(1.0, 0.0)),
                _ => None,
            };
            if let Some(dir) = arrow {
                // A D-pad arrow: a triangle pointing its way.
                let k = b.r * 0.46;
                let side = vec2(-dir.y, dir.x);
                let tip = b.center + dir * k;
                let base = b.center - dir * k * 0.6;
                cx.p.add(Shape::convex_polygon(
                    vec![tip, base + side * k * 0.85, base - side * k * 0.85],
                    Color32::from_white_alpha(235),
                    Stroke::NONE,
                ));
            } else if let Some(g) = glyph(b.bit) {
                let h = match g {
                    PadButton::South | PadButton::East | PadButton::West | PadButton::North => b.r * 1.55,
                    PadButton::Touchpad => b.r * 0.9,
                    _ => b.r * 1.15,
                };
                cx.paint_glyph(g, b.center, h);
            }
        }
    }
}

/// A held stick: its ring where the thumb landed, the knob where the thumb is.
fn stick_ring(cx: &Cx, s: Stick, r: f32, ring: Stroke) {
    cx.p.circle_filled(s.anchor, r, Color32::from_black_alpha(40));
    cx.p.circle_stroke(s.anchor, r, ring);
    cx.p.circle_filled(s.knob, r * 0.42, Color32::from_white_alpha(150));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(w: f32, h: f32) -> TouchPad {
        let mut p = TouchPad::new();
        p.layout(Rect::from_min_size(Pos2::ZERO, vec2(w, h)));
        p
    }

    fn at(p: &TouchPad, bit: u32) -> Pos2 {
        p.buttons.iter().find(|b| b.bit == bit).unwrap().center
    }

    #[test]
    fn every_button_the_games_read_is_on_screen_and_none_overlap() {
        for (w, h) in [(360.0, 780.0), (780.0, 360.0), (1024.0, 768.0), (390.0, 844.0), (667.0, 375.0), (568.0, 320.0)] {
            let p = make(w, h);
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(w, h));
            for bit in [
                pad::SOUTH,
                pad::EAST,
                pad::WEST,
                pad::NORTH,
                pad::L1,
                pad::R1,
                pad::L2,
                pad::R2,
                pad::L3,
                pad::R3,
                pad::UP,
                pad::DOWN,
                pad::LEFT,
                pad::RIGHT,
                pad::START,
                pad::TOUCHPAD,
            ] {
                let b = p.buttons.iter().find(|b| b.bit == bit).unwrap_or_else(|| panic!("{w}x{h}: bit {bit} on screen"));
                let inside = screen.shrink(b.r - 0.5);
                assert!(inside.contains(b.center), "{w}x{h}: bit {bit} inside the screen: {:?}", b.center);
            }
            for (i, a) in p.buttons.iter().enumerate() {
                for b in &p.buttons[i + 1..] {
                    assert!(
                        a.center.distance(b.center) >= a.r + b.r,
                        "{w}x{h}: bits {} and {} apart ({:?} {:?})",
                        a.bit,
                        b.bit,
                        a.center,
                        b.center
                    );
                }
            }
        }
    }

    #[test]
    fn a_tap_on_a_button_counts_once_even_between_two_frames() {
        let mut p = make(780.0, 360.0);
        let cross = at(&p, pad::SOUTH);
        assert!(p.down(1, cross, false));
        assert!(!p.up(1));
        let st = p.take();
        assert_eq!(st.pressed, pad::SOUTH, "the tap counts");
        assert_eq!(st.held, 0, "and is over");
        assert_eq!(p.take().pressed, 0, "once");
        // Held: pressed on the first frame, held on every one.
        p.down(2, at(&p, pad::R2), false);
        let st = p.take();
        assert_eq!((st.pressed, st.held, st.r2), (pad::R2, pad::R2, 1.0));
        let st = p.take();
        assert_eq!((st.pressed, st.held), (0, pad::R2));
        p.up(2);
        assert_eq!(p.take().held, 0);
    }

    #[test]
    fn two_thumbs_are_the_two_sticks() {
        let mut p = make(780.0, 360.0);
        // The left thumb lands in the open and pushes up and right past the stick's edge.
        assert!(p.down(1, pos2(150.0, 300.0), false));
        p.moved(1, pos2(150.0 + 200.0, 300.0 - 200.0));
        // The right thumb drags left, half way.
        assert!(p.down(2, pos2(450.0, 200.0), false));
        p.moved(2, pos2(450.0 - STICK_R * p.scale * 0.5, 200.0));
        let st = p.take();
        assert!((st.stick_l.length() - 1.0).abs() < 1e-4, "full: {:?}", st.stick_l);
        assert!(st.stick_l.x > 0.6 && st.stick_l.y > 0.6, "up and right: {:?}", st.stick_l);
        assert!((st.stick_r - Vec2::new(-0.5, 0.0)).length() < 1e-3, "{:?}", st.stick_r);
        // The stick follows the thumb: coming back a little moves it back at once.
        p.moved(1, pos2(150.0 + 190.0, 300.0 - 200.0));
        assert!(p.take().stick_l.length() < 1.0);
        // A third finger on the left while the stick is held does nothing.
        assert!(p.down(3, pos2(120.0, 330.0), false));
        p.up(1);
        p.up(2);
        p.up(3);
        let st = p.take();
        assert_eq!((st.stick_l, st.stick_r, st.held), (Vec2::ZERO, Vec2::ZERO, 0));
        assert!(!p.active());
    }

    /// The window loses focus while a thumb holds the stick and another R2, and their lifts never
    /// come: nothing stays held, and a tap not yet read is dropped.
    #[test]
    fn losing_focus_lets_go_of_every_finger_and_press() {
        let mut p = make(780.0, 360.0);
        p.down(1, pos2(150.0, 300.0), false);
        p.moved(1, pos2(150.0, 240.0));
        p.down(2, at(&p, pad::R2), false);
        p.down(3, at(&p, pad::SOUTH), false);
        p.up(3);
        assert!(p.active());
        p.release();
        assert!(!p.active());
        assert_eq!(p.take(), PadState::default(), "nothing held, no stick, no press left");
        // The lifts arrive late, or never: nothing comes of them.
        assert!(!p.up(1));
        assert!(!p.up(2));
        assert_eq!(p.take(), PadState::default());
    }

    #[test]
    fn a_finger_on_the_uis_tap_targets_is_the_uis_unless_on_a_button() {
        let mut p = make(780.0, 360.0);
        assert!(!p.down(1, pos2(390.0, 180.0), true), "a menu row: egui's");
        assert!(p.moved(1, pos2(392.0, 182.0)), "and stays egui's");
        assert!(p.up(1));
        assert_eq!(p.take(), PadState::default(), "the pad saw nothing");
        assert!(p.down(2, at(&p, pad::EAST), true), "a button over a row: the button's");
        assert_eq!(p.take().pressed, pad::EAST);
    }
}
