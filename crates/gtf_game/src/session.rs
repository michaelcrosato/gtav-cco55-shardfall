//! 52in1 sessions (AI Hub Session Protocol v1, E15: `pav_core::games::Game::round`): the rounds
//! the hub deals Grand Theft Freeway-BX.
//!
//! - **Parallel and ghost**, `freeway/round/<mode>/<seat>`: "Earn the most cash before time runs
//!   out". Every copy starts the same (the round's seed picks the start), the seat picks the crook
//!   (Dez, Mack, Roxy, Dez; no switching) and a fast car waits beside them. Pockets start empty,
//!   and the score is the cash in them (stunt jumps, hold-ups, races, street jobs; a stay in
//!   hospital or a respray costs), with up to six stats the game already keeps. Ghost: the others
//!   are drawn as the crook or the car they are in.
//! - **Moments**, `freeway/moment/<id>`: a short mission (`content/freeway/missions/mo_*.toml`)
//!   opened straight into; won when it passes, lost when it fails or at time-up undecided.
//!
//! The session is part of the game's state, so replays, rewind and the tools see it as they see
//! the rest of the game.

use glam::{Vec2, Vec3};
use pav_core::entity::EntityId;
use pav_core::games::{RoundScene, RoundView};
use pav_core::sim::Sim;
use serde::{Deserialize, Serialize};

use crate::Freeway;

/// A moment the hub can deal: id (the page's `hub:moment`), its verb and seconds, the mission
/// that plays it and its goal (the page's line, at most 60 characters).
pub struct MomentDef {
    pub id: &'static str,
    pub verb: &'static str,
    pub seconds: u32,
    pub mission: &'static str,
    pub goal: &'static str,
}

/// The moments, in the order the page lists them (content/freeway/hub.json's `moments`).
pub const MOMENTS: &[MomentDef] = &[
    MomentDef { id: "pier-ramp", verb: "jump", seconds: 20, mission: "mo_pier_ramp", goal: "Land the Pier Ramp stunt jump" },
    MomentDef {
        id: "freeway-gap",
        verb: "jump",
        seconds: 20,
        mission: "mo_freeway_gap",
        goal: "Clear the Freeway Gap in one piece",
    },
    MomentDef {
        id: "lose-the-cops",
        verb: "escape",
        seconds: 45,
        mission: "mo_lose_the_cops",
        goal: "Lose your two wanted stars",
    },
    MomentDef {
        id: "repo-run",
        verb: "park",
        seconds: 40,
        mission: "mo_repo_run",
        goal: "Steal the marked car and park it at the lot",
    },
    MomentDef { id: "dock-shootout", verb: "defeat", seconds: 40, mission: "mo_dock_shootout", goal: "Take down the dock gang" },
    MomentDef {
        id: "pretzel-sprint",
        verb: "race",
        seconds: 45,
        mission: "mo_pretzel_sprint",
        goal: "Win the sprint through the Pretzel",
    },
];

/// The moment with this id.
pub fn moment(id: &str) -> Option<&'static MomentDef> {
    MOMENTS.iter().find(|m| m.id == id)
}

/// Whether mission `key` is a moment's: only a 52in1 moment round opens it (it has no contact
/// and no blip), so the campaign's completion leaves it out.
pub fn is_moment_mission(key: &str) -> bool {
    MOMENTS.iter().any(|m| m.mission == key)
}

/// Where a round starts: the player's feet and the car beside them (its centre and its heading,
/// degrees from north as the jumps' are). Each is near cash to earn and streams little.
struct Start {
    feet: [f32; 3],
    car: [f32; 3],
    heading: f32,
}

const STARTS: &[Start] = &[
    // The harbor quay, beside the Container Ramp's run-up: flat out west takes the jump.
    Start { feet: [50.0, 0.1, 366.0], car: [55.0, 0.1, 360.0], heading: 270.0 },
    // The beach road, lined up with the Pier Ramp eastbound.
    Start { feet: [-334.0, 0.1, 336.0], car: [-330.0, 0.1, 330.0], heading: 90.0 },
];

/// The crew member a seat plays (Dez, Mack, Roxy, Dez).
pub fn seat_member(seat: u32) -> usize {
    [0, 1, 2, 0][seat as usize % 4]
}

/// A round under way: what it is, where the score started and the stats it keeps.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// `round/<mode>/<seat>` or `moment/<id>`.
    pub scene: String,
    /// Cash when the round began: the score is what it earned since.
    pub start_money: i64,
    /// The car the round gave the player (not counted as taken).
    pub start_car: Option<EntityId>,
    pub stats: Stats,
    /// What the stats compare with, tick to tick.
    seen_car: Option<EntityId>,
    prev_stars: u8,
    prev_alive: bool,
    jumps_at_start: usize,
}

/// A round's stats (the result's, at most six).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Stats {
    pub jumps: u32,
    pub cars: u32,
    pub stars_escaped: u32,
    /// m/s.
    pub top_speed: f32,
    pub wasted: u32,
    pub busted: u32,
}

impl Session {
    /// A moment's session (`freeway/moment/<id>`): the mission decides it.
    pub fn for_moment(scene: String, start_money: i64) -> Session {
        Session { scene, start_money, prev_alive: true, ..Default::default() }
    }

    /// The scene's round, if it is one.
    pub fn scene(&self) -> Option<RoundScene> {
        RoundScene::parse(&self.scene)
    }

    pub fn moment(&self) -> Option<&'static MomentDef> {
        match self.scene() {
            Some(RoundScene::Moment { id }) => moment(&id),
            _ => None,
        }
    }

    /// Each tick: the stats from what changed.
    pub fn tick(&mut self, g: &Freeway, sim: &Sim) {
        if let Some(car) = g.drive.vehicle() {
            if self.seen_car != Some(car) && self.start_car != Some(car) {
                self.stats.cars += 1;
            }
            self.seen_car = Some(car);
            if let Some(body) = sim.state.entities.get(car).and_then(|e| e.body)
                && let Some(b) = sim.state.physics.bodies.get(body)
            {
                self.stats.top_speed = self.stats.top_speed.max(b.linvel().length());
            }
        }
        let alive = g.fate.alive();
        if self.prev_alive && !alive {
            match g.fate {
                crate::fate::Fate::Wasted { .. } => self.stats.wasted += 1,
                crate::fate::Fate::Busted { .. } => self.stats.busted += 1,
                crate::fate::Fate::Alive => {}
            }
        }
        let stars = g.heat.stars;
        if alive && self.prev_stars > 0 && stars == 0 {
            self.stats.stars_escaped += self.prev_stars as u32;
        }
        self.prev_stars = stars;
        self.prev_alive = alive;
        self.stats.jumps = (jumps(g) - self.jumps_at_start) as u32;
    }

    /// What the hub's round reports.
    pub fn view(&self, g: &Freeway, sim: &Sim) -> RoundView {
        let earned = g.money - self.start_money;
        let kind = if g.drive.vehicle().is_some() { "car" } else { "hero" };
        let me = g.drive.vehicle().or(sim.state.player);
        let mut looks: Vec<(String, EntityId)> = sim.state.player.map(|p| ("hero".to_string(), p)).into_iter().collect();
        if let Some(car) = g.drive.vehicle().or(self.start_car).filter(|c| sim.state.entities.get(*c).is_some()) {
            looks.push(("car".into(), car));
        }
        let s = &self.stats;
        let outcome = self.moment().and_then(|_| match <Freeway as pav_core::games::Game>::outcome(g) {
            pav_core::games::Outcome::Won => Some(true),
            pav_core::games::Outcome::Lost => Some(false),
            pav_core::games::Outcome::Playing => None,
        });
        RoundView {
            score: earned as f64,
            label: crate::tr!("session.label.cash", cash = earned),
            stats: vec![
                (crate::tr!("session.stat.cash"), earned as f64),
                (crate::tr!("session.stat.jumps"), s.jumps as f64),
                (crate::tr!("session.stat.cars"), s.cars as f64),
                (crate::tr!("session.stat.stars"), s.stars_escaped as f64),
                (crate::tr!("session.stat.top_speed"), (s.top_speed * 3.6).round() as f64),
                (crate::tr!("session.stat.wasted"), (s.wasted + s.busted) as f64),
            ],
            place: 0,
            ghost: me.map(|id| (kind.to_string(), id)),
            looks,
            outcome,
            holds: false,
        }
    }
}

/// Stunt jumps done (`jump:<id>` in the activities' record).
fn jumps(g: &Freeway) -> usize {
    g.activities.done.iter().filter(|d| d.starts_with("jump:")).count()
}

/// Starts a parallel or ghost round in a freshly built Paloma Bay: the seat's crook at the
/// round's start (the seed picks it, the same on every copy) with a car beside them, the time
/// at golden hour. Returns the session.
pub fn start_round(g: &mut Freeway, sim: &mut Sim, scene: &str, seat: u32) -> Session {
    g.load_member(seat_member(seat));
    // The seat's crook plays the whole round: each crook has a wallet of their own, so a switch
    // would bring another's cash in as if earned.
    g.crew.unlocked = false;
    // Everyone starts with empty pockets: the cash on the HUD is the round's score.
    g.money = 0;
    g.dress_player(sim);
    let start = start_for(sim.state.seed);
    if let Some(pid) = sim.state.player {
        sim.set_position(pid, Vec3::from(start.feet) + Vec3::Y * 0.9);
    }
    // (A heading from north, clockwise, is a yaw of 180° less it: north faces -Z.)
    let yaw = (180.0 - start.heading).to_radians();
    let car = crate::vehicles::spawn(sim, "okami_kaze", Vec3::from(start.car), yaw, Some(seat as usize % 3))
        .map_err(|e| log::warn!("round car: {e:#}"))
        .ok();
    Session {
        scene: scene.to_string(),
        start_money: g.money,
        start_car: car,
        prev_alive: true,
        jumps_at_start: jumps(g),
        ..Default::default()
    }
}

/// Where a round begins, from its seed.
fn start_for(seed: u64) -> &'static Start {
    &STARTS[(seed % STARTS.len() as u64) as usize]
}

/// The start's feet, flat (for building the world around it).
pub fn round_start(seed: u64) -> Vec2 {
    let s = start_for(seed);
    Vec2::new(s.feet[0], s.feet[2])
}
