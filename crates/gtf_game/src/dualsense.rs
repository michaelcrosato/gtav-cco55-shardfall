//! The DualSense's extras on 52in1 (AI Hub Catalogue v1, *The DualSense*; the page's
//! `hub:dualsense`): asked of the host as `AppRequests::pad`, which sends them only through
//! 52in1 and only while the player allows each. Every one adds to a control that works on any pad.
//!
//! - **The light bar**: the crook's own colour (Dez's, Mack's, Roxy's); police red and blue, in
//!   turn, at three stars or more; a dark red while wasted or busted. On the title and the other
//!   front pages, and in the attract loop, nobody is playing: the light goes back to 52in1, which
//!   glows it from the page's `theme-color`.
//! - **Adaptive triggers**: at the wheel R2 (the throttle) pushes back lightly and L2 (the brake)
//!   firmly; on foot with a gun, R2 gives way like a trigger's break. Every page but play lets
//!   both go.
//! - Haptics are the game's rumbles (`AppRequests::vibrate`); the touchpad's press is the map.

use pav_core::present::PadExtras;

use crate::Freeway;
use crate::frontend::Page;

/// The throttle's push, the brake's, and a gun's trigger (52in1's effects).
const THROTTLE: &str = r#"{"kind":"resist","from":0.05,"strength":0.25}"#;
const BRAKE: &str = r#"{"kind":"resist","from":0.1,"strength":0.55}"#;
const GUN: &str = r#"{"kind":"weapon","from":0.3,"to":0.55,"strength":0.6}"#;

/// Police lights: red and blue in turn, twice a second.
const POLICE: [&str; 2] = ["#ff2a14", "#2a5bff"];

impl Freeway {
    /// What the light bar and the triggers say now, on this page.
    pub(crate) fn pad_extras(&self, page: Page) -> PadExtras {
        if !matches!(page, Page::Play | Page::Pause) {
            // The title, the menus before play, the loading cards and the attract loop: the light
            // back to the hub, both triggers let go.
            return PadExtras::default();
        }
        let light = if !self.fate.alive() {
            "#3a0606".to_string()
        } else if self.heat.stars >= 3 {
            POLICE[(self.time * 4.0) as usize % 2].to_string()
        } else {
            self.crew_color()
        };
        if page == Page::Pause {
            return PadExtras { light, ..Default::default() };
        }
        let (left, right) = if self.drive.vehicle().is_some() {
            (BRAKE, THROTTLE)
        } else if self.armed_with_gun() {
            ("", GUN)
        } else {
            ("", "")
        };
        PadExtras { light, left_trigger: left.into(), right_trigger: right.into() }
    }

    /// The crook played's colour, `#rrggbb`.
    fn crew_color(&self) -> String {
        crate::protagonists::def()
            .ok()
            .and_then(|d| d.protagonist.get(self.crew.current).map(|p| pav_core::color::to_hex(p.tint())))
            .unwrap_or_default()
    }

    /// A gun in hand (not fists, the bat or a grenade).
    fn armed_with_gun(&self) -> bool {
        crate::combat::def()
            .ok()
            .and_then(|d| d.weapon.get(self.arm_index()).map(|w| w.kind == crate::combat::Kind::Gun))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_effects_are_52in1s_json() {
        for e in [THROTTLE, BRAKE, GUN] {
            let v: serde_json::Value = serde_json::from_str(e).unwrap();
            assert!(["resist", "weapon"].contains(&v["kind"].as_str().unwrap()), "{e}");
            for k in ["from", "strength"] {
                assert!((0.0..=1.0).contains(&v[k].as_f64().unwrap()), "{e}: {k}");
            }
        }
        for c in POLICE {
            assert!(c.len() == 7 && c.starts_with('#'));
        }
    }
}
