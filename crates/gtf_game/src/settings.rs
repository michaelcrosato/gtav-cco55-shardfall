//! The player's settings (PLAN.md §5.9: audio, display, the HUD, controls, accessibility):
//! edited in the settings screen, kept by the host (`AppRequests.settings`) and handed back at
//! start (`host.settings <json>`); the display's are the host's to apply (`AppRequests.display`).
//! Each page is a short list (≤ 7 items, the 10-foot rule).

use pav_core::present::{GlyphStyle, ItemValue, MenuItem};
use serde::{Deserialize, Serialize};

/// The graphics quality presets (the host's renderer settings, and how many people and cars).
/// Auto, the default, leaves the renderer to the host: Medium on a phone or tablet, Low on a
/// software renderer (a browser without a GPU), else High.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    #[default]
    Auto,
    Low,
    Medium,
    High,
    Ultra,
}

impl Quality {
    pub const ALL: [Quality; 5] = [Quality::Auto, Quality::Low, Quality::Medium, Quality::High, Quality::Ultra];

    /// The preset's name as the player reads it.
    pub fn name(self) -> String {
        match self {
            Quality::Auto => crate::tr!("settings.quality.auto"),
            Quality::Low => crate::tr!("settings.quality.low"),
            Quality::Medium => crate::tr!("settings.quality.medium"),
            Quality::High => crate::tr!("settings.quality.high"),
            Quality::Ultra => crate::tr!("settings.quality.ultra"),
        }
    }

    /// The share of the population the streets get (people and traffic).
    pub fn population(self) -> f32 {
        match self {
            Quality::Low => 0.55,
            Quality::Medium => 0.8,
            Quality::Auto | Quality::High | Quality::Ultra => 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    // Audio
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    pub dialogue: f32,
    /// The station a car's radio comes on with (none: the car's own).
    pub station: Option<String>,
    // Display (the host applies these)
    pub fullscreen: bool,
    pub quality: Quality,
    pub render_scale: f32,
    pub dynamic_res: bool,
    pub vsync: bool,
    pub brightness: f32,
    // HUD
    pub fps: bool,
    pub hud_scale: f32,
    pub safe_area: f32,
    // Controls
    pub aim_assist: f32,
    pub sensitivity: f32,
    pub sensitivity_y: f32,
    pub invert_y: bool,
    pub sprint_toggle: bool,
    pub vibration: bool,
    pub glyphs: GlyphStyle,
    // Accessibility
    pub subtitles: bool,
    pub subtitle_size: f32,
    pub colorblind: bool,
    pub reduce_shake: bool,
    pub high_contrast: bool,
    pub wheel_slowmo: bool,
    /// The camera swings back behind the player's movement after 2 s without look input.
    pub recentre: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master: 0.8,
            music: 0.7,
            sfx: 0.9,
            dialogue: 1.0,
            station: None,
            fullscreen: false,
            quality: Quality::Auto,
            render_scale: 1.0,
            dynamic_res: true,
            vsync: true,
            brightness: 1.0,
            // Off until asked for (HUD → the frame-rate readout): 52in1's covers and sessions show
            // the game alone (PROGRESS.md, Decisions, 2026-11-29).
            fps: false,
            hud_scale: 1.0,
            safe_area: 0.05,
            aim_assist: 1.0,
            sensitivity: 1.0,
            sensitivity_y: 1.0,
            invert_y: false,
            sprint_toggle: false,
            vibration: true,
            glyphs: GlyphStyle::Auto,
            subtitles: true,
            subtitle_size: 1.0,
            colorblind: false,
            reduce_shake: false,
            high_contrast: false,
            wheel_slowmo: true,
            recentre: true,
        }
    }
}

/// The settings pages, in tab order (their ids: `page_names` gives what the tabs say).
pub const PAGES: [&str; 5] = ["AUDIO", "DISPLAY", "HUD", "CONTROLS", "ACCESSIBILITY"];

/// The settings pages' names as the player reads them, in tab order (`PAGES`).
pub fn page_names() -> Vec<String> {
    vec![
        crate::tr!("settings.tab.audio"),
        crate::tr!("settings.tab.display"),
        crate::tr!("settings.tab.hud"),
        crate::tr!("settings.tab.controls"),
        crate::tr!("settings.tab.accessibility"),
    ]
}

/// The button prompts' styles, in the choice's order.
const GLYPHS: [GlyphStyle; 4] = [GlyphStyle::Auto, GlyphStyle::PlayStation, GlyphStyle::Xbox, GlyphStyle::Keyboard];

/// A button prompt style's name (the consoles' names are names: as they are).
fn glyph_name(g: GlyphStyle) -> String {
    match g {
        GlyphStyle::Auto => crate::tr!("settings.controls.prompts.auto"),
        GlyphStyle::PlayStation => "PlayStation".into(),
        GlyphStyle::Xbox => "Xbox".into(),
        GlyphStyle::Keyboard => crate::tr!("settings.controls.prompts.keyboard"),
    }
}

fn slider(id: &str, label: String, v: f32, text: String) -> MenuItem {
    MenuItem { id: id.into(), label, value: ItemValue::Slider { value: v.clamp(0.0, 1.0), text }, enabled: true, note: None }
}

fn toggle(id: &str, label: String, on: bool) -> MenuItem {
    MenuItem { id: id.into(), label, value: ItemValue::Toggle { on }, enabled: true, note: None }
}

fn choice(id: &str, label: String, options: Vec<String>, index: usize) -> MenuItem {
    MenuItem { id: id.into(), label, value: ItemValue::Choice { options, index }, enabled: true, note: None }
}

fn pct(v: f32) -> String {
    crate::tr!("settings.percent", percent = (v * 100.0).round() as i64)
}

/// The radio's stations (id, name), for the default station's choices.
fn stations() -> Vec<(String, String)> {
    crate::radio::def().map(|d| d.station.iter().map(|s| (s.id.clone(), s.name.clone())).collect()).unwrap_or_default()
}

impl Settings {
    /// The items on settings page `page` (`web`: the browser's, where the page owns full screen
    /// and v-sync).
    pub fn items(&self, page: usize, web: bool) -> Vec<MenuItem> {
        use crate::tr;
        let stations = stations();
        match page {
            0 => {
                // (The stations' names are names: as they are.)
                let mut names = vec![tr!("settings.audio.station.own")];
                names.extend(stations.iter().map(|s| s.1.clone()));
                let at = self.station.as_ref().and_then(|s| stations.iter().position(|x| &x.0 == s)).map_or(0, |i| i + 1);
                vec![
                    slider("master", tr!("settings.audio.master"), self.master, pct(self.master)),
                    slider("music", tr!("settings.audio.music"), self.music, pct(self.music)),
                    slider("sfx", tr!("settings.audio.sfx"), self.sfx, pct(self.sfx)),
                    slider("dialogue", tr!("settings.audio.dialogue"), self.dialogue, pct(self.dialogue)),
                    choice("station", tr!("settings.audio.station"), names, at),
                ]
            }
            1 => {
                let mut v = vec![
                    choice(
                        "quality",
                        tr!("settings.display.quality"),
                        Quality::ALL.iter().map(|q| q.name()).collect(),
                        self.quality as usize,
                    ),
                    slider(
                        "render_scale",
                        tr!("settings.display.render_scale"),
                        (self.render_scale - 0.5) / 0.5,
                        pct(self.render_scale),
                    ),
                    toggle("dynamic_res", tr!("settings.display.dynamic_res"), self.dynamic_res),
                    slider("brightness", tr!("settings.display.brightness"), (self.brightness - 0.7) / 0.6, pct(self.brightness)),
                ];
                if !web {
                    v.insert(0, toggle("fullscreen", tr!("settings.display.fullscreen"), self.fullscreen));
                    v.push(toggle("vsync", tr!("settings.display.vsync"), self.vsync));
                }
                v
            }
            2 => vec![
                toggle("fps", tr!("settings.hud.fps"), self.fps),
                slider("hud_scale", tr!("settings.hud.size"), (self.hud_scale - 0.8) / 0.4, pct(self.hud_scale)),
                slider("safe_area", tr!("settings.hud.safe_area"), self.safe_area / 0.1, pct(self.safe_area)),
            ],
            3 => vec![
                slider(
                    "aim_assist",
                    tr!("settings.controls.aim_assist"),
                    self.aim_assist,
                    if self.aim_assist <= 0.0 { tr!("settings.controls.aim_assist.off") } else { pct(self.aim_assist) },
                ),
                slider(
                    "sensitivity",
                    tr!("settings.controls.camera_x"),
                    (self.sensitivity - 0.4) / 1.6,
                    format!("{:.1}", self.sensitivity),
                ),
                slider(
                    "sensitivity_y",
                    tr!("settings.controls.camera_y"),
                    (self.sensitivity_y - 0.4) / 1.6,
                    format!("{:.1}", self.sensitivity_y),
                ),
                toggle("invert_y", tr!("settings.controls.invert_y"), self.invert_y),
                choice(
                    "sprint_toggle",
                    tr!("settings.controls.sprint"),
                    vec![tr!("settings.controls.sprint.hold"), tr!("settings.controls.sprint.toggle")],
                    self.sprint_toggle as usize,
                ),
                toggle("vibration", tr!("settings.controls.vibration"), self.vibration),
                choice(
                    "glyphs",
                    tr!("settings.controls.prompts"),
                    GLYPHS.iter().map(|g| glyph_name(*g)).collect(),
                    GLYPHS.iter().position(|g| *g == self.glyphs).unwrap_or(0),
                ),
            ],
            _ => vec![
                toggle("subtitles", tr!("settings.access.subtitles"), self.subtitles),
                slider(
                    "subtitle_size",
                    tr!("settings.access.subtitle_size"),
                    (self.subtitle_size - 0.8) / 0.6,
                    pct(self.subtitle_size),
                ),
                toggle("colorblind", tr!("settings.access.colorblind"), self.colorblind),
                toggle("reduce_shake", tr!("settings.access.reduce_shake"), self.reduce_shake),
                toggle("high_contrast", tr!("settings.access.high_contrast"), self.high_contrast),
                toggle("wheel_slowmo", tr!("settings.access.wheel_slowmo"), self.wheel_slowmo),
                toggle("recentre", tr!("settings.access.recentre"), self.recentre),
            ],
        }
    }

    /// The graphics preset's name as the player reads it.
    pub fn quality_name(&self) -> String {
        self.quality.name()
    }

    /// Changes setting `id` one step (`dir` -1 or 1; 0 toggles or cycles forward). Returns
    /// whether anything changed.
    pub fn adjust(&mut self, id: &str, dir: i32) -> bool {
        let before = self.clone();
        let stations = stations();
        let step = |v: &mut f32, lo: f32, hi: f32, by: f32| {
            let d = if dir == 0 { by } else { by * dir as f32 };
            *v = ((*v + d) * 100.0).round() / 100.0;
            if dir == 0 && *v > hi + 1e-4 {
                *v = lo;
            }
            *v = v.clamp(lo, hi);
        };
        let cycle = |i: usize, n: usize| (i as i32 + if dir == 0 { 1 } else { dir }).rem_euclid(n as i32) as usize;
        match id {
            "master" => step(&mut self.master, 0.0, 1.0, 0.1),
            "music" => step(&mut self.music, 0.0, 1.0, 0.1),
            "sfx" => step(&mut self.sfx, 0.0, 1.0, 0.1),
            "dialogue" => step(&mut self.dialogue, 0.0, 1.0, 0.1),
            "station" => {
                let at = self.station.as_ref().and_then(|s| stations.iter().position(|x| &x.0 == s)).map_or(0, |i| i + 1);
                let next = cycle(at, stations.len() + 1);
                self.station = (next > 0).then(|| stations[next - 1].0.clone());
            }
            "quality" => self.quality = Quality::ALL[cycle(self.quality as usize, Quality::ALL.len())],
            "render_scale" => step(&mut self.render_scale, 0.5, 1.0, 0.05),
            "brightness" => step(&mut self.brightness, 0.7, 1.3, 0.05),
            "hud_scale" => step(&mut self.hud_scale, 0.8, 1.2, 0.05),
            "safe_area" => step(&mut self.safe_area, 0.0, 0.1, 0.01),
            "aim_assist" => step(&mut self.aim_assist, 0.0, 1.0, 0.1),
            "sensitivity" => step(&mut self.sensitivity, 0.4, 2.0, 0.1),
            "sensitivity_y" => step(&mut self.sensitivity_y, 0.4, 2.0, 0.1),
            "subtitle_size" => step(&mut self.subtitle_size, 0.8, 1.4, 0.1),
            "fullscreen" => self.fullscreen = !self.fullscreen,
            "dynamic_res" => self.dynamic_res = !self.dynamic_res,
            "vsync" => self.vsync = !self.vsync,
            "fps" => self.fps = !self.fps,
            "invert_y" => self.invert_y = !self.invert_y,
            "sprint_toggle" => self.sprint_toggle = !self.sprint_toggle,
            "recentre" => self.recentre = !self.recentre,
            "vibration" => self.vibration = !self.vibration,
            "subtitles" => self.subtitles = !self.subtitles,
            "colorblind" => self.colorblind = !self.colorblind,
            "reduce_shake" => self.reduce_shake = !self.reduce_shake,
            "high_contrast" => self.high_contrast = !self.high_contrast,
            "wheel_slowmo" => self.wheel_slowmo = !self.wheel_slowmo,
            "glyphs" => {
                let i = GLYPHS.iter().position(|g| *g == self.glyphs).unwrap_or(0);
                self.glyphs = GLYPHS[cycle(i, GLYPHS.len())];
            }
            _ => {}
        }
        *self != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_stay_short_and_values_step() {
        let mut s = Settings::default();
        for p in 0..PAGES.len() {
            for web in [false, true] {
                let n = s.items(p, web).len();
                assert!((1..=7).contains(&n), "page {p} has {n} items");
            }
        }
        assert!(s.adjust("master", 1));
        assert_eq!(s.master, 0.9);
        assert!(s.adjust("master", 1));
        assert!(!s.adjust("master", 1), "clamped at the top: no change");
        assert_eq!(s.master, 1.0);
        assert!(!s.fps, "the readout is off until asked for");
        assert!(s.adjust("fps", 0));
        assert!(s.fps);
        assert!(s.adjust("glyphs", -1));
        assert_eq!(s.glyphs, GlyphStyle::Keyboard, "choices wrap");
        assert_eq!(s.quality, Quality::Auto, "the host picks unless the player does");
        assert!(s.adjust("quality", 1));
        assert_eq!(s.quality, Quality::Low);
        assert!(s.adjust("quality", -2));
        assert_eq!(s.quality, Quality::Ultra, "the presets wrap");
        // The default station: the car's own, then each station in turn, then the car's own again.
        let n = crate::radio::def().unwrap().station.len();
        for _ in 0..n {
            assert!(s.adjust("station", 1));
            assert!(s.station.is_some());
        }
        assert!(s.adjust("station", 1));
        assert_eq!(s.station, None);
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        assert_eq!(serde_json::from_str::<Settings>("{\"fps\":false}").unwrap().master, 0.8, "missing keys default");
    }

    #[test]
    fn the_browser_leaves_full_screen_and_vsync_to_the_page() {
        let s = Settings::default();
        let ids = |web| s.items(1, web).into_iter().map(|i| i.id).collect::<Vec<_>>();
        assert!(ids(false).contains(&"fullscreen".to_string()) && ids(false).contains(&"vsync".to_string()));
        assert!(!ids(true).contains(&"fullscreen".to_string()) && !ids(true).contains(&"vsync".to_string()));
    }
}
