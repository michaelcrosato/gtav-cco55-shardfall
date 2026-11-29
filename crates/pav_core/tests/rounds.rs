//! E15: a hook game's AI Hub round (Session Protocol v1), through the starter game. The round's
//! scenes (`<key>/round/<mode>/<seat>`, `<key>/moment/<id>`), the standing a game reports each
//! frame (`Game::round`), and the moments' fairness: the bot clears each inside its time on five
//! seeds, and doing nothing fails it.

use pav_core::games::{RoundScene, starter};
use pav_core::{InputFrame, Sim};

#[test]
fn round_scenes_read_and_write() {
    assert_eq!(RoundScene::parse("round/parallel/2"), Some(RoundScene::Round { mode: "parallel".into(), seat: 2 }));
    assert_eq!(RoundScene::parse("round/ghost"), Some(RoundScene::Round { mode: "ghost".into(), seat: 0 }));
    assert_eq!(RoundScene::parse("moment/three"), Some(RoundScene::Moment { id: "three".into() }));
    for rest in ["", "roam", "round", "round//1", "moment", "moment/a/b", "mission/m1"] {
        assert_eq!(RoundScene::parse(rest), None, "{rest}");
    }
    assert_eq!(RoundScene::Round { mode: "ghost".into(), seat: 3 }.scene("starter"), "starter/round/ghost/3");
    assert_eq!(RoundScene::Moment { id: "five".into() }.scene("freeway"), "freeway/moment/five");
}

#[test]
fn outside_a_round_a_game_reports_nothing() {
    let mut sim = Sim::new("starter", 1).unwrap();
    assert!(sim.play_round().is_none());
    assert!(sim.frame().round.is_none());
}

#[test]
fn a_parallel_round_scores_the_shards_and_shows_the_hero() {
    for seed in 1..=3 {
        let mut sim = Sim::new("starter/round/parallel/1", seed).unwrap();
        let v = sim.frame().round.expect("a round reports its standing");
        let hero = sim.state.player.unwrap();
        assert_eq!((v.score, v.label.as_str()), (0.0, "0 shards"));
        assert_eq!(v.ghost, Some(("hero".to_string(), hero)), "the hero is sent as the ghost");
        assert_eq!(v.looks, vec![("hero".to_string(), hero)], "others are drawn as a hero");
        assert_eq!(v.outcome, None, "parallel has no moment's outcome");
        let (outcome, ticks) = sim.run_bot(60 * 60);
        let v = sim.play_round().unwrap();
        assert_eq!(outcome, pav_core::games::Outcome::Won, "seed {seed}");
        assert!(v.score > 5.0, "five shards and a bonus for the speed: {} after {ticks} ticks", v.score);
        assert_eq!(v.label, "5 shards");
        assert_eq!(v.stats[0], ("Shards".to_string(), 5.0));
    }
}

#[test]
fn every_moment_is_cleared_by_the_bot_in_its_time_and_failed_by_doing_nothing() {
    for &(id, verb, seconds, goal) in starter::MOMENTS {
        assert!(verb == "collect" && (3..=60).contains(&seconds) && goal.len() <= 60, "{id}: a hub:moment the protocol takes");
        for seed in 1..=5 {
            let scene = format!("starter/moment/{id}");
            let mut sim = Sim::new(&scene, seed).unwrap();
            let mut cleared = None;
            for tick in 0..seconds as u64 * 60 {
                let input = sim.bot_input();
                sim.step(&input);
                if let Some(o) = sim.play_round().unwrap().outcome {
                    cleared = Some((o, tick));
                    break;
                }
            }
            assert!(matches!(cleared, Some((true, _))), "{id} seed {seed}: the bot clears it inside {seconds} s: {cleared:?}");
            let mut idle = Sim::new(&scene, seed).unwrap();
            for _ in 0..seconds as u64 * 60 {
                idle.step(&InputFrame::default());
            }
            let v = idle.play_round().unwrap();
            assert!(!v.outcome.unwrap_or(v.holds), "{id} seed {seed}: doing nothing fails it");
        }
    }
    assert!(Sim::new("starter/moment/nope", 1).is_err(), "an unknown moment is an error");
}
