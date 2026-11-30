# PROGRESS — Grand Theft Freeway-BX

The implementation tracker for [`PLAN.md`](PLAN.md). Update it as work lands: tick tasks, fill the
Definition of Done evidence, log decisions and open issues. Keep "Now" current — it is what a
resumed or compacted session reads first.

## Now
- **Codex on PR #5, and 52in1's new touch check (2026-11-30), at the owner's word:**
  - **Codex** found one real bug: a finger on the on-screen controller stayed held when the
    window lost focus. Focus loss now lets go of every finger (`beb7b7d`).
  - **52in1's new `hub-check --touch`** failed, the live build too. A tap on the first screen,
    the boot card, did nothing, where Enter moves on. A tap now moves on as a press does
    (`a406094`).
  - The build with both is on 52in1 (52in1 `7f81d1da`, deployed: Workers build `d92a5d11`, success, 04:31 UTC).
- **After the merge (2026-11-29, session 6, from 13:12 UTC), at the owner's word:**
  - **Codex's review of PR #3** found five bugs. All are real (Decisions):
    - Three are the game's and are fixed, each with a test that fails on the old code: the
      moments counted as story in completion (`2d44559`); a cash round's phone could start a
      story mission (`ae832d3`); ghosts on foot vanished while this player drove (`002a0ff`).
    - Two are in upstream's shared-world rounds, which this game never runs. They are written up
      to report upstream (`docs/gtf/ENGINE_ANALYSIS.md` §6b).
  - **Phones and tablets play the game** with an on-screen controller (`9b8a4c8`, `1d01906`;
    PLAN.md §5.8). On the owner's Galaxy S25 the page played only its attract loop.
  - **The new build is on 52in1** (52in1 `40dc02bf`, deployed: Workers build `940a0a3d`, success, 15:40 UTC): the page replaced in place, its nine
    languages carried over, the changed controls line translated ($0.09).
- **Phase (2026-11-29, session 6): `UPDATE_PLAN.md` done — U0-U6 complete**, rows A1-A12 below
  checked with evidence from this run. The engine is upstream Shardfall `d199a74` with our
  extensions (E1-E15); the game meets 52in1's standards and its package passes the hub's checks.
- **Delivered:**
  - `target/hub/Grand-Theft-Freeway-BX-package.zip` — the 52in1 package (the page with 52in1's
    head and three covers), from `scripts/gtf-hub-package.sh`; sent, not committed.
  - `dist/GrandTheftFreeway-BX.html` — the single-file browser build of the final code (the
    standalone page: no hub head), committed three times this run (Decisions).
- **Checks at the end** (A10 and the Log): 52in1's `hub-check.mjs` all 11 cases and its
  `--settings` run on the final page;
  the harness at 4 players; real two-player sessions; the checker (124 checks, no ✗ or !); the
  browser check at three sizes in the three test languages; fmt, WGSL, workspace and wasm clippy
  clean; every crate's tests; the moments and the story and activity bots on seeds 1-5.
- **On 52in1.com since 2026-11-29**, at the owner's word in this session: 52in1 `3ef2a077`
  ("Bring in Grand Theft Freeway-BX…"), imported with `pnpm ingest`, translated into the first
  nine languages with Sonnet 5.5 at medium ($8.56 for its 974 lines, $0.15 for its catalogue
  text), checked on the page as it is on the wall, deployed by Workers Builds (build `4d44ee4e`,
  success, 10:11 UTC).
- **Next, the owner's:** `pnpm strips:upload` in 52in1 for the covers' big frames (needs
  wrangler), whether the game joins a hand-picked shelf (`SPOTLIGHT`), and the offer upstream
  (`docs/gtf/ENGINE_ANALYSIS.md` §6b).
- **Open issues** (below): the page ships without `wasm-opt` (binaryen 108); the old list
  (junction boxes, chaotic bot chases, the death camera by walls, no heat haze, opaque canopies).
- **Branch / PR:** session 6 is in `main` as one squashed commit (PR #3, merged at the owner's
  word on 2026-11-29). Its 78 commits, whose hashes this file and the docs cite, stay on PR #3
  (`git fetch origin pull/3/head`; Decisions). The round after it (Codex's fixes and the touch
  controller) is in `main` too, squashed from PR #5 (merged at the owner's word on 2026-11-30).
  Its commits, whose hashes this file cites, stay on PR #5 (`git fetch origin pull/5/head`). So do
  the two phone fixes after it, squashed from PR #6 (merged at the owner's word on 2026-11-30;
  their commits on PR #6, `git fetch origin pull/6/head`). The next session starts from `main`.

## Milestones (PLAN.md §9 has the full task lists and acceptance criteria)
- [x] **M0 Bootstrap** — engine vendored; baseline tests; E1 registry, `pav_tools::cli`, `pav_app`
      lib split, `gtf_game` + `gtf_app`; `freeway` scene in every target; web boot check.
- [x] **M1 Platform** — E2 input v2, E3 hook v2, E4 presentation data, E5 `pav_ui` + headless HUD
      capture, E6 camera intent + draw list, E13 app shell, E8 part 1 (bank + loops), UI gallery,
      FPS readout.
- [x] **M2 City** — E14 world regions first (region provider, static meshes, speed-aware streaming,
      far LOD, unload policies); `pav_world` generator + graphs; city props/materials; E7 sky, time of
      day + weather, window kernel, CPU region culling, merged statics; district + dev district +
      views; `citymap`, `lanes`, `perf`.
- [x] **M3 Player and vehicles** — on-foot controller, camera modes, E9 vehicles v2 (pitch/roll
      freed with stabilization), enter/exit, carjack, damage, helicopter, vehicle audio, GPS ribbon,
      radio skeleton, `vehicle_feel` incl. slopes and jumps. *Acceptance:* `tests/vehicles.rs`
      (every archetype within its feel ranges incl. the 15% grade and the kicker jump; the
      helicopters fly); `tests/driving.rs` (get in, drive, get out; locked car and carjack;
      bail-out; helicopter climb; a car throws the person it hits) and the grenade/explosion
      test; filmstrips looked at — `out/m3/drive_filmstrip.png` (12 s of autopilot at golden
      hour, no jitter or clipping) and `out/m3/walk_filmstrip.png` (a sprint into a wall: the
      camera stayed inside the wall until the shoulder fix, now it keeps out); perf in budget.
- [x] **M4 Population** — traffic, pedestrians, population manager, LOD, buses, parked cars,
      ambience, soaks. *Acceptance:* `gtf soak mode=traffic seconds=600` seeds 1-2: ok (AI
      crashes 1 and 0, stuck 0, spawn/despawn in view 0, NaN 0, fell 0); `mode=peds
      seconds=600`: ok; `tests/traffic.rs` (two minutes obeying the lights, pull-over for a
      siren, buses at their stops), `tests/peds.rs` (crossings on the walk light, replay);
      `gtf perf view=all` within budget with the population; streets looked at
      (`out/m5/downtown_lod.png`, `out/m4/peds_sheet*.png`, the drive filmstrip).
- [x] **M5 Combat and heat** — weapons, cover, vitals, enemy AI, wanted system, police AI, air unit,
      busted/wasted. *Acceptance:* `tests/combat.rs` (7) and `tests/enemies.rs` (4); `tests/heat.rs`
      (witnesses phone it in, police arrive unseen and arrest, Wasted at the hospital, the
      respray and the car swap, the evasion bot escapes 3★ within 180 s on at least 3 of seeds
      1-5 — rates in Decisions); police never spawned in view in any roam soak (counter 0);
      3★ night captures looked at — `out/m5/night3_sheet.png`, `night3_012s.png` and
      `night3_030s.png` show the searchlight's pool on the street and the vision cones on the
      radar.
- [x] **M6 Structure** — mission DSL + runtime + bots, protagonists + switching + abilities, phone,
      economy and shops, save/load. *Acceptance:* `tests/missions.rs` — the bot finishes both
      test missions on seeds 1-3 (`dev_test` drives: goto, enter_vehicle, drive_to, follow,
      race, escape, lose_heat, deliver; `dev_test2` on foot and story: kill, collect,
      photograph, interact, stealth, holdup, chase, choose, branch, survive, switch, parallel,
      defend) and the loud way; every step kind used; fail → retry → skip after three fails;
      quit; pass pays, texts and autosaves; markers start missions; replay from the pause menu;
      the validator reports file:line. `tests/protagonists.rs` (switching keeps each one's
      cash, weapons and place; the wheel and the sky-cam; abilities slow time, change damage,
      drain), `tests/phone.rs` (tiles, the map waypoint, the camera catches who is centred),
      `tests/economy.rs` (gun store, snacks, customs, a save round trip into a fresh game,
      Continue loads the newest, the safehouse bed). Release `gtf`: `play bot=true` passes
      `dev_test2` in 218.7 s of game time (gold). Captures looked at (`out/m6/`): phone home and
      camera, the switch wheel, the sky-cam over the district, Mack landed, Deadeye's grade
      (`deadeye_compare.png`), the intro card, objective and subtitle, MISSION FAILED and its
      card, MISSION PASSED, the results screen, the gun store. Fixed after looking: the HUD,
      tips and play prompts now give way to any card or menu (the minimap showed through the
      shop's price box), the camera app shows its buttons as prompts (its row printed raw
      glyph markup), the ability grade was too faint, the fail card lost "failed" once the
      banner faded, the results printed ✓/✗ in a font without them, `dev_test2` started behind a
      parked SUV.
- [x] **M7 Content** — final district, landmarks, interiors, all vehicles and props, missions m1–m3,
      s1–s3, h0, h1 (Loud + Smart), activities, radio stations, completion. *Acceptance
      (2026-10-25, release, the merged tree at `bd2b6db`):*
      - **Story:** the bots win every story mission on seeds 1-3, first time (ignored
        `story_*` in `tests/missions.rs`: m1, m2, m3, s1, s2 quiet and loud, s3, h0, h1 Loud and
        Smart; 27 of 27 runs, no retries).
      - **Activities:** the race and both hold-ups (`activity_*`, 9 of 9), vigilante, the Purse
        Snatcher and Getaway Needed (`tests/activities_street.rs`, 9 of 9). Every stunt jump is
        landed from its run-up on three seeds and the fifteen Lost Shields are taken
        (`tests/activities.rs`, default suite).
      - **Content and captures:** `tests/content.rs` validates every file and name. Every
        landmark was captured at its best hour and looked at (`out/landmarks/`, 24 views).
      - **Completion from play:** `tests/completion.rs` (ignored) has the bots play the whole
        game in one free-roam game: every mission, activity, jump and shield, to 98.0% (story,
        activities and shields done; 8 of 10 golds). 100% with gold everywhere is checked in
        `activities.rs`. This test found two bugs in missions started away from their scene
        (fixed in `bd2b6db`).
      - **Checks (release, at `bd2b6db`):** every workspace crate's tests pass (pav_core 313,
        gtf_game 147 with 25 long ones ignored, pav_view 47, pav_tools with the rest 202; run
        crate by crate to fit the disk, Log), and wasm clippy is clean.
- [x] **M8 Frontend and attract** — title, menus, settings, About, loading cards, attract director,
      touch = attract only. *Acceptance (2026-10-25):*
      - **Tests:** `tests/frontend.rs` (16: boot → title → menu → loading card → free roam,
        settings applied, About's pages, the pause tabs, save and restart, pointer focus) and
        `tests/attract.rs` (8: idle starts it, any device's input ends it, touch screens never
        leave it and show only the gear, each vignette sets up and plays, a new vignette starts
        from an empty world, the card's prompt without the FPS readout).
      - **Attract soak** (release `gtf soak mode=attract seconds=1800`, 30 minutes each): seeds
        1 and 2 clean — no stall, nothing fell through the world, no NaN, every vignette played
        6-7 times (48 and 46 plays), the entities per complete loop flat (seed 1: 561-583, seed
        2: 570-593) and the memory flat from the second loop (252-260 MiB), 0.78-0.81 ms a tick
        (`out/soak/attract_s1.json`, `attract_s2.json`). Lost chases end the pursuit vignette
        (the protagonist out of the car, or boxed in by the police for 6 s) instead of counting
        as stalls.
      - **Browser checks** (`scripts/web-check.mjs` on `dist/GrandTheftFreeway-BX.html?perf=1`,
        headless Chromium on SwiftShader at 0.1-0.3 frames a second): **desktop** — boot, the title
        at 175 s, the attract loop after its idle at 686 s (the dock fight), Space back to the
        title at 825 s; **mobile** (844×390, touch) — the attract loop straight from boot at
        179 s, taps leave it playing (`attract: a touch; the loop plays on`), the gear opens its
        overlay (sound, graphics, the frame-rate readout off, About, close) at 382 s; no panic,
        never the main menu (`out/m8/web_desktop.txt`, `web_mobile.txt`, the screenshots looked
        at). The perf line is logged throughout; the browser's sim time is measured in M10's
        final run with nothing else running.
      - **Captures with the HUD**, every frontend screen looked at (`out/m8/front/`: boot,
        title, main menu, the five settings pages, About's five pages, the four intro cards,
        play, the pause tabs, a loading card; `out/m8/attract/`: each vignette twice, the cut,
        the touch gear, its overlay and About). Fixed after looking: the main menu was never
        drawn, settings labels cut off, a "→" in a font without it, the title's bare slope,
        cine shots inside walls, the stunt banner carried into the next vignette, the switch
        vignette standing off-road, "DEMO" shown as a hint.
- [x] **M9 Polish** — art, animation, audio mix, UX against the 10-foot rules, accessibility,
      performance, bug bash. *Acceptance (2026-10-25):* every D-item but D14-D15 is true, with
      the evidence in the DoD table (the analysis table of D16 is in `ENGINE_ANALYSIS.md` §7).
      - **The passes** (Remaining work → M9 has each with its evidence): the gameplay gaps, the
        audio mix in six scenes (`out/m9/audio/`), the art pass at every time of day and in
        every weather (`out/m9/art/`), the vehicle effects (`out/m9/vfx/`), the performance
        pass with margin (`out/m9/perf/`: every view builds a frame in at most 2.15 ms, budget
        4, and ticks in at most 2.33 ms, budget 3).
      - **Animation:** the heavy hook (the fists' `Melee_Hook` clip) and the bat's swing, the
        vault (a running jump into the ledge grab), the scenario points' sitting, eating and
        watching clips by who sits there, on top of M3's enter and exit and M5's aim and cover
        poses (`tests/combat.rs`, `tests/player.rs`; the captures in `out/m10/ui/` and
        `out/m9/art/`).
      - **UX at ten feet:** every §5.9 screen captured with the HUD and looked at
        (`out/m10/ui/`: the gallery's ten pages, the HUD on foot and driving, the phone, the
        weapon, switch and radio wheels, the gun store, wanted, WASTED, BUSTED, MISSION PASSED
        with the results, the stunt bonus and its camera, the planning board; `out/m8/front/`:
        the frontend). The accessibility settings are each read by the game or the host
        (`tests/frontend.rs`); first-time tips cover the actions.
      - **Bug bash:** two rounds on five seeds; after the fixes every mission and activity bot
        wins on seeds 1-5 (Remaining work → M9).
- [x] **M10 Release** — builds (native, Windows `.exe`, `dist/GrandTheftFreeway-BX.html`), docs,
      final verification, delivery. *Done (2026-10-25):*
      - **Builds:** the native game and `gtf` (release); the single-file HTML, 14,187,564 bytes
        with the Source Information block in its header comment and its description meta
        (committed once); the Windows `.exe` zipped (27.5 MB).
      - **Checks on the builds:**
        - The browser build in headless Chromium on SwiftShader (`out/final/web_*`):
          - desktop: boot, the title, attract after its idle, a key back to the title;
          - phone: attract from boot, taps keep it playing, the gear opens its overlay;
          - the sim's time in the busiest view: 2.58 ms a tick on average, 4.49 at worst
            (budget 8).
        - The Windows build under Wine with lavapipe (`out/final/wine/`): boots in 9.1 s on
          Vulkan, the title, then the attract loop after 10 s idle (the dock fight at 60 s, the
          switch's sky-cam at 150 s).
      - **Final verification** (`out/final/`): every D1-D13 and D16 command green, with fresh
        captures (the night heat, the Proving Grounds' twelve stations). The numbers are in the
        DoD table.
      - **Docs:** `README.md`, `docs/gtf/ENGINE_ANALYSIS.md`, `docs/gtf/HANDOFF.md`,
        `HANDOFF.md` for the end state, and this file.
      - **Delivery:** the PR description, the files sent, the final report (D15).

## Remaining work (gap inventory, 2026-10-24)
Two read-only audits of the code against PLAN §2, §5, §7.8 and §9 found these gaps; their main
claims were spot-checked. Tick items as they land and move the evidence to the milestone entries
and the DoD table. PLAN stays the source of truth: this list says what is missing, not the design.

- [x] **First:** fix the D1 wasm-clippy lints in one `engine:` commit (`1dfb757`, 2026-10-24:
      `cargo clippy -p pav_app -p gtf_app --target wasm32-unknown-unknown -- -D warnings` clean).

**M7 content** (in PLAN §2's order of value: the heist path first)
- [x] **Missions** (2026-10-24). The story missions are written in the DSL, validated, and
      added to `FILES`: `m1_repo_man`, `m2_midlife`, `m3_overdrive`, `s1_rush_hour`,
      `s2_heavy_metal` (quiet or loud), `s3_test_drive`, `h0_board` (the board, the cut) and
      `h1_freeway_job`.
      - **h1 Loud:** Roxy blocks Route 404 with the City Works truck, Mack breaches the Ironclad
        truck and fights off the guards, the bags, two SWAT waves at 4★, then Dez takes the
        Okami Kaze off the Harbor Spur's broken end onto the harbor road and loses the police.
      - **h1 Smart:** the fake roadwork, Dez tails the truck to the harbor warehouse, Mack swaps
        the cargo and drives out in a City Works truck at ≤ 1★.
      - **New for missions:** a `jump` step, `deck:` anchors, the `pay` and `armor` actions,
        vehicle spawn health, actors that wait for their ground, `mission story <flag>`, and
        `play seeds=N cmd=`.
      - **Evidence:** release `gtf`, `play bot=true seeds=3` (`cmd="mission story smart"` for
        Smart, `cmd="mission choose loud"` for s2 loud): 3/3 on every one. Game seconds per
        run: m1 113-115, m2 85-109, m3 236-277, s1 242-294, s2 89-117, s3 192-229, h0 21,
        h1 Loud 111-244, h1 Smart 160-163. The ignored `story_*` tests in `tests/missions.rs`
        repeat these. Captures looked at in `out/s4/`: the spur's end from above and the
        broken ramp, Mack's loot and truck, m2's crash, s3's window.
- [x] **Landmarks** (2026-10-24, the landmarks helper, merged at `2451340`).
      - **The engine kit:** landmarks are built from parts (`pav_world/src/parts.rs`; documented
        in `docs/REFERENCE.md` under "Urban kit").
      - **21 landmarks:**
        - civic and services: the bank tower, City Hall, SPPD Central, St. Brigid's with the
          Skylark on its helipad, the parking garage, the impound lot;
        - shops and food: Bang Bang Bros., Paloma Customs, Gas-N-Grab, the Grind House, the
          Freeway Diner, Luxe Motors with breakable glass;
        - industry and harbor: the Ironclad depot, the City Works yard, the harbor warehouse,
          the MV Pacific Star;
        - the pier: its neon arcade, food stalls and the turning Big Wheel;
        - the homes: Dez's, Mack's and Roxy's.
      - **Dressing:** 49 shop names on Sunset Row's sign bands (about a third in neon), and lots
        filled with their vehicles.
      - **Evidence:** `pav_world/tests/paloma.rs` (the landmarks keep their places), `gtf_game`
        tests (the landmarks at play; a car climbs the garage ramp; the armoured truck drives
        into the warehouse; a car keeps its speed through Luxe's glass). The helper's captures:
        `luxe_showroom`, `pier_night`, `wheel_diff`, `bank_tower`, and 11 on-foot interiors with
        the HUD. Perf: every view at or under 3.60 ms.
- [x] **Interiors** (2026-10-24, same merge): the gun store (counter, nine gun racks), the
      Paloma Customs bay with its lift, Gas-N-Grab, the Grind House, the Freeway Diner, the
      three homes with their beds (saves happen at the bed), the warehouse, Luxe's showroom and
      the arcade. Shops open at their counter. Rooms are `Walk::Indoor` tiles: people can be put
      and walk there, crowds don't spawn there.
- [x] **Bodies and looks** (2026-10-25, the looks helper: `dc0ea9b` engine, `78b1b3f` content,
      `14730f2` game).
      - **Helicopters:** `pav_view` draws a helicopter's body prop as it does a car's; its
        `rotor` group turns about the mast and `tail_rotor` 1.7 times as fast, `beacon*` parts
        blink, `nav*` glow and `siren_*` flash when crewed. Two bodies in `LIB/gtf_vehicles`:
        `skylark_news` (white and blue, three blades, a camera ball) and `sppd_air` (dark with a
        white band, four blades, the searchlight on the body, red and blue lamps).
      - **People:** `PuppetDef` gained hair (eight styles and a colour), beards (four),
        headwear (ballcap, beanie, hardhat, helmet, tactical helmet, hood), sunglasses, a
        backpack or shoulder bag, a badge, a vest and a tie, and `neck` (a smaller head on a
        longer neck). `gtf_game::looks` builds everyone on peds.toml's `[body]` and dresses them
        from a `wear` table per kind: the nine archetypes, officers on foot, the enemy sides,
        street crooks and robbers, and the crew (Dez's cap and goatee, Mack's grey stubble and
        sunglasses, Roxy's pink ponytail).
      - **Evidence:** pav_core, pav_view and gtf_game tests (the body's height, dressing
        chances, a dressing that draws nothing from the main random stream, the rotor parts
        turning, a crewed helicopter's beacon and sirens); captures looked at (the helper's
        and mine): `out/looks/` in its worktree, the Skylark on St. Brigid's pad and in flight,
        the air unit by day and at night at 4★, a mixed crowd of the crew, officers, SWAT and
        pedestrians, sheets of every archetype and side. New tools: `photo` (a held camera)
        and `lineup <who>`.
- [x] **Activities** (2026-10-24/25, `content/freeway/activities.toml`, `activities/`).
      - **The Pretzel Run** (`act_pretzel_run`): three laps round east Paloma Bay against three
        racers, a bet through `choose` costs; the race DSL drives racers gate to gate
        (`Agent.through`) with a rubber band and shows the lap and the place.
      - **Five stunt jumps** (the Ditch, the Freeway Gap, the Pier Ramp, the Hills, the Harbor
        Container Ramp): through the gate fast enough, slow motion and a stunt camera in the
        air, the bonus for landing inside the zone; the container yard is district `[[prop]]`s.
      - **Two hold-ups** (`act_holdup_gas`, `act_holdup_grind`): aim at the clerk, a seeded
        `loot`, out to the Kaze at the door, lose a capped two stars.
      - **Vigilante:** five levels from a police car (D-pad right / E, or the Jobs app); see
        Decisions for its rules.
      - **Random events:** the Purse Snatcher and Getaway Needed, outside missions, on a
        cooldown, where they fit.
      - **Fifteen Lost Shields** with trivia cards; all fifteen pay $10,000 and leave a gold
        Okami Kaze outside Dez's place.
      - **Evidence (release `gtf`, seeds 1-3 unless noted):** race 3/3, gas 3/3, grind 3/3
        (`play bot=true seeds=3`; `activity_*` tests); jumps 15/15
        (`every_stunt_jump_is_landed_from_its_runup_on_three_seeds`); vigilante seeds 1-8 7/8
        (6 ran out level 3's clock); the Purse Snatcher 6/6 and Getaway Needed 6/6 (seeds 1-6;
        `tests/activities_street.rs`); shields
        (`every_lost_shield_is_taken_by_walking_up_to_it_and_all_fifteen_pay`). Captures looked
        at: the stunt camera over each jump, the race's lap/place HUD, the vigilante HUD and
        the stuck moments the bot was fixed from (`out/act/`).
- [x] **Radio** (2026-10-24). Five genres with their own kits and feel
      (`pav_audio/src/music/`: synthwave, boom-bap, surf, cumbia, smooth jazz), song sections
      and a per-station ident; SPNN 1040 AM runs a program from `radio.toml` [talk.spnn]
      (sounder, 30 headlines as subtitles, 9 ads over jingles, call-ins, weather, traffic
      reports that name where the player's chase or search is); DJ cards between songs (the
      radio card); scanner chatter at 2★+ (squelch, a `voice.radio` babble loop, a subtitle
      with a code, a unit and the place); formant babble voices (`pav_audio/src/voice.rs`).
      Evidence: `cargo test -p pav_audio` (tempo of 10 songs exact from the onsets'
      autocorrelation; swing boom-bap 2.00, smooth 1.67, synthwave 1.00; choruses within
      0.5 dB; talk's beat strength 0.13 against a song's 0.36), `cargo test -p gtf_game --test
      radio` (6), captures `out/radio/*.wav` with `radio seek` (in-band tempo 107/92/161/95/73
      BPM as the songs; centroids 1272/819/2065/639/1045 Hz; SPNN 83% speech band, 4.8
      syllables/s; no clipping).
- [x] **Completion and stats** (2026-10-24/25). Completion is 50% story, 30% activities, 10%
      Lost Shields and 10% gold medals (PLAN's shares); activities and shields are saved. STATS
      shows a completion card (with the four bars) and an activities card (done of 26: the
      shields, the jumps, the street jobs, the random events) beside the crew. Test:
      `completion_reaches_100_with_everything_done`. Capture looked at:
      `out/act/stats_tab.png` (the activities card's title was cut off and two of its six lines
      never showed; fixed to four lines and a done/total title).
- [x] **Checks** (2026-10-25). The PLAN §7.8 suites that were missing (`c2f3fa5`):
      `content.rs` (5: every file loads and validates; every prop, material, clip, sound cue,
      spot and landmark named exists), `district.rs` (4: the same city whatever the seed, one
      walking network, no building on a road, every landmark's door on the network), `player.rs`
      (4: walk, run, sprint until the stamina is spent; jump; crouch; swim), `save.rs` (3: a
      round trip into a fresh game, a save from before activities, a refused newer or broken
      one), `replay.rs` (2: two minutes of roam with heat and traffic replay exactly; a snapshot
      mid-chase plays on exactly) and `ui.rs` (5: the HUD on foot, with money and stars and in
      a car; the pause menu's five tabs; the wheels; the phone; the banners; each state's UI
      model written as JSON). Every landmark captured at its best hour and looked at
      (`out/landmarks/`, 24 views: the bank tower, City Hall, SPPD Central, the hospital roof,
      the garage, the impound lot, Bang Bang Bros., Paloma Customs, Gas-N-Grab, the Grind House,
      the diner, Luxe Motors, the Ironclad depot, the City Works yard, the harbor warehouse, the
      freighter, the pier at night, Sunset Row's neon, the three homes, the hills both ways and
      the freeway). Fixed after looking: traffic-light lenses glowed when unlit; the avenue's
      quay end let cars into the sea (a view of it now, `quay_dead_end`). Art notes for M9 are
      in Open issues.

**M8 frontend and attract** (done 2026-10-25; the milestone entry has the evidence)
- [x] **Screens** (`dad4cd7`): the title is a live shot from the Mirador Hills at golden hour;
      New Game plays an intro card per protagonist and one of the three (the painterly look),
      then a loading card (halftone) over the still world; Pause → Game has Save (near the bed,
      no mission, no stars) and Restart checkpoint; the Map has its filters and snaps to the
      player; Brief has the mission log and the texts.
- [x] **Settings** (`5185f23`, `dad4cd7`): five pages — AUDIO (master, music, effects, dialogue,
      the default station), DISPLAY (fullscreen, quality Low-Ultra, render scale, dynamic
      resolution, v-sync, brightness, the FPS readout), HUD (scale, safe area), CONTROLS (aim
      assist strength, X and Y sensitivity, invert Y, sprint hold or toggle, vibration, button
      glyphs), ACCESSIBILITY (subtitles and their size, colourblind blips, reduce camera shake,
      high contrast, weapon-wheel slow motion, camera recentring); each is read by the game or
      the host (`tests/frontend.rs`).
- [x] **About and credits** (`dad4cd7`, M9): five pages with the full §1 Source Information
      block, the fonts' and the motion libraries' credits (Quaternius, Mesh2Motion, 100STYLE,
      CMU); the wording no longer says every asset is generated.
- [x] **The attract director** (`725c06c`, `dad4cd7`, M9): seven vignettes in `attract.toml`
      shuffled each loop, a cut through black with a caption card, the logo, caption and
      prompt, exit at once on any device's input (typed tool commands excepted), stall
      handling and lost chases, a population reset per vignette, `freeway/attract`,
      `tests/attract.rs`, `gtf soak mode=attract`.
- [x] **Touch:** attract only; the gear button and its overlay (About, sound, graphics, the FPS
      readout); no HUD, captions or touch controls; the browser checks (desktop and mobile).

**M9 polish**
- [x] **Gameplay** (2026-10-25; tests in `combat.rs`, `player.rs`, `traffic.rs`, `driving.rs`,
      `protagonists.rs`, `combat`'s unit tests; Decisions → M9): rounds burst tyres and break
      lamps; traffic lights up after dark; vault (running at a low wall) and fall damage; the
      bat in the fists' slot and a heavy hook on a held ○; near-miss swerves and angry drivers
      getting out (calm free roam); scenario points as data (benches, stalls, umbrellas, the
      net, tables); the siren's yelp; the sky-cam at 300 m in 3 s with its grid; first-time
      tips; the helicopter's and the police car's control help; "Lose the cops." while wanted.
- [x] **Audio** (2026-10-25): reverb by place (`AudioScene.reverb`: indoors, under decks, the
      Ditch, downtown); the siren's yelp. The mix checked with `audio_capture` in six scenes
      (`out/m9/audio/`): on foot peak 0.11, driving with the radio 0.31, the 3★ chase (sirens,
      the helicopter, crashes, the radio) 0.63, SMG fire with screams 0.26, a stormy night
      (rain, thunder) 0.25, the pause menu 0.035 — no clipping, the loudest scene 4 dB under
      full scale.
- [x] **Visuals** (2026-10-25): camera shake (honouring `reduce_shake`), rain splashes,
      brighter neon, darker palm fronds, worn crosswalk paint, traffic headlights; exhaust, dust
      trails, rim sparks and water splashes (`out/m9/vfx/`). The art pass: four views at dawn,
      noon, golden hour, dusk and night plus rain, storm, fog, haze and overcast, About, the
      attract card and a rainy night in roam, all looked at (`out/m9/art/`, contact sheets
      `sheet_*.png`). Fixed after looking: the noon sun was 1.5 and bleached the beach's sand
      white (now 1.35); the dust first matched the sand (a darker, rising `trail` preset).
- [x] **Performance** (2026-10-25): the browser's `?perf=1` line, the quality presets
      (Auto, Low-Ultra) with population scaling, dynamic resolution, Low on software adapters,
      and `gtf perf`'s shadowed lights, particles and entities. Culling unseen vehicles and
      people took downtown's frame build from 5.26 ms to 1.7 ms: every view now builds a frame
      in at most 2.15 ms (budget 4) and ticks in at most 2.33 ms (budget 3) (`out/m9/perf/`).
- [x] **Bug bash** (2026-10-25, release; Decisions → M9). Every mission and activity bot ran on
      five seeds (`GTF_SEEDS=5`).
      - **Round 1** (`out/m9/bash/`) found three failures: h1 Smart seed 1 (a retry left the
        mission's van in the truck's road), h1 Loud seed 2 (a one-star patrol car tailed the
        getaway for 300 s) and the Pretzel Run seed 2 (lost the race, then its retry never
        finished; with the retry fix the same run's retry wins). It also found a traffic car
        wedged at the Ditch's turning circle in the seed 1 traffic soak.
      - **Round 2, after the fixes** (`out/m9/bash2/`):
        - every story mission and activity suite (12 of 12) wins on seeds 1-5;
        - the street activities (vigilante, the Purse Snatcher, Getaway Needed) 3 of 3;
        - every stunt jump landed from its run-up.
      - **Soaks** on the fixed traffic (`out/m9/bash/`, `out/m9/stuck/`): traffic seeds 1-2,
        peds seed 1 and roam seeds 1-3 pass with no stuck car.
      - **Edge cases**, each a test in the default suites:
        - water: `deep_water_is_swum_in`, `a_car_that_goes_under_lets_the_player_out_to_swim_and_climb_out`;
        - falling: `a_long_fall_hurts_and_a_short_one_does_not`;
        - interiors: `landmarks.rs` (5);
        - switching mid-chase is refused: `the_wheel_will_not_switch_mid_chase`;
        - saving during heat is refused: `the_safehouse_saves_into_a_slot`.

**M10 release**
- [x] **Builds** (2026-10-25): `scripts/build-windows.sh` zips the `.exe` with a read-me and
      the fonts' licences; the single-file HTML carries the Source Information block in its
      header comment and `<meta name="description">` (`2164b80`); both built from the final tree
      (D1) and committed or sent (D15).
- [x] **Docs** (2026-10-25): `docs/gtf/ENGINE_ANALYSIS.md` (with the D16 systems table),
      `docs/gtf/HANDOFF.md`, the final `README.md`, the game's entry in `docs/FEEDBACK.md` →
      Games, and engine docs for every extension (`docs/REFERENCE.md`; D14).
- [x] **D16** (2026-10-25): combat/weapons and audio/radio stations added; every sign in two
      lines with a working command; all twelve stations captured (`out/d16/`).
- [x] **Delivery** (2026-10-25): the final verification of D1-D13 and D16 with fresh captures
      (`out/final/`), the PR description, the HTML and the zipped `.exe` sent, the final report
      (D15).

## Definition of Done evidence (PLAN.md §2)
| Item | Status | Evidence (test, command + result, capture looked at, artifact) |
|---|---|---|
| D1 Builds and checks | ✔ | 2026-10-25, M10's final run (release, `out/final/exits.txt`; every step exit 0): `cargo fmt --all --check`, `scripts/check-wgsl.sh`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo clippy -p pav_app -p gtf_app --target wasm32-unknown-unknown -- -D warnings` clean. Every workspace crate's tests, crate by crate (`cargo test --workspace` duplicates every artifact past the disk allowance; each suite's binary is removed after its run): **737 passed, 0 failed**, 30 ignored — pav_core 313, pav_world 13, pav_ui 18, pav_view 48, pav_render 5, pav_audio 22, pav_app 25, pav_tools 119, gtf_game 174 (its 26 long bot suites run in the bug bash on five seeds). Builds from the tree: `cargo build --release --locked -p gtf_app` (the game and `gtf`); `scripts/build-gtf-web.sh` → `dist/GrandTheftFreeway-BX.html`, 14,187,564 bytes (wasm 36.0 MB, 10.5 MB gzipped; 2 min 57 s after engine changes, 49 s incremental); `scripts/build-windows.sh` → `GrandTheftFreeway-BX.exe` 87.7 MB, zipped to `dist/GrandTheftFreeway-BX-windows.zip` 27,522,262 bytes (54 s incremental), which boots under Wine (D15) |
| D2 The district | ✔ | Paloma Bay generated from `content/freeway/district.toml` (`pav_world`): downtown, Sunset Row, Los Mirados, Mirador Hills with the PALOMA sign and the Lookout, Palisade Beach and the pier with the Big Wheel, The Flats and the Ditch, Harbor Gate, Route 404 with the Pretzel and the broken ramp; 21 parts-built landmarks with interiors (`2451340`). Final run: `tests/district.rs` (the same city whatever the seed, one walking network, no building on a road, every door on the network), `tests/streaming.rs` (`the_city_streams_without_holes_at_40_mps`), `tests/landmarks.rs` (5), `pav_world` tests (`paloma.rs`). Captures looked at: every landmark at its best hour (`out/landmarks/`, 24), four views at dawn, noon, golden hour, dusk and night and in clear, hazy, overcast, rain, storm and fog (`out/m9/art/`), the Proving Grounds (`out/final/d16/`) |
| D3 Player | ✔ | Final run: `tests/player.rs` (6: walk, run, sprint on stamina; jump; crouch; swim; vault; falls that hurt and kill), `tests/combat.rs` (11: a pistol drops someone and reloads, the fists' combo, the heavy hook, the bat, aim assist, cover slides along the wall, a grenade, a drive-by, the gun in hand, the crosshair), `tests/driving.rs` (8: in, drive, out; a locked car broken into and a driver pulled out; bailing out at speed; the siren's wail, yelp, off; the helicopter; a struck person thrown; a sunk car swum out of; exhaust, dust and rim sparks), `tests/vehicles.rs` (every archetype loads and meets its feel targets, the helicopters fly), `pav_core/tests/vehicles_v2.rs` (pitch and roll, damage, smoke, fire, the explosion), combat's unit tests (a round finds a tyre or a lamp), `tests/protagonists.rs` (each one's cash, weapons and place kept; the wheel and the sky-cam; no switch mid-chase; Slipstream, Deadeye and Overdrive). Captures: the HUD on foot and driving, the wheels (`out/m10/ui/`), the vehicle effects (`out/m9/vfx/`) |
| D4 Living city | ✔ | Final run: `tests/traffic.rs` (5: two minutes obeying the lights, pulling over for a siren, a driver the player hits gets out, near misses, buses at their stops), `tests/peds.rs` (sidewalks and crosswalks on the walk light; the crowd replays exactly), the struck person thrown (`driving.rs`), scenario points (benches, stalls, umbrellas, the net, tables). Soaks (`out/final/soak_*.json`, all `ok`): traffic 600 s on seeds 1 and 2 — stuck 0, AI crashes 1 and 0, spawn/despawn in view 0, NaN 0, nothing fell; peds 600 s; roam 900 s seed 1 — stuck 0, wedged cars rescued 9, police spawned in view 0. The bug bash's roam soaks on seeds 1-3 too (`out/m9/bash/`) |
| D5 Heat | ✔ | Final run: `tests/heat.rs` (5: witnesses phone it in; police arrive from out of view and arrest a player who stands still; Wasted at the hospital; the respray and the car swap; the evasion bot escapes 3★, 3 of its first 5 chases). Police never spawned in view in any soak (0). The 3★ escape rates (rolling 3/8, standing 7/8) and the 1★ patrol pace (4/4, Decisions → M9). A 4★ chase on seed 1 met a roadblock 133 m ahead with a spike strip 25 s in (a scratch run). Night captures looked at (`out/final/heat/`): 3★ with the units on the radar and the dispatcher's lines ("Air-1 over outside Bang Bang Bros., searchlight up"), the search state with the first-time tip about the flashing search area, the helicopter's light overhead, tracers, WASTED and the hospital bill; the radar's cones and search circle (`out/m10/ui/gallery_00_hud.png`); BUSTED (`out/m10/ui/sheet_fix.png`) |
| D6 Missions and activities | ✔ | M6: the mission system end to end (`tests/missions.rs`, `docs/gtf/MISSIONS.md`). 2026-10-24: the eight story missions with the heist both ways; the bot wins each on seeds 1-3 (`play bot=true seeds=3`; ignored `story_*` tests). 2026-10-25: every activity (race, 5 jumps, 2 hold-ups, vigilante, 2 random events, 15 Lost Shields), each won by the bot on seeds 1-3 (`activity_*`, `activities.rs`, `activities_street.rs`); completion and STATS cards. Economy and saves from M6 (`tests/save.rs`: a round trip, an old save, a refused newer or broken one). M7 acceptance at `bd2b6db`: 27/27 story runs, 9/9 activity missions, 9/9 street activities, all first time; the whole game by the bots to 98.0% completion (`tests/completion.rs`). M9's bug bash (release, `GTF_SEEDS=5`): after its fixes every story mission and activity wins on seeds 1-5, the street activities and every jump too (`out/m9/bash2/`); the final run's default suites pass (`missions.rs` 10, `activities.rs`, `economy.rs`, `save.rs`, `completion.rs`) |
| D7 UI | ✔ | 10-foot and controller-first (§5.9). Every screen captured with the HUD and looked at: `out/m10/ui/` (the gallery's ten pages — HUD with radar, route, cones and search circle, title, settings, stats, map, brief, results, weapon wheel, phone, banners — and live: the HUD on foot and driving, the phone, the weapon, switch and radio wheels, the gun store, wanted, WASTED, BUSTED, MISSION PASSED with its results, the stunt bonus, the planning board) and `out/m8/front/` (the frontend). PlayStation glyphs by default, Xbox and keyboard glyphs by the last device (the browser captures show keyboard glyphs: `out/final/web_perf/`); the pointer drives the same focus (`frontend.rs`). Tests: `tests/ui.rs` (5: the HUD on foot, with money and stars, in a car; the pause menu's five tabs; the wheels; the phone; the banners), `tests/frontend.rs` (16) |
| D8 Frontend | ✔ | 2026-10-25 (M8): boot splash → title (a live shot of the Mirador Hills) → main menu (Continue, New Game, Free Roam, Settings, About, Quit) → intro and loading cards (painterly and halftone looks); settings on five pages (audio, display and quality, HUD, controls, accessibility), each read by the game or the host; About on five pages with the §1 Source Information block and the fonts' and motion libraries' credits. `tests/frontend.rs` (16); every screen captured with the HUD and looked at (`out/m8/front/`). Final run: `frontend.rs` (16) passes; the browser's desktop flow boots to the title and back from attract to it (`out/final/web_desktop/`) |
| D9 Attract mode | ✔ | 2026-10-25 (M8): 10 s without input on the title or a menu page starts the loop; the seven §5.8 vignettes (`attract.toml`: golden cruise with the radio, the 3★ pursuit with the SPPD helicopter, the dock gunfight in cover, the switch, big air, city life, the job's getaway), shuffled per loop, cut through black with a caption card; any device's input returns to the title at once; touch screens play it only, with the gear the only thing over the world. `tests/attract.rs` (8); 30-minute soaks on seeds 1 and 2 with no stall, fall or NaN and flat entities and memory (`out/soak/attract_s1.json`, `attract_s2.json`); the browser flows on desktop and phone (`out/m8/web_*`); captures `out/m8/attract/` looked at. Final run: `attract.rs` passes; 30-minute soaks on seeds 1 and 2 clean again (no stall, every vignette 6-7 plays, entities and memory flat: `out/final/soak_attract_*.json`); the browser flows on the final build (desktop: attract after its idle, a key back to the title; phone: attract from boot, taps keep it, the gear's overlay; `out/final/web_*`) and the Windows build under Wine playing the loop (`out/final/wine/`) |
| D10 Audio | ✔ | Synthesized cues for every action (`content/freeway/sounds.toml` over the engine's bank: guns, melee, impacts, crashes, the phone, wheels, menus, weather); loops with live parameters — engines by revs and load per archetype, tyre squeal by slide, sirens (wail, yelp), horns, rotors, car alarms (`audio.rs`) — and ambience beds (city, crowd, surf, harbour, wind, rain: `ambience.rs`); reverb by place (M9). The radio (2026-10-24): 5 music stations + SPNN talk, DJ cards, scanner chatter, −6 dB under the effects, ducked 8 dB under dialogue and 12 dB in menus (`cargo test -p pav_audio`, `-p gtf_game --test radio`). The mix (2026-10-25, `out/m9/audio/`): six scenes' peaks 0.035-0.63, no clipping |
| D11 Visuals (incl. FPS readout) | ✔ | 2026-10-25 (M9): time-of-day presets (late night, dawn, morning, noon, golden and magic hour, night) and six weathers with a sky dome, lit materials, neon and lit windows at night, wet roads; VFX — muzzle flashes, tracers, impact sparks and dust, tyre smoke, skid marks, exhaust, dust trails, rim sparks, water and rain splashes, rain streaks, explosions with a shockwave, burning cars, the searchlight, lightning; camera shake (reducible), FOV kick when sprinting and with speed, slow motion on stunts and abilities, letterboxed cutscenes. The art pass `out/m9/art/` and `out/m9/vfx/` looked at. The FPS and frame-time readout is on by default and hidden in Settings → HUD (`settings.rs`'s tests; touch screens hide it: `tests/frontend.rs`; the true frame time since M9). Heat haze is not done (Open issues) |
| D12 Performance | ✔ | Final run (release, `gtf perf view=all split=true`, `out/final/perf.log`): all 37 views within every budget with the population — the slowest frame build 2.57 ms (impound_lot; budget 4), the slowest tick 1.99 ms (civic_garage; budget 3), at most 851 draw calls, 8,271 instances, 441k triangles, 24 SDF primitives, 64 lights with 0 shadowed, 1,568 particles and 212 entities. Browser (`out/final/web_perf/`, `?scene=freeway/view/downtown_street&perf=1`, nothing else running): sim 1.73-4.49 ms a tick, mean 2.58 over 38 perf lines, with 208-212 entities (budget 8); dynamic resolution at work there (render scale 0.69 → 0.47 on SwiftShader). Quality presets Low-Ultra and Auto. The cloud has no GPU: the frame rate on an RTX 3060 Ti (60 target, 25 at the least) is for the user to read off the on-screen readout |
| D13 Verification | ✔ | Bots: every story mission (the heist both ways) and activity wins on seeds 1-5 (M9's bug bash, round 2: `out/m9/bash2/`, 60 runs; the code since then is that round's plus docs); the street activities and every stunt jump too. Heat evasion: `the_evasion_bot_escapes_three_stars` passes (final run). Soaks: traffic, peds and roam within their limits; the attract soak 30 minutes on seeds 1 and 2 — no stall, every vignette 6-7 plays, entities per loop 555-610 and memory 249-264 MB after the first loop, flat (`out/final/soak_attract_*.json`). Determinism: `tests/replay.rs` (two minutes of roam with heat and traffic; a snapshot mid-chase in a fresh session). Every §5.9 screen captured with the HUD and looked at (D7). The browser flows (`out/final/web_desktop`, `web_mobile`) and the Windows build under Wine (D15) |
| D14 Docs | ✔ | `README.md` (the game, how to play, controls, building, credits, Source Information); `docs/gtf/ENGINE_ANALYSIS.md` (§12.2: what we used and how well it served, what we didn't use and why, the one change, the report back, numbers, the `engine:` commits to upstream, the systems table of D16); `docs/gtf/HANDOFF.md` (architecture, a tick, scenes, modules; how to add a district, a landmark, a mission, a vehicle, a weapon, a pedestrian archetype, a radio station, an activity, an attract vignette, a reference view; verification commands; where the engine extensions live); `docs/gtf/MISSIONS.md`; the engine's `docs/REFERENCE.md` for every extension and the pointers in `docs/MAKE_A_GAME.md` (`docs_limits.rs` passes in the final run: MAKE_A_GAME 14,857 bytes of 16 KiB, AGENTS.md 19,765 of 32 KiB); `HANDOFF.md`; this file |
| D15 Delivery | ✔ | 2026-10-25: the branch pushed (`claude/keen-cerf-g5vksy`) and draft PR #2's description current to the delivery (summary, how to play, the checklist); `dist/GrandTheftFreeway-BX.html` committed once (`8eec5d3`, 14,187,564 bytes) — its header comment holds the Source Information block (`git show 8eec5d3:dist/GrandTheftFreeway-BX.html \| head -c 4000 \| grep` finds "Source information", Initial Date, SOURCE, GAME ENGINE, Environment, Model and Effort Level) beside `<meta name="description">`; the HTML and `GrandTheftFreeway-BX-windows.zip` (27,522,262 bytes, the `.exe` with a read-me and the fonts' licences) sent with `SendUserFile`. The zip was run under Wine with lavapipe: boot in 9.1 s on Vulkan, the title, the attract loop after 10 s idle (`out/final/wine/`, screenshots at 60 s and 150 s looked at). The final chat report gives the Source Information block with the model and effort, and the engine analysis summary |
| D16 Developer demo level | ✔ | `freeway/dev` (the Proving Grounds): a station per engine system the game relies on, each with a two-line sign naming the system and the `gtf` command that checks it — streets and streaming, signals and traffic, pedestrians and crosswalks, parking, the vehicle feel pad, the stunt jump, cover, combat and weapons, heat dispatch, missions (the DSL test missions), the UI gallery, audio and radio. All twelve captured again on the final build and looked at (`out/final/d16/`, `sheet1.png`, `sheet2.png`); `docs/gtf/ENGINE_ANALYSIS.md` §7 has the table of the engine systems used, extended and unused |

## Update phase U0–U6 (`UPDATE_PLAN.md`)
Started 2026-11-28 (session 6). 52in1 checked again at its main `aceeac6` on 2026-11-29 (a
shallow fetch of the same checkout): `lib/hub/`, `scripts/hub-check.mjs`, `scripts/ingest.mjs`
and the session client's checker unchanged since `68fe5d2` (only an about-page test and
translation fingerprints moved). 52in1 read at `68fe5d2` (`lib/hub/`, `scripts/hub-check.mjs` and
`scripts/ingest.mjs` unchanged since the plan's `37e2d82`); upstream Shardfall `main` still
`d199a74`, so §4.1's trial merge and §4.2's decisions stand.

**The read of 52in1's `lib/hub/`, on the record (2026-11-29).** `add_repo`
(`michaelcrosato/52in1`, read-only) answered `already_present`; the shallow clone at
`/home/user/52in1` was moved to `origin/main` `aceeac649c0b` (2026-11-28 23:06 −0700, "Share
card: every game in my arcade is made by AI"), clean, nothing pushed. The six documents were read
whole at that commit and the page held against each:

| Document | Bytes | SHA-256 | Held against the page |
|---|---|---|---|
| `README.md` (Session Protocol v1) | 26,015 | `c5c41250…` | parallel, ghost, moments, `connect`/`ready`/`time`/`result`, the pasted client 1.4.0: as built (hub-check's 11 cases) |
| `catalogue.md` (Catalogue v1) | 29,530 | `4bbadd05…` | the head's tags and limits, *Controls*, *The DualSense*, the covers, 25 MiB: `hub:controls` lacked the controller → `fa13e1b` |
| `languages.md` (Languages v1) | 40,857 | `815d544b…` | the `game-lines` block in `<head>` after the client, ids, plurals, `dev.`, the test languages, the Critical fallbacks; *Size*: measured with the ids, the page with all 79 languages → `--no-names` (Decisions) |
| `retrofit.md` (parallel) | 4,126 | `96ec9cbd…` | goal 39 ≤ 60, how-to 80 ≤ 80 keys first, `hub:session-minutes` 6, `hub:webgpu required`, six stats named in ≤ 16 characters |
| `retrofit-moments.md` | 5,607 | `8720555f…` | six moments (≥ 5), 20-45 s (3-60), goals 23-43 characters (≤ 60), verbs from the protocol's list, `moments 1-4` in `hub:multiplayer`, the same start on every copy |
| `retrofit-settings.md` | 6,131 | `f6fbe458…` | every screen on a pad, Create + Options meaning nothing, the volumes, the extras, `gamepad` in `hub:tags`: the title kept the crook's light ("give the light back on the title screen") → `a2f3d89` |

| Row | State | Evidence |
|---|---|---|
| U0 baseline | ✔ | `out/u0/` from a release `gtf` built before the merge: `perf view=all split=true` all 37 views within budget (worst frame build 2.23 ms civic_garage, worst tick 1.80 ms sppd_central; `perf-summary.tsv`); `scripts/gtf-shots.sh` 60 captures (the gallery's ten pages, title and menu, live on foot, roam, three stars, gun store, phone, the pause menu's five tabs, m1's opening, the 37 reference views), looked at as contact sheets (`sheet_0-3.png`); bots on seeds 1–5: the 12 story and activity suites, the 3 street activities and the ignored activity suite pass, the three-star evasion test passes; soaks traffic, peds, roam and attract 600 s each `ok`. **Made this run** (2026-11-28 23:30-23:56 UTC, before the merge `d74f25e`; the binaries copied to `out/u0/bin/`) and shown again on 2026-11-29: `soak_traffic.json` `ok`, 0 stuck cars, 1 AI crash, 3,558 m driven; `soak_peds.json` `ok`, 158 people out, 0 stuck, 2 AI crashes; `soak_roam.json` `ok`, 7 wanted episodes peaking at three stars, all 7 escaped, 6,283 m; `soak_attract.json` `ok`, 2 loops, 16 vignettes, each at least twice, entities and memory flat; no NaN and no falls in any; `shots-run.log` 60 captures, 0 errors; `bots-summary.txt` the missions binary 225 s (12 suites), the street activities 204 s, the evasion test on 5 seeds (cleared on seeds 3-5 in 31-69 s, still pursued at the end on seed 1 and wasted on seed 2, as the test allows: it passes); the four sheets looked at again (front pages, the gallery, live play, the pause tabs, the phone, three stars, the 37 views; the freighter view puts the player in the water, a known issue) |
| A1 Engine | ✔ | `d74f25e` merges `6e9202c` (`scripts/vendor-update.sh`: upstream `d199a74` over the vendored `0098196`) as its second parent, after `d8a3754` renamed our UI kit `pav_ui` → `pav_kit`; `docs/ENGINE_UPSTREAM.md` pins `d199a74`. §4.2 as decided (vehicles v2 kept, `!hook` guards, one `ui` tool, `plaza_start` in `AppConfig`). After the merge: the gearbox tests follow vehicles v2; a sleeping car with an idle driver no longer piles up impulses (`228d74f`, `12c82f2`); tool help trimmed to keep `tools/list` ≤ 48,000 (`37626ca`); two displaced doc comments (`2d4428d`); stunt ramps off the walk map (`57994e1`) |
| A2 Checks | ✔ | `cargo fmt --check`, `scripts/check-wgsl.sh` (exit 0), workspace clippy `-D warnings` and wasm clippy (`pav_app`, `gtf_app`) clean; every crate's tests (`out/u1/tests-summary.txt`, `retest-summary.txt`): pav_core 341, pav_world 13, pav_ui 56, pav_kit 18, pav_view 49, pav_render 5, pav_audio 22, pav_app 38, pav_tools 133, gtf_game 174 passed, 0 failed (upstream's new suites included: coop, moments, game_ui, docs_limits) |
| A3 Upstream's behaviour | ✔ | `pav play scene=starter bot=true seeds=3`: 3/3 won (17.1, 17.2, 14.6 s); the Pavilion plaza (its welcome card and stations), Emberwatch and level 2 (The Powder Keg) captured with Shardfall's HUD and looked at (`out/u1/upstream/`) |
| A4 The game unchanged | ✔ | Bots on seeds 1–5 from release binaries: the 12 story and activity suites (141 s), the ignored activity suite, the 3 street activities (253 s), and the three-star evasion test (41 s, as U0) pass. `perf view=all split=true`: every view within budget; triangles and draw calls identical in all 37 views; totals −7% frame build, −5% tick. Ten views moved > 10% either way on sub-2 ms timings; re-measured paired with U0's binary (three runs each, `perf-pairs.tsv`), every frame build is within 10% (−14% to +7%), and every tick except freighter (+0.07 ms: 0.15 → 0.22) and pier_night (+0.08 ms, noisy runs), far inside the budget. Soaks traffic, peds, roam and attract 600 s `ok` (no stuck cars, NaN or falls; 1–2 AI crash sites, as U0). Replay tests pass. `scripts/gtf-shots.sh`: 59 of 60 captures pixel-identical to U0's; quay_dead_end differs by one distant pedestrian (the ramps now off the walk map; `out/u1/quay_compare.png`, looked at) |
| U2 Platform | ✔ | Create + Options (52in1's bar) masked until both are released: lifting Create first no longer presses Options, i.e. the pause menu (`efb31e1`, a test); the touchpad's press reaches the game's pad state (the map); upstream's any-pad remap is in the shared page shell; `pad_fx` stays off for hook games (the game's own rumble) |
| A5 Builds | ✔ | From a worktree at `23d76c7` (the merge, its fixes, E15): the web page (14.8 MB; wasm 37.5 MB, 11.0 MB gzipped) passes `web-check.mjs` on SwiftShader: desktop boots in 2.2 s, the title at 168 s, the attract loop after its idle at 804 s, Space back to the title (958 s in all); phone (844×390, touch) goes straight into the attract loop, a tap leaves it playing (`attract: a touch; the loop plays on`), the dock fight next; no panic (`out/u1/web-desktop/`, `web-mobile/`, looked at). The Windows build (`scripts/build-windows.sh`, 16 min cold) boots under Wine: `shardfall.exe` (`scripts/smoke-windows.sh`) and `grand_theft_freeway.exe`, which reaches the title at 3.3 s and the attract loop at 13 s (`out/u1/smoke-gtf/screen.png`, looked at) |
| A6 Languages | ✔ | The line book (`gtf_game::lines`, `content/freeway/lines*.toml`, data lines from each module, the UI kit's own words): 842 lines, 24,397 characters of English (the brief's budget near 30,000; the hub holds at 50,000), every one by id with notes and `max` widths. Every player-facing string goes through it (four agents by area, then a check: `every_line_the_code_names_is_in_the_book`). `scripts/gtf-shots.sh` in `en-XA`, `zh-XC` and `ar-XB` (60 screens each, `out/u3/shots*-*/`, looked at as sheets): `en-XA` shows no plain English but names, words painted in the world and the developer's UI gallery; `zh-XC` draws every line in Noto (no boxes) and wraps inside its boxes (fixed: lines broke only at spaces); `ar-XB` runs right to left, right-aligned in its boxes, numbers the right way round (fixed: a line split across two fonts turned them round). The page carries the `game-lines` block (`html lang="en"`), the nine Noto fonts and the emblem: 19.9 MB before the translations, `<meta charset>` at byte 40. **The size budget** (§5.2), measured with the ids at the end of the run: the book (882 lines, 24,972 characters) costs about 76.5 kB a language, so with all 79 the final page (19.0 MB, without the wasm's names) would be about 23.9 MiB of the 25 MiB hold; the radio's on-screen talk (8,390 characters) would pass it and stays out, as §5.2 provides (Decisions). **Then, measured against 52in1's own translations** (1.6 bytes a character, not the 1.9 first assumed), the radio's DJs and SPNN's anchor joined the book (`5bc09ca`): **974 lines, 30,282 characters**, about 24.2 MiB for the page with all 79 languages. Their lines were looked at on the radio card and in SPNN's subtitles in en-XA, zh-XC and ar-XB; doing so found two kit bugs, fixed (`db09d45` the centred lines between the bottom corners, `9843ec4` right-to-left runs by script). The 60 screens re-taken in the three test languages after the fixes (`out/u8/shots-*`, looked at as sheets and zoomed at the bottom band): the objective and subtitles wrap clear of the minimap, the vehicle card and the phone; Arabic stays inside its boxes |
| A7 Sessions | ✔ | E15 in the engine (`23d76c7`; the starter game's `tests/rounds.rs`, 4 tests) and the game's rounds (`crates/gtf_game/src/session.rs`, `tests/session.rs`): parallel and ghost score the cash a round earns from empty pockets, the seat's crook kept for the round (`f73ce1d`), the activities offered (`920f50d`). 52in1's own `scripts/hub-check.mjs` on the page (a scratch copy of the 52in1 checkout, SwiftShader): **all 11 cases pass** — parallel 1 and 2 players, 2 with the host leaving; ghost 2, 3 and 4, 3 with the host leaving; moments 1 and 2, 2 with the host leaving; every case at 150 ± 50 ms and 5% loss; and the page on its own (`out/u5/harness/hub-check.log`, `.json`). The harness at 4 players on that network: parallel and moments pass every check (`out/u5/harness/parallel-4.log`, `moments-4.log`); `ready()` 2.2 s after `hello` with one copy, all four ready by 6.2 s. Real sessions, `scripts/hub_session.mjs` with two players through 52in1's own session page (`--page`/`--slug`, `ce6f47b`): parallel, ghost and moments on the local transport and ghost over the WebRTC mesh all play to the hub's results (ghost ~150 messages and 110 KB a seat each way; parallel and moments send nothing; `out/u5/session/hub_session.json`, the screenshots looked at). Its one game error, a pointer-lock request rejected after a slow frame, is fixed (`67cffed`); the other console lines are the hub page reaching hosts this sandbox blocks. Outside a session the page plays as before (hub-check's "on its own"; the browser check) |
| A8 Moments | ✔ | Six tagged moments with five verbs (jump ×2, escape, park, defeat, race), each a short mission (`content/freeway/missions/mo_*.toml`); `tests/session.rs` checks the page's list is `session::MOMENTS` and that the bot clears each inside its time and doing nothing fails it (seeds 1–5, re-run at the end from a release build: pier-ramp 8.3 s of 20, freeway-gap 6.7/20, lose-the-cops 20.5–20.8/45, repo-run 11.2–19.0/40, dock-shootout 6.8–12.0/40, pretzel-sprint 26.3/45; `out/u6/moments-5.log`). The harness passes moments with 1, 2 and 4 players, and with the host leaving |
| A9 Settings and controller | ✔ | `AIHubSettings` music and effects multiply the game's music and loops (`hub::volumes`, its test; `4701266`); hub-check `--settings` finds `AIHubSettings` with a DualSense connected, hears the player turn music and effects down, and sees no errors. The DualSense extras: the light bar and adaptive triggers asked as `AppRequests::pad` (`dualsense.rs`, its test) and sent only as the player allows (`pad_fx` test `a_hook_games_extras_go_only_where_the_player_allows`); haptics are the game's rumbles, reaching the browser's pads (`bbb109f`); the touchpad's press opens the map (U2). Every screen works on a pad (the game is controller-first: M-phase D-rows; the gallery and the pause menu driven with `input press=`). **52in1's `hub-check --settings` passes all ten checks on the final page** (`out/u7/hub-check-settings.log`, `.json`): on its own it draws, has no errors, and Cross or Options changes the first screen as Enter does (98% each, 5% left alone); on the wall it finds `AIHubSettings` with a DualSense, hears the music and effects turned down, reads the pad 322 times while its buttons are pressed and still draws. It first failed on SwiftShader; the two engine fixes that made it pass (`c303b74`, `2dbbf2a`) are in Decisions. From reading `retrofit-settings.md` whole: the title, the front menus, the loading cards and the attract loop now give the light back to 52in1 and let both triggers go (`a2f3d89`; the frontend test checks the title's and play's), and `hub:controls` names the controller (`fa13e1b`) |
| A10 Package | ✔ | `scripts/gtf-hub-package.sh --model "…" --effort max` → `target/hub/package/` (the page and `covers/grand-theft-freeway-bx/0-2.jpg`) and `target/hub/Grand-Theft-Freeway-BX-package.zip` (15.1 MB as delivered; 15.8 MB before `--no-names`). **The checker**, `lib/hub/catalogue-check.mjs` from 52in1 `68fe5d2`: the game passes its 124 checks, compared with the 3,236 games on the wall, no ✗ and no ! (`out/u5/`). **The final page** (SHA-256 `5dde645f…`, after the pad latch and the software renderer's diet) passes everything again (`out/u7/`): hub-check's 11 cases, its `--settings` run (A9), the harness at 4 players on the poor network (parallel and moments, ready by 6.6 s), the checker, real two-player sessions through 52in1's session page (local parallel, ghost, moments and WebRTC ghost all `ok`, ghost ~100-170 messages each way; no page error of the game's) and **the browser check** (`scripts/gtf-browser-check.mjs`): 1600 × 900 in en-XA, 2100 × 900 in zh-XC, 1200 × 900 in ar-XB each fill the window (canvas = window), show the language and log no console errors; the title at 81–112 s on SwiftShader, the boot in 1.6 s (`out/u7/browser/`, looked at). **The page as delivered** (SHA-256 `face2892…`, 2026-11-29: the title giving the light back, `hub:controls` naming the controller, no function names in the wasm) passes everything once more (`out/u8/`, `summary.txt`: every step exit 0): the checker (124 checks at 52in1 `aceeac6`, no ✗), hub-check's 11 cases, `--settings` all ten (the pad read 322 times while pressed), the harness at 4 players (parallel and moments, every check ✓, the four copies ready 4.1-6.5 s after the round opens), the browser check (the title at 82-115 s; the three frames looked at: `[PRÉSS ÁÑY BÚTTÓÑ ·······]`, Chinese characters across the wide window, Arabic right to left) and the two-player sessions (local parallel, ghost, moments and WebRTC ghost all `ok`; their console lines are the hub page reaching hosts this sandbox blocks and, once, 52in1's own tab-liveness probe, `assets/js/account/plays.js`, finding a closed tab's blob gone). **The page** is 19.0 MB (19,019,521 bytes, 19.9 MB before `--no-names`; the hub holds 25 MiB), `<meta charset>` first, the session client 1.4.0 unmodified (hub-check's pasted-client check), `hub:effort max`. **The line book**: 882 lines, 24,972 characters of English with the sessions' and moments' lines (842 and 24,397 at U3; the brief's budget near 30,000; the hub's hold 50,000). **The covers**, taken by the game (`scripts/gtf-hub-covers.sh`), looked at: the title screen over the city, the Freeway Gap jump in the air over the harbor road, the Pretzel sprint under Route 404 (1920 × 1440 baseline JPEG q90, 240–400 KB). **The page as delivered, the radio in its book** (SHA-256 `e5003b8b…`, 19,042,784 bytes; `out/u9/`, every step exit 0): the checker (124 checks), hub-check 11 of 11, `--settings` all ten, the harness at 4 players (parallel and moments, every check ✓), the browser check (the title at 85-117 s; the three frames looked at) and the two-player sessions (all four `ok`). The covers: `0.jpg` the title (unchanged), `1.jpg` the Freeway Gap jump (its objective now on two rows), `2.jpg` the three-star night under the SPPD helicopter (new), looked at full size and as the wall's 640 × 480 copies; the zip 15,221,984 bytes |
| A11 Docs | ✔ | `README.md` (52in1 play and the line book among the features, the package and its checks, the new pin in Source information), `docs/gtf/HUB.md` (new: the page, the settings, the DualSense, a round, the moments, languages, testing, the package and the owner's commands), `HANDOFF.md` (rewritten for this run), `docs/gtf/ENGINE_ANALYSIS.md` (§6b: what the update taught us and the offer upstream in order, UPDATE_PLAN.md §4.5), `docs/AI_HUB.md` (*Hook games (E15)*), `docs/MAKE_A_GAME.md` (`Game::round`, still under 16 KiB), `PROGRESS.md` (these rows, Decisions, Open issues, the Log) |
| A12 Delivery | ✔ | Sent to the user: `target/hub/Grand-Theft-Freeway-BX-package.zip` (15.8 MB: `package/games/Grand-Theft-Freeway-BX.html` and `package/covers/grand-theft-freeway-bx/0-2.jpg`) and the rebuilt `dist/GrandTheftFreeway-BX.html` (19.9 MB; boots in 1.6 s and reaches its title on SwiftShader with no errors, `out/u7/dist-title.png`), both again after the two late engine fixes. The package once more on 2026-11-29 after the last round (15.1 MB; the page `face2892…`, the covers byte-identical to those looked at). `dist/GrandTheftFreeway-BX.html` rebuilt at the very end from the final code and committed a third time (2.1 s boot, the title at 90 s, no errors; `out/u9/dist-title.png`, looked at; Decisions) and sent again. Draft PR #3's description brought up to the run's end. The final report gives `pnpm ingest PATH/TO/package` (with `--dry-run` first) and `node scripts/translate.mjs --games games/Grand-Theft-Freeway-BX.html` and `--catalogue grand-theft-freeway-bx` (Sonnet 5.5, never Opus), as `docs/gtf/HUB.md` does. End-of-run verification (`out/u6/`): fmt, WGSL (7/7), workspace clippy and wasm clippy clean; every crate's tests: pav_core 345, pav_world 13, pav_ui 56, pav_kit 18, pav_view 49, pav_render 5, pav_audio 22, pav_app 40, pav_tools 133, gtf_game 185 passed, 0 failed; from a release build, the six moments cleared on seeds 1-5 (the times as A8's, repo-run 11.2-19.0 s, dock-shootout 6.8-12.0 s) and the 12 story and activity suites on seeds 1-5 (134 s). **Onto 52in1 at the owner's word** (2026-11-29, Decisions): `pnpm ingest` (the page byte-identical, its covers' 640 × 480 copies, `data/added.json`, `source-dates.json`, `import-registry.json`); translated as it came in, Sonnet 5.5 at medium: its 974 lines in each of the first nine languages ($8.56, 63 calls) and its catalogue text ($0.15), one Bengali colour tag taken out by hand; checked on the page as it is on the wall (catalogue-check 124, hub-check 11 of 11, `--settings`, the new `--lines` in en-XA, the title in fr, ru and ar looked at); `pnpm test` 1,228 pass, 0 fail on Node 24; its PATCH-NOTES line; pushed as 52in1 `3ef2a077` (rebased on another session's `1b1e3140`, nothing left behind) and deployed by Workers Builds (build `4d44ee4e`, success, 10:11 UTC) |

## Decisions
- 2026-10-17 — Vehicles (E9): okami_kaze is AWD (the plan's example said RWD; RWD could not make
  3.8 s 0-100); holding the brake when nearly stopped reverses; an empty car with no input holds
  still with its brakes on; the engine explodes a burning car itself after 5 s; the engine demo's
  cars got free pitch and roll, the new tyres and softer springs (the drift room's guide updated).
- 2026-10-17 — People go low detail (E11: no character controller, one ground ray) beyond 30 m
  and back within 24 m: full detail out to 60 m cost 3.85 ms a tick downtown in the debug build;
  30 m gives 1.07 ms. The walk-map A* keeps its costs in flat arrays reused between searches.
- 2026-10-17 — Pedestrian density: a cap of 60 within 120 m, shared out by the zones around the
  player and the hour (night share 0.35); a new scene fills at once, in view too, from 15 m out;
  reference views centre their crowd on the camera.
- 2026-10-17 — Aim assist judges its 12° cone by heading (35° of pitch allowed) because the
  on-foot camera looks down at the player; with nobody in the cone, L2 levels the view to chest
  height ahead.
- 2026-10-17 — The format-2 field guide cap moved 7,200 -> 7,350 chars for the new `glow` field;
  `audio_capture`'s help was trimmed so `tools/list` stays under 48,000.
- 2026-10-17 — Aim camera at 2.0 m behind and 0.65 m right of the shoulder, its target at head height (PLAN §5.6.2 said 1.6 m / 0.6 m): at 1.6 m the stand-in body filled half the frame (`out/m3/cam_aim.png` vs `cam_aim2.png`). The on-foot camera's walls are five rays from the pivot (a stand-in for a sphere cast; the engine has rays only).
- 2026-10-17 — **Name:** *Grand Theft Freeway-BX* (title #25 of 50 drawn with `secrets.randbelow`,
  ID "BX" from `secrets.choice` over A–Z0–9; PLAN.md §3).
- 2026-10-17 — **Engine in the repo as a vendored copy** of upstream `0098196` minus
  `pavilion-lite/` (not a submodule or subtree), paths unchanged so engine scripts and tests work;
  engine README/CLAUDE moved to `docs/ENGINE_*.md`; pin recorded in `docs/ENGINE_UPSTREAM.md`.
- 2026-10-17 — **Game in its own crates** (`gtf_game` sim-only, `gtf_app` binaries) registered at
  runtime (E1), so game edits don't rebuild `pav_tools`/`pav_app`.
- 2026-10-17 — **Presentation as data** through the hook (E4): UI model, draw list, camera intent,
  view intent, audio scene, app requests; engine crates draw and play them.
- 2026-10-17 — **Sim-side camera** (deterministic, visible to captures and bots); the view only
  interpolates and adds cosmetic shake.
- 2026-10-17 — **UI on egui** through a new `pav_ui` 10-foot kit with headless capture (works native
  and web; HTML/CSS UI would be web-only).
- 2026-10-17 — **New engine crates** `pav_ui` and `pav_world` (urban open-world kit) instead of
  growing `pav_core` or putting reusable city systems in the game crate.
- 2026-10-17 — **Model identifiers stay out of repository files** (environment rule); README, About
  screen and HTML give the lab and effort levels and point to the chat report for the exact model.
- 2026-10-17 — **Rewind** is a dev tool: off in release, web and touch builds, ~10 s in dev tools.
- 2026-10-17 — **Planning review applied.** An independent review raised 27 findings; the key ones
  were verified in the engine source and folded into PLAN.md: E14 (game scenes run with streaming
  off, streaming is hard-wired to the pavilion, the view draws only loaded regions), E9 frees vehicle
  pitch/roll (cars are locked to yaw today), a character LOD mode, CPU region culling into the
  global batches instead of per-region buffers, the `docs_limits.rs` caps (MAKE_A_GAME.md < 16 KiB),
  prop publish `pack=` and `gtf` material embedding, game tools through `pav_tools::cli::main_with`,
  `until:` polling for browser checks, D16 (developer demo level), and touch devices showing only
  the gear button.

- 2026-10-17 — **Paloma Bay is 64 × 72 cells** (1024 × 1152 m): 8 extra rows of hills to the north
  give Mirador Drive, Lookout Drive and the PALOMA sign room (the plan's sketch had 5 rows).
- 2026-10-17 — **Terrain is a painted height grid** beside the map (one character per cell, 4 m
  steps) smoothed into 4 m samples; flat cells stay slabs so the city keeps sidewalks and markings.
  Hill roads are grid streets flattened across (switchbacks of straight runs), not splines.
- 2026-10-17 — **Route 404** is a swept deck (30.4 m, three lanes each way) at 11 m; ramps land
  on one-cell stubs off the cross streets (no frontage roads, so nothing drives under a low ramp);
  the corridor's ground sits at road level (`level = -0.15`).
- 2026-10-17 — **The Ditch** keeps the channel as its own road network (road roles never join
  channel and street cells); crossing roads keep their own characters and become bridges.
- 2026-10-17 — **Walking is a 2 m tile map** (sidewalk, crossing tied to its junction's signal,
  path, open ground) instead of a hand-built node graph: every loop, corner and crosswalk is one
  connected surface, A* over tiles for longer trips. Cover points come from building walls facing
  walkable tiles, the Ditch's walls and the freeway barriers.
- 2026-10-17 — **Game cameras get no cutaway** (walls are not cut or faded when a hook game
  supplies `PlayFrame.camera`).

- 2026-10-17 — **Vehicle feel targets (E9 design):** vehicles slower than 100 km/h (bus, armoured
  truck, utility truck, courier van) use 0 → 80% of top speed instead of 0–100 km/h; the tight
  ranges (0.9–1.1 g, 25–45° slide, climbing 15% at ≥ 60% of top speed) apply to cars, vehicles of
  2.5 t or more must still climb the grade with a looser grip range; "left" in vehicle data is the
  car's own left (driver's side, +x); the feel harness builds its own long strip, 15% slope and
  kicker (the dev district is too short for top speed); rapier keeps wheel raycasts and suspension
  while the engine applies its own tyre, brake, engine, drag and stabilising forces.

- 2026-10-18 — **Session 2 decisions:**
  - Vehicles are 2.5× tougher (`vehicles.toml` health): police contact and PITs wrecked cars in
    seconds. One crash costs once per contact (engine `crash_dv`): a car pressed into a wall lost
    its health in 0.2 s.
  - Heat: a crime escalates in front of the police only when it is as serious as the current
    level; only a police vehicle the player harmed (blame list, 15 s) counts as destroyed by them;
    the last sighting stands while unseen.
  - Paloma Customs came forward to M5 (the respray needs a door); the bat waits (the weapon
    wheel's eight slots are full).
  - The helicopter flies over the rooftops (it crashed into the downtown towers) and its crew
    see within 55° of straight down: an all-round view kept 3★ almost inescapable once it
    survived. The getaway autopilot does not brake for police cars (that is how a PIT works).
  - D13's evasion test counts escapes over seeds 1-5 (≥ 3) instead of naming seeds: any traffic
    change reshuffles which chases get away. Latest `evasion_rate`: 5/8 rolling, 2/8 standing
    (earlier this session 7/8 and 6/8; the standing start is an open issue).
  - The map has an edge: an invisible wall all round (engine hidden blocks), ROAD CLOSED
    barriers where roads leave it. Route 404's closed north end turns its traffic round 27 m
    before the barrier (it used to flow through the barrier on rails and could shove anything
    in its way through it).
  - Everything the game populates despawns with its ground (`Unload::Despawn`); nothing spawns,
    leaves its rails or switches to physics unless all the chunks under it are loaded. Wrecks
    lose their occupants.
  - Traffic: first come, first served at unsignalised junctions; with lights, green waits for a
    straggler; lanes that fan out of or merge into one lane see each other; everyone brakes for
    anything about to cross their path; mandatory lane changes for lanes that go nowhere;
    queued cars never back up; cars on rails switch to physics near any car the physics moves;
    stop lines 8 m back (turning buses); dead ends and the edge turn round on a drivable
    keyhole (11 m and 16 m short of the end).
  - AI-crash counting: an incident's when either car was fleeing, pulled over or shaken, or
    within 40 m of a police vehicle or the wanted player; a repeat of the same pair within 20 s
    counts once.
  - `gtf perf` times the median of five frames; far wheels (> 60 m) are plain cylinders; drawn
    assets tally a frame's meshes once (a hundred cars cost 9 ms a frame before).

- 2026-10-24 — **The MCP server runs `gtf mcp`** (`.mcp.json`; the key stays `shardfall`, so the
  tools are still `mcp__shardfall__*`). The engine's `cargo run -p pav_tools --bin pav` resolved
  features differently from the SessionStart hook's combined `pav` + `gtf` build. It rebuilt the
  dependency graph and timed out after 600 s. `cargo run -p gtf_app --bin gtf` is fresh after the
  hook (0.6 s to answer `initialize`) and serves 86 tools, the game's included. The engine docs
  still describe upstream's `pav mcp`.

- 2026-10-18 — **M6 decisions:**
  - Switching is open from the start (`crew.unlocked`): the story's introductions arrive with
    M7's missions. A step's `switch = [...]` limits whom the wheel offers while it runs.
  - Missions thin traffic (`{ traffic = 0.35 }`) and cap the heat (`{ heat_cap = 0 }`) where a
    set piece needs it: the bot's drive legs stalled in junction queues at full density, and the
    police killed Mack at 3★ after the range shootout.
  - The mission bot acts only through its input frame (pad presses plus the commands a player's
    tools send: `autopilot on|escape|off`, `pilot_goal x z desire`, `weapon <id>`), so replays
    and snapshots include it and nothing reaches into game state.
  - Checkpoints re-stage the mission's actors (every actor still up, with its behaviour) and put
    back the flags, heat, health, clock and the player's place and car, instead of snapshotting
    the whole sim. Skip after three fails fast-forwards to the next checkpoint: its steps are
    done for the player and their targets cleared.
  - Cars with a goal (mission drivers, the autopilot's `pilot_goal`) corner at no more than 1.15×
    the curve speed (they slid into the edge wall), and replan when a lane change leaves their
    route empty short of the goal lane; mission cars are left out of the population's counts.
  - Abilities: Slipstream (Dez, at the wheel: time 0.5, +40% tyre grip through the new
    `VehicleInput.grip`), Deadeye (Mack, on foot: time 0.35, aim-assist cone ×2, damage ×1.5),
    Overdrive (Roxy: damage ×2, taken ×0.5, fists' shove ×2); each washes the screen in its
    colour, half desaturated, with a vignette. Meters fill by play style (`protagonists.toml`).
  - Saves are JSON (`SaveData`, version 1) handed to the host through `AppRequests.save` and kept
    by the M1 host store (native files, web localStorage); `host.save` hands them back at boot.
    Three slots at the safehouses plus `auto` after each pass; Continue loads the newest.
  - Results rows read "Done" / "Missed": the UI fonts have no ✓ or ✗.
  - Engine (upstreamable, `bf15e85`): districts name `[[spot]]`s (a place and a facing) for
    missions and life spots; `VehicleInput.grip` adds tyre grip (0..2) for abilities.
- 2026-10-24 — **Radio.** The stations keep their own clock (`Radio.clock`) on the sim's real
  time: game time stops in the pause menu and slows in slow motion, which made the host's song
  jump back every 0.75 s. `AudioScene.ducking` is now decibels (it was 0..1 mapped to
  1 − 0.7·d): the radio bus sits at −6 dB (music volume × 0.501), ducked 8 dB whenever the
  mission runtime shows a subtitle and 12 dB in menus. Talk is laid out by the game
  (`radio.toml` [talk.<id>] rundown, [dj.<id>] lines) as `pav_core::radio::Segment`s on
  `Music.segments`; the host renders them; reports are worked out as they go on air and kept.
  Picks come from a station's seed and slot, never `sim.state.rng` (a test runs the same game
  with the radio on and off and compares the rng). Radio and scanner voices are the engine's
  formant babble (`pav_audio::voice`); mission dialogue keeps its `voice.babble` cue
  (`missions/` was another helper's). Stations "Westside" and "Smooth" so the card reads
  WESTSIDE 99 / SMOOTH 88.8. `radio seek <s>|end` is a check command.

- 2026-10-24 — **Session 4 decisions (M7 missions):**
  - **The Harbor Spur** ends heading west at (105.6, 11, 363) instead of over the water. The
    corridor under rows 61-63 (cols 36-43) is cleared, so a car leaving the broken end lands on
    dirt before the harbor road. h1 Loud's getaway is that jump (`jump` step: airborne at some
    point, then down near the landing).
  - **New anchors and actions for missions:**
    - `deck:x,z` anchors (the Route 404 lane nearest there, at deck height), because the
      heist's block is on the freeway;
    - `pay` (cash to one of the crew) and `armor` actions;
    - vehicle spawn health (the share of a new one's);
    - actors whose ground has not streamed in wait and spawn when it has (s1's guards fell
      through the world).
  - **The crew's bodies and the cars they drive are streaming interest points**, so a switch
    finds them standing.
  - **The wanted autopilot drives like a getaway driver.**
    - Unless told to take it easy (desire below 0.9), it ignores officers on foot, shoves
      stopped cars after 2 s boxed in, routes round lanes it found blocked (new engine
      `route_lanes_avoiding`) and honks people clear (people on the road then step off it).
    - Any pilot slows for sharp lane joints.
    - It passes at no more than 65 km/h. It ran into parked cars on the far side at 88 km/h.
    - The escape bot runs from the map's edge too (within a quarter of the map, at most 250 m).
  - **The storm channel's ramps** got a level landing, 7 m slabs, an apron over the edge and
    lanes curving in from the street (`pav_world`). Pickups fell off the old 5 m ramp and
    overshot its sharp corner.
  - **The mission bot plays like a careful player.** It still acts only through its input:
    - It loses the police before a drive longer than 220 m.
    - It fights from cover: R1 near a car or wall, then peeks and fires (L2/R2) and ducks. It
      prefers foes it can hit (clear from the camera and from the muzzle), carries its
      hardest-hitting gun and uses its fighting ability.
    - It walks round cars (A* on a half-metre grid within 14 m), checks a straight walk at
      knee height too, and drives a car that is off the roads to the nearest road it can reach
      in a straight line (glass excepted).
    - It switches by the wheel with the stick its own: the autopilot no longer writes the
      stick while a wheel is open.
  - **An enemy a mission starts below full health is not "hurt" on spawn.** Awareness compares
    with the health it started with; s2's night shift were all on alert at once.
  - **h1 Smart:** Mack drives out in a second City Works truck. The last leg starts at no stars
    and fails at two (PLAN's "≤ 1★"). With one star the police pull up behind a car stopped at a
    light, and the plan busts only players on foot.
- 2026-10-24 — **Landmarks** (the helper's calls, reviewed at the merge):
  - Luxe Motors' glass is breakable panes: an invisible destructible collider inside a frosted
    frame (the renderer has no transparency). A pane breaks 0.2 s before a vehicle doing
    3 m/s or more reaches it, so the car keeps its speed.
  - The Big Wheel is drawn from the game clock (one turn in 150 s), with no physics.
  - The freighter sits at cols 47-56 and the warehouse at rows 58-60, clear of the spur's flight
    path.
  - Lots fill to 45% within 90 m. Landmark lamps and palms are walk-through. Yards and homes
    are `crowds = false`.
  - Spots take a `y` (decks, roofs), and a vehicle at a landmark's own spot stands exactly on
    it.
- 2026-10-24 — **The store's test counts materials as a floor** (`>= 40`), as it does props and
  clips: the landmarks' chain-link was the 41st.

- 2026-10-25 — **Activities and escapes (session 5):**
  - **Bets** are `choose` options with a `cost`; the race pays double the stake. Activities
    may leave `protagonist` empty (whoever is played) and take a blip icon instead of a letter.
  - **Race:** racers drive through each gate toward the next (no stop at gates); a rubber band
    (lead over 0.75 of a gate: 0.66 of the pace; behind: 1.0; else 0.82); racing pilots pass
    mid-block only and keep their lane within 120 m of a turn or ramp; traffic thinned to 0.1.
  - **Hold-ups** cap the heat at two stars (`heat_cap`), and the getaway Kaze waits at the
    door (a Stallion was slower than the police).
  - **The h1 jump** leaves one unit (heat 1 after it): the broken ramp shakes off the rest.
  - **Busted in a car:** an officer at arm's length of a car held under 0.5 m/s for 4 s at
    ≤ 2★ (GTA's "boxed in"); the Mods counter serves during a mission's play steps.
  - **Police pursuit is paced by the stars:** one star +2.5 m/s over the player (31 m/s at
    most), two +4.5 (36), three and up +7 (42) as before; PITs stay at 3★+. At +7 everywhere
    no car could pull away at one star. A close pursuer that is not ramming takes the
    player's tail (the lead point from alongside steered it into the player's side).
  - **The escape autopilot** drives at 1.25 times the limits (1.6 crashed more, 1.4 lost the
    hold-ups), counts its jams with no goal too (it shoves a stopped or creeping queue aside
    after 2 s), and prefers a turn at a junction with the police within 110 m (35 m of reach
    bonus). The evasion bot keeps a damaged car with the police within 15 m (getting out was
    the arrest) and runs from officers on foot within 10 m before taking a car.
  - **The player's car pushed into people at under 3 m/s shoves them aside** (no injury, no
    crime): officers standing at a bumper made a car immovable.
  - **Vigilante:** five levels (1-2 cars, 1-2 suspects, armed from level 4, 300-420 s each);
    $250 a takedown, $1,000 for the last level and completion. On duty a civilian killed docks
    $250 instead of a report (the police do not come after one of their own; arrests had
    ended runs over collateral). A getaway car `escape` m off lies low instead of ending the
    run; the level's clock is the pressure. 60 s out of a police car (300 s between levels);
    a wrecked police car is replaced by a spare at the kerb (3 a run); out of it, its blip and
    the GPS point back to it. No mission is picked up while vigilante or an event is on.
  - **The bots:** on foot they route round vehicles to the first waypoint clear of them (the
    walk map runs under parked cars), jump every third time they are pinned, leave cover and
    a crouch before walking off, and go round a car's bumper only when close to it; off-road
    hand driving is for slow cars, held until back within 5 m of a lane; a burning or wrecked
    car is left.
- 2026-10-25 — **Water, heat and the bots (session 5, later):**
  - **Heat clears out of sight anywhere, at half rate inside the search zone** (PLAN §5.6.5):
    5 + 5 × stars seconds unseen outside it, twice that inside. Tests that need a chase raise the
    stars again once the police have come (`heat.rs`, `replay.rs`).
  - **Water.** A car that floods (water over 0.9 of its height) puts its driver out to swim; a
    flooded police car counts as wrecked for vigilante (a spare comes). The bots swim for the
    nearest walkable ground and climb out.
  - **Roads that end at the water close like the map's edge** (engine, `pav_world`): their
    turnaround is pulled back 16 m and DEAD END barriers stand across them. A police car in a
    chase had driven off the avenue's quay end into the sea.
  - **Busted:** getting in or out of a car starts the officer's count again; on foot, staying
    within a metre for 0.7 s counts as standing still (pinned between officers, the run cycle's
    speed hid it).
  - **The evasion bot** remembers the 24 lanes it drove last (a way back onto one costs 150 m of
    reach: it circled blocks), runs from a unit within 140 m while they search, gets out of a car
    crawling under 1.5 m/s at ≤ 2★ with an officer within 8 m (before they reach the door),
    keeps to a car a mission's `abandoned` condition names however damaged (s3's Kaze), and looks
    120 m for a car when none is within 40 m.
  - **The escape autopilot's haste by road:** 1.7 × the limit on the freeway, 1.55 on boulevards
    and avenues, 1.3 on ramps, 1.4 elsewhere (the turns still at a safe speed). This replaces the
    flat 1.25. Making for the freeway after 12 s with a unit on its tail was tried and dropped:
    it found short stretches and shuttled.
  - **Police coming the other way at ≤ 2★** pull over to their own side at 3 m/s until the car
    is past, then turn and give chase (they drove head-on into it).
  - **A car a mission placed across the road** (kept loaded, an end within 1.5 m of another lane's
    middle: h1's City Works truck on Route 404) is in the way on every lane it stands in, so
    traffic and the armoured truck stop at it. Other cars (wrecks, cars knocked about) count on
    their own lane only, so traffic gets round them instead of queueing for good, and the player's car
    on autopilot sees even a placed one on its own lane only and noses round it as a player
    would. Counting every stray car on every lane lost vigilante 0/3: the bot's rammed wrecks
    blocked its way in both lanes.
  - **Racers** move out to pass a slower car within 40 m (under 0.92 of their pace), with the
    room measured to the route's next turn.
  - **Kept bodies wait for their ground (engine, `pav_core`).** A `Keep` body (a mission's car or
    actor) over ground that has not streamed in holds still without gravity until it has; a kept
    person on foot there is not stepped. Mission actors had dropped to −17 m and a guard to −39 m
    (`pav_core/tests/regions.rs`).
  - **Vigilante's people and cars go back to the world** once their level is over (they go with
    their ground); those down are taken away out of sight or once under the ground. Dispatch
    looks wider (30-192 m, any height) after 6 s with nowhere to put the suspects (the unit up on
    the freeway).
  - **Mission tests retry like a player:** after a fail, ✕ Retry up to twice (never Skip); the
    line printed says how many.
  - **The 3★ test counts escapes over chases:** seeds 1-8 until five chases (a seed where no unit
    finds the car within 2 minutes is no chase); at least three escape.
  - Smaller: a stick tilted 0.55 or less walks (it jogged); a refused save says "Can't load this
    save"; traffic-light lenses are dark when unlit (they glowed at night in every colour).
- 2026-10-25 — **Bodies and looks** (the looks helper's calls, reviewed at the merge):
  - A look's new choices (hair, beard, accessories) come from `Rng::fork` (a stream of its own
    from the generator's state): each look draws from the main stream exactly what it did
    before, so the bots' runs keep their outcomes.
  - The new puppet fields are left out of a look's serialization while unset: older looks and
    saves keep their bytes. The new helmet kinds come after Hood, so Shardfall's loot helms keep
    their indices. Far-off people leave out parts under a pixel across (every game; orthographic
    views draw everything).
  - Helicopter sirens are a flashing light bar only: no wail, and traffic does not pull over for
    one. The air unit lights its lamps at night and its bar while it pursues.
  - A protagonist's `cap` is a baseball cap. Beards are a quarter as likely with long, bun or
    ponytail hair.
- 2026-10-25 — **M8: the frontend and the attract loop.**
  - **Attract corner:** the UI kit's attract layout puts the logo top left with the caption
    under it (PLAN draws it bottom left). "DEMO" leads the caption; "PRESS ANY BUTTON" breathes
    at the bottom right without a button glyph (as a hint it showed the on-foot map's ✕ key,
    SHIFT, in the browser). The FPS readout is hidden while the loop plays: it sat on the
    logo.
  - **What counts as a stall:** a bot without 4 m of headway for 6 s, unless something else is
    playing it: a light or a queue the autopilot waits in, a random event's own bot, a switch's
    sky-cam, a mission's cutscene, aiming in a fight, the aftermath of a fight won or a chase
    shaken off (5 s). A vignette may set its own (the chase: 10 s, backing out of tight spots).
    A cruise's `goal` must be reached (missing it is an anomaly); `toward` only heads somewhere
    (the autopilot keeps to planned roads: cruising with no goal once ran it into a closed
    lane's end).
  - **Vignettes end early** when their goal is reached, the stunt run is over, the fight is won
    or the chase shaken off (5 s later), the mission is no longer in play, or the protagonist is
    wasted or busted (3 s later). A chase is also over when it is lost: the protagonist out of
    the car, or the car boxed in for 6 s with the police within 30 m (the soak's last two
    stalls were these). Only a stall with nobody to blame counts as an anomaly.
  - **The soak's flatness** sums the vignettes' entity counts per complete loop and holds every
    loop within 10% of the first: one sample of a vignette varies with the traffic round it
    (the switch saw 48 then 58), a leak grows loop after loop.
  - **The heist excerpt starts at the jump** (`mission skip 5`): Mack at the truck at 4★, the
    sky-cam to Dez in the Okami Kaze, the broken ramp, losing the police. Skipping four
    checkpoints from the start left the truck and the bags 130 m apart once in five (skip is
    built for one checkpoint after a real fail).
  - **The dock fight** is in the open yard south of Harbor Gate Freight's warehouse (on Harbor
    Gate Road the gang stood behind the warehouse wall), with eight gang members who know where
    Mack is (`enemies alert`).
  - **Quality presets:** Low, Medium and High are the host's presets; Ultra is the host's High
    with 1.2× the traffic and crowds (Low 0.55, Medium 0.8, High 1.0). Until the player changes
    a setting the host keeps its own (phones and tablets start at Medium with dynamic
    resolution).
  - **Settings pages:** five (AUDIO, DISPLAY, HUD, CONTROLS, ACCESSIBILITY) so none passes seven
    items; "camera recentres" moved to Accessibility.
  - **Title shot:** from the Mirador Hills over Los Mirados toward downtown's towers, drifting
    east. The drone over Route 404's north end put a bare slope across half the picture. The
    clock holds at golden hour while the menus are up.
  - **The main menu was never drawn:** its card had asked for the attract corner layout
    (`small_logo`), which draws no menu, since M1; it uses the kit's title-with-menu layout now.
  - **Bodies are not solid** (`Sim::set_solid`): a fallen standing body stopped bullets and
    sight lines (the dock fight's bot stood before one, unable to shoot past it).
  - **Rumble:** the player's crashes (by impulse) and blasts near them; off with Vibration, and
    never in the attract loop.
  - **About** is five pages (GAME, SOURCE, ENGINE, MADE BY, CREDITS) so each keeps to six rows;
    "→" reads "then" (the UI font has no arrow).
  - **The UI Gallery** left the player's menus; `freeway/gallery` and the Proving Grounds keep
    it.
  - **Save from the pause menu** within 30 m of the protagonist's bed, on no mission and with no
    stars (the bed's own menu opens).
  - **Loading cards** hold the world still behind them (a still picture under the filter);
    the ground streams in at once when the card starts.

- 2026-10-25 — **M9, gameplay and city (first batch):**
  - **Traffic minds the player's driving in calm free roam only** (`Freeway::traffic_minds`:
    no mission, street job, attract loop or stars). There, a driver the player runs into gets
    out (40% square up, 35% film, 25% leave; never a mission's car, a bus or a pilot), and a
    near miss (the meter's own test: another vehicle within an arm's length at a closing speed
    over 12 m/s) makes a calm driver stop short (1.2 s) or swerve away with the horn, half and
    half. In `dev_test`'s race a driver standing in the road was run over and the bot busted.
  - **The bat** takes the fists' slot once owned (the wheel keeps eight slots): weapons.toml
    lists it after the eight (`combat::BAT`), Bang Bang Bros. sells it for $100, the HUD and the
    wheel name it. **Heavy melee:** ○ held 0.45 s after the jab swings `heavy` once a hold (the
    fists' Melee_Hook): 2.2× damage, 2.6× knock-back, 0.3 m more reach, lands at 0.36 s.
  - **Vault:** running (over 3 m/s, on the ground) at something between knee and chest height
    (0.5-1.4 m rays) presses jump; the ledge grab (already on) climbs what the jump falls short
    of. People are taller than the chest ray, so the player never vaults a person.
  - **Scenario points** are data (`peds.toml` `[[scenario]]`): benches (three seats), the food
    stalls (eating), beach umbrellas (meditating, asleep), the volleyball net (cheering),
    picnic and café tables; 30% of lingering people pick the nearest free one within 30 m.
    Which clip they play there goes by who they are, not by the sim's random generator: one
    more draw per arrival reshuffled every chase after it, and the 3★ evasion test fell from
    3+ of 5 to 0 of 5 (the bot is sensitive to the order of events; Open issues).
  - **Sirens:** L3 tapped in a police car cycles wail, yelp, off; a patrol's siren yelps within
    30 m of the listener (closing in) and wails further out.
  - **Rounds** burst the tyre they hit (within its radius + 0.12 m) or break the lamp (within
    0.3 m); traffic drives with lights on after dark and in rain, storm and fog, as the player.
  - **Camera shake** (honouring Reduce camera shake): 0.18 a shot, the rumble's low motor on
    crashes and blasts, dying away at e^-6t. **Reverb** by place: indoors 0.45, under a deck or
    roof 0.32, in the Ditch 0.3, downtown 0.14, else 0.05.
  - **Sky-cam:** 300 m up, 3.0 s in all (0.9 rise, 1.1 cross, 1.0 drop), with a map grid every
    50 m 60 m over the ground and the picture greyed while it is high (PLAN §5.6.2).
  - **Fell through:** ambient people below -30 m are removed by the per-tick sweep (the soaks
    found a few in the switch vignette each 30 minutes; the cause was not reproduced in two
    traced loops).
- 2026-10-25 — **M9, engine (first batch):**
  - `SimEvent::Fx` was declared (E4) but nothing drew it: `pav_view::fx::event_bursts` now
    draws a game's preset bursts (a dozen particles at scale 1), and a `splash` preset makes
    the game's rain splashes (positions from a hash of the tick, not the sim's generator).
  - **Auto quality is Low on a software adapter** (SwiftShader, lavapipe, WARP: `DeviceType::Cpu`)
    with a quarter-megapixel render target and dynamic resolution; the browser check's title
    drew a frame every few seconds at High.
  - `gtf perf` reports and budgets shadowed lights (≤ 4), particles (≤ 30,000) and entities
    (≤ 450) beside the old figures (PLAN §6.9).
  - Neon tubes are thicker (11 cm on landmarks, 5.5 cm half-depth on shop bands) and the tube
    that lights the wall glows 1.6 (others stay at 0.5: above it a glow becomes a light). Road
    paint is a worn white (#d2cec2); palm fronds a deeper green.
  - **Fall damage:** landing faster than 12 m/s (a drop of about 3.3 m: people fall at the
    game's 22 m/s²) costs 15 health per m/s beyond — a 5 m drop about 40, a 10 m drop about
    135, and one of about 15 m is fatal from full health with no armour (GTA's rule of thumb:
    a few storeys kill); not into water, onto a ledge or a ladder, or in a seat. (Batch 1 had
    12 per m/s, fatal from about 18 m.)
  - **First-time tips** (`tips.rs`): the first time the player is wanted, swims, holds a gun,
    has a full ability meter or stands unarmed a while, the help box says what to do, once a
    game (the save keeps which were shown).
  - **The HTML's header comment** carries the Source Information block
    (`scripts/gtf-source-information.txt`, `pack_single_html.py --header`).
- 2026-10-25 — **M9, second batch:**
  - **Vehicle effects** (the game's `Fx` events, PLAN §5.11), for cars within 60 m of the
    player: exhaust puffs (a new `exhaust` preset) every 0.1 s while a car pulls away (throttle
    over 0.4 under 8 m/s); dust (a `trail` preset) behind the rear wheels over 5 m/s on sand, dirt, brush and dirt
    paths (on the ground itself, not on a deck above it); sparks from a burst tyre's rim; spray
    and rings (`SimEvent::Splash`) where a car ploughs into the water. A fall into the water
    (not wading in) splashes too.
  - **Auto graphics quality** is the game's default: the host picks Medium on a touch screen,
    Low on a software renderer, else High (`DisplayQuality::Auto`, engine). Before it the game
    always asked for High, so the engine's choice never reached it and the browser checks drew
    High on SwiftShader.
  - **The FPS readout** reads each frame's true length, smoothed over about a third of a second
    (it was capped at 0.1 s, so a slow device read 10 FPS).
  - **Wedged cars are rescued, not removed:** a traffic car blocked 12 s where the camera does
    not see it (a long truck in the Ditch stub's turning circle, in the bug bash's traffic soak
    on seed 1) goes on rails for 8 s through the rest of its way, as distant traffic drives,
    then back on its wheels; `give_up` (30 s) stays as the last resort. The soak now reports
    `rescued` (seed 1: 2, stuck 0).
  - **A retry takes the player out of the car first** (the bug bash, h1 Smart on seed 1): a
    checkpoint's restore despawned the actors but skipped the car the player sat in, so a
    retry of the tail left the mission's own van standing in the road the truck drives, and
    the truck stopped behind it for good. The player now gets out, every actor goes, and the
    checkpoint puts them back.
  - **The mission bot tailing a car stops well back** when it stops (a light, a junction): the
    brakes, then the handbrake, 4-7 m behind it. The autopilot sent to where the car stood
    crept up to its bumper, and the follow step failed ("They spotted you.").
  - **One star is a patrol car at the road's pace** (the bug bash, h1 Loud on seed 2): a lone
    1★ unit paced the player's own speed plus 1.5 m/s, up to 29 m/s, so once on the bumper it
    held 5-27 m through every corner — the bot's getaway was tailed for 300 s and never got
    away. At one star a unit now chases at its road's limit and a quarter over (16-31 m/s:
    streets 16, avenues 20, the freeway 31), so a driver who puts their foot down gets away;
    two stars and up drive to catch, as before (PLAN's table: 1★ "try to arrest", 2★ "lethal
    force; block the car"). The escape autopilot at one star, rolling, seeds 1-8 (the four
    seeds where a unit found the car): cleared in 15-58 s, at most 34 s on its tail; before,
    15-152 s and 136 s. Driving the open road harder with a unit on the tail, and preferring
    fast roads, were tried and measured as well; they changed little (3★ from a standstill
    stayed 4 of 8) and were left out.
  - **The heist's jump loses the police** (`{ search = true }`, a new mission action): after
    the broken-ramp jump the one remaining star flashes and the search starts at the landing,
    as the mission says ("the jump shook off all but one unit").
  - **The evasion bot's boxed-in check stays as it was** (tried and dropped in the bug bash):
    it measures how long the car stays within 3 m of an anchor that moves with it, so a getaway
    car rocking against a car stopped in a one-lane street resets it (3★ on seed 1 rocked for
    234 s; Open issues). Measuring the net way made over each 8 s stretch instead got such cars
    out, but at two stars that bot then left cars it could have kept and was busted on foot
    (m2 seed 2 lost its retries), and the escape rates did not move. The 3★ rates now: rolling
    3 of 8 (session 5: 8 of 8 — M9's traffic changes, near misses, angry drivers and scenario
    points, reshuffled the chases), standing 7 of 8 (was 4-5 of 8); an A/B with the wedged-car
    rescue off gave the same 3★ results seed for seed. `the_evasion_bot_escapes_three_stars`
    holds at 3 of its first 5 chases.
  - **PLAN §7.1's commands** work as written: `teleport <anchor>` (`landmark:bank`, `spot:`,
    `at:x,z`), `heat N` (= `wanted N`), `give weapon <id>` (= `give <id>`) and `validate` (every
    content file and mission checked, the same function `tests/content.rs` asserts on).
  - **The Proving Grounds' signs** read in two lines (the system, then the `gtf` command that
    checks it) in dark letters against the sky (a `color` for district signs, engine); the
    streets and pedestrians signs stand 9 m up, over the facades and the trees. Two commands
    were wrong (`heat 3` was not a command, `vehicle_feel` takes no `test=`) and are fixed.
  - **Unseen vehicles and people are not built** (engine, `pav_view` build): outside the
    camera's frustum by more than 8 m (a low sun's shadow, a headlight's pool) or past the fog's
    end. The renderer culled them anyway, so the picture is the same — four views captured with
    and without it differ in 0 pixels (`out/m9/cull/`) — but building them cost the CPU about
    30 µs a car: downtown_street went from 5.26 ms a frame (over its 4 ms budget on this
    container) to 1.7 ms.
- 2026-11-28 (session 6) — **Cloud setup lives in a cloud environment, not in the hook.** A
  personal environment for this repository, `gtav-cco55-shardfall`, has a setup script that
  installs, before Claude starts: the pinned toolchain (rustfmt, clippy, the windows-gnu and
  wasm32 targets), the hook's packages, mingw-w64, `xwd`, Wine, wasm-bindgen 0.2.129 and the
  creature compiler. The hook and the shardfall MCP server start together, so a toolchain that
  either of them installs races the other (Log, session 6). The hook and `.mcp.json` are
  unchanged. The environment's network allows the package registries plus static.rust-lang.org,
  github.com, release-assets, raw and media.githubusercontent.com, zenodo.org and
  mocap.cs.cmu.edu (the last four are the motion and asset import tools' sources).
- 2026-11-29 (session 6) — **The frame-rate readout is off by default** (PLAN.md D11 had it on):
  52in1's covers are taken on SwiftShader, where it would read under 1 FPS, and a session shows
  each player the game alone. It stays one HUD setting away (and the gear's on touch); D11 notes
  the change.
- 2026-11-29 (session 6) — **A cash round offers the activities, not the story**: the two
  hold-ups and the Pretzel Run, each once, open from the round's start (in the story they wait
  for m1); story missions outlast a six-minute round and are not offered. The start is one of two
  places by the seed (the quay beside the Container Ramp, the beach road lined up with the Pier
  Ramp), a Kaze beside the player.
- 2026-11-29 (session 6) — **The DualSense's extras**: the light bar is the crook's own colour,
  police red and blue at three stars or more, dark red while wasted or busted; R2 resists lightly
  at the wheel (the throttle), L2 firmly (the brake), and R2 takes 52in1's `weapon` effect with a
  gun in hand; menus let both go. They go through 52in1 only and only while the player allows
  each; haptics are the game's rumbles and the touchpad's press is the map.
- 2026-11-29 (session 6) — **A round keeps the seat's crook and starts with empty pockets.**
  Switching was open, and each crook keeps a wallet: a switch to Mack scored $2,150 never earned.
  With pockets empty the HUD's cash is the score; the hospital's bill is $250 or what the player
  has (no debt), in the story too.
- 2026-11-29 (session 6) — **The page ships without `wasm-opt`.** Ubuntu's binaryen 108 wrote
  modules Chromium rejects (`--all-features`), then, with `--detect-features`, pointed
  wasm-bindgen's externref export at the function table, so the page failed as it started. A
  newer binaryen downloaded from its releases was not run (this session's permissions refused
  running a downloaded binary). The page is 19.9 MB (11.0 MB gzipped) inside 25 MiB, and
  `ready()` comes 2.2 s after `hello` on SwiftShader, so nothing needs it; `build-web.sh` refuses
  `--wasm-opt` with binaryen 108.
- 2026-11-29 (session 6) — **The covers are taken by the game itself** (`gtf capture`, the same
  game and renderer, with the moments' bots driving), not from the page in SwiftShader: the
  browser could only catch a moment's opening seconds with nobody at the controls, in fifteen
  minutes. 0: the title screen; 1: the Freeway Gap jump in the air; 2: the Pretzel sprint, later
  the three-star night under the helicopter (below).
- 2026-11-29 (session 6) — **Right-to-left text is lifted onto the kit's baseline** (egui sets a
  row's baseline by its family's first font; Noto Sans Arabic's ascent is 1.37 em, Barlow's
  1.0): every Arabic line had sat 0.37 em low, its labels on their bars.
- 2026-11-29 (session 6) — **The browser asks for the pointer lock inside the click.** A frame
  later can be after Chrome's transient activation ends on a slow GPU (seconds a frame), which a
  real two-player session showed as a page error.
- 2026-11-29 (session 6) — **`dist/GrandTheftFreeway-BX.html` committed twice this run**, not
  once as UPDATE_PLAN asked: the second commit carries the two engine fixes made after the
  first (the pad latch, the software renderer's diet), so the committed page is the code's. One
  more 20 MB page in the history was the price of not leaving a stale one.
- 2026-11-29 (session 6) — **hub-check `--settings` made to pass, by two engine fixes** (it
  had failed on SwiftShader, first recorded as timing). Measured, not guessed: a frame of the
  city took ~4 s on SwiftShader whatever the scene or the render scale's last step, Playwright's
  screenshots waited 27-33 s behind it (the check allows 30), and the game read the pads only
  in its frames, so the check's 200 ms Cross fell between two reads; a source-level trace showed
  no pad read at all for 7 s after boot while the first frames compiled. (1) The page shell reads
  the pads every 16 ms and latches a press for the next frame's every read (the first try lost it
  to the touchpad read before gilrs). (2) Auto quality on a CPU renderer targets 0.1 MP without
  outlines (frames ~2.6 s, screenshots 18-24 s; the sun's shadows off changed nothing and stay
  on). Then all ten `--settings` checks pass. Chromium here exposes only SwiftShader to WebGPU
  (lavapipe was tried as the adapter and not offered).
- 2026-11-29 (session 6) — **Two gaps from reading 52in1's retrofit guides whole, fixed.** The
  title kept the crook's colour on the DualSense's light bar; `retrofit-settings.md` asks for the
  light back on the title screen. Now every page but play and pause asks for no light and lets
  both triggers go (the title, the front menus, the loading cards and the attract loop, whose car
  had stiffened R2 with nobody playing; `a2f3d89`, the frontend test checks both). And
  `hub:controls` now names the controller, "gamepad to play", in 159 of its 160 characters
  ("F to take a car", as the session's how-to says; `fa13e1b`). The stats' names (4-16
  characters), the moments' lengths and goals and every other rule of the six documents held.
- 2026-11-29 (session 6) — **The line book is about 30,300 characters, the radio's DJs and news
  anchor included.** UPDATE_PLAN §5.2's size budget: the book "near 30,000 characters", so that
  the page stays within 25 MiB once the hub adds all 79 languages, with the radio's long talk left
  out only "if it runs long". Measured rather than taken from the rule of thumb (about 2 KB per
  1,000 characters, which assumes short ids): each language repeats every id (31 kB of ids for
  this book), and 52in1's own nine translations (`assets/lang/*.json` at `aceeac6`) average 1.63
  bytes of text per English character (es-419 1.25, fr 1.27, pt-BR 1.22, id 1.03, zh-Hans 0.99,
  ar 1.93, ru 2.03, hi 2.46, bn 2.51), about 1.6 across the 79 languages' scripts. An estimate at
  1.9 bytes first kept the radio out; the measured figure brought it in: the DJs' lines on the
  radio card and SPNN's intros, headlines, sign-offs and call-ins (92 lines, 5,161 characters,
  `5bc09ca`). The book is 974 lines, 30,282 characters (30,422 with every plural form): about
  80 kB a language, the page with all 79 about 24.2 MiB of the 25. SPNN's ads (brand parody) and
  its live traffic and weather reports stay English flavour, as the billboards do; they would
  pass the hold. If the hub's pass ever finds it over, languages.md's answer is the first set
  first.
- 2026-11-29 (session 6) — **52in1's page leaves out the wasm's function names** (`build-web.sh
  --no-names`: `wasm-bindgen --remove-name-section`, used by `gtf-hub-package.sh`): 889 KB off
  the page (19,909,002 → 19,019,521 bytes; the wasm 37.6 → 32.2 MB, 11.09 → 10.42 MB gzipped),
  room for the translations above. A crash still reports its message and file:line; only the
  functions' names on the way are lost. `dist/` keeps them (the dist profile's crash reports).
  The 9.3 MB of data the wasm carries includes other games' content (Shardfall's affixes, the
  Pavilion plaza) and a 2 MB motion-capture set: cutting them is an engine change for later
  (Open issues).
- 2026-11-29 (session 6) — **`2.jpg` is the plan's three-star night under the SPPD helicopter**
  (UPDATE_PLAN §5), taken with the game's `photo` command: the escape moment at 23:30 with three
  stars, 16 s without moving, the cruisers and officers closing in on the Kaze, the helicopter
  overhead under the moon, from a still camera in the road ahead of it (`c33b7d2`; three renders
  byte-identical). The chase camera had faced away from the pursuers, the moment's bot left them
  behind, and the attract loop's frames carry the demo card; the Pretzel sprint was the cover
  until then. The covers now run day, golden hour and night.
- 2026-11-29 (session 6) — **`dist/GrandTheftFreeway-BX.html` committed three times this run**,
  not once as UPDATE_PLAN asked: `021cbda` (a slip, with the docs), `08945c7` (the pad latch and
  the software renderer's diet) and, at the very end, the final code (the radio's lines from the
  book, the HUD's centred lines between the corners, right-to-left runs by script; it boots in
  2.1 s and reaches its title at 90 s on SwiftShader with no errors, `out/u9/dist-title.png`,
  looked at). "Once" could not be had back without a force-push, which CLAUDE.md forbids; a
  committed page that matches the code was worth one more 20 MB page in the history.
- 2026-11-29 (session 6) — **The HUD's centred lines wrap between the bottom corners**
  (`db09d45`, pav_kit). The objective (1,100 px) and the subtitles (1,240 px) were centred without
  regard to the corners: a long objective ran under the minimap's vitals and onto the vehicle
  card's line (a DJ's line on the radio card sat on the same row; seen while checking the radio in
  the test languages). The layout keeps the corners' edges where they reach the bottom band, the
  lines wrap inside the room between (never under 480), and the vehicle card keeps right of that.
- 2026-11-29 (session 6) — **A right-to-left line keeps to one script per run** (`9843ec4`,
  pav_kit). A run with Arabic letters is drawn from the face's twin, whose Latin letters are
  wider: "Boulevard." in an Arabic DJ line measured 248.6 px on the face and drew 308.4 px on the
  twin, past its 256 px wrap and the screen's edge (measured with a debug print, since removed).
  Latin names and numbers now draw on the face, as wide as measured.
- 2026-11-29 (session 6) — **The game went onto 52in1 at the owner's word.** The goal had said
  never to ingest ("the owner does that"); after the run the owner asked in this session to add
  it directly once it met 52in1's protocol. It went in by 52in1's own CLAUDE.md: `pnpm ingest`,
  the game and its catalogue text translated as they came in (Sonnet 5.5 at medium, the first
  nine languages, never Opus), its PATCH-NOTES line, `pnpm test` on Node 24 (`.node-version`;
  `/opt/node24` here), a push to its `main` (which deploys) and the Workers Builds check read
  through the Cloudflare API (GitHub's check runs are out of this session's tools). The hub's
  own `--lines` check, new on 52in1's main that morning, ran too.
- 2026-11-29 (session 6) — **The owner chose to leave the goal's two flagged terms as they are**
  (asked at 12:12 UTC): the game stays on 52in1 (`3ef2a077`), and `dist/GrandTheftFreeway-BX.html`
  keeps its three commits on the branch, with no rewrite or force-push. The goal's stop check
  will keep naming both until the goal is closed or edited.
- 2026-11-29 (session 6) — **Session 6 goes into `main` at the owner's word, as one squashed
  commit.** PRs #1 and #2 went in by merge commits, but the repository no longer allows them. A
  rebase merge would replay the branch without its merge commit `d74f25e` (the engine update)
  and the 24 conflicts resolved in it; a squash puts the branch's tree into `main` exactly. The
  branch's 78 commits keep their hashes on PR #3 (`git fetch origin pull/3/head`; GitHub deletes
  a merged branch here, as the repository is set to): the hashes this file and the docs cite for
  session 6, and the `engine:` commits for the offer upstream, are found there. `main` gains one copy of
  `dist/GrandTheftFreeway-BX.html` (the final one), not three. The owner cleared the goal
  (`/goal clear`) before asking, so its stop check no longer runs; the PR's check-ins are
  cancelled.

- 2026-11-29 (session 6, after the merge) — **Codex's five findings on PR #3, checked against
  `main`: all real.**
  - Three are the game's and are fixed. Each has a test that fails on the old code.
    - The six moments counted as story in completion, so the story stopped at 8 of 14
      (`2d44559`).
    - A cash round's phone could start a story mission. Its forced switch then counted Dez's $350
      as cash earned (`ae832d3`).
    - Ghosts on foot vanished while this player drove (`002a0ff`, engine). A riding hero isn't in
      the frame, and the ghosts copied it from there.
  - Two are in upstream's shared-world rounds (`pav_app::coop`): the viewer is lost after
    `game_travel`, and presses are dropped on frames that run no tick (above 60 Hz). This game
    never runs a shared world, so they are written up for upstream (ENGINE_ANALYSIS.md §6b), not
    fixed here.
- 2026-11-29 (session 6, after the merge) — **Phones and tablets play with an on-screen
  controller.** The owner found that on a Galaxy S25 the game only played its attract loop, with
  no way to play. PLAN.md §5.8 had touch screens watch the loop (`TouchMode::AttractOnly`), and
  the owner's ask replaces that.
  - The engine's own touch controls are Shardfall's (skills, auto-attack) and don't fit this game.
  - A hook game that plays fully on a controller gets a controller on the screen instead
    (`TouchMode::Pad`, `pav_kit::touch_pad`): every button with the prompts' glyphs, a floating
    stick for each thumb, taps on the kit's tap targets for the UI, and a press never lost
    between frames.
  - The kit keeps its HUD and pages clear of the pad. Sideways they sit between the thumbs.
    Upright they sit above the pad, and a narrow screen sizes the kit by its width (width / 610).
  - `hub:tags` takes `touch` in place of `third-person` (five at most), and `hub:controls` ends
    "gamepad or touch to play" (160 characters).
- 2026-11-29 (session 6, after the merge) — **A new build of the game goes onto 52in1 in place.**
  `pnpm ingest` never overwrites: it would have added `Grand-Theft-Freeway-BX-2.html`, a second
  tile. So instead:
  - The page replaces `games/Grand-Theft-Freeway-BX.html` under its own name, keeping its slug,
    votes, date and covers.
  - Its game-translations block is carried over line by line where the English is unchanged (974
    of 974 this time). `translate.mjs --games` then finds nothing to send.
  - `--catalogue` re-translates the changed text.
  - A record for the build goes into `data/import-registry.json`.

  docs/gtf/HUB.md → *The package* has the steps.

## Open issues
- **52in1 (2026-11-29):** the page ships without `wasm-opt` (binaryen 108 breaks it; a newer
  binaryen is for a session that may run one). On SwiftShader the city still draws at under a
  frame a second; every 52in1 check passes there, but a real GPU is the player's case.
- **Small things seen while making the covers:** shell casings are dark cubes, and one passing
  the lens reads as a big black square (a moment's hold can freeze one there); the freighter
  reference view puts the player in the water (a developer still, its help tip says so).
- **The evasion bot is sensitive to the order of events:** one extra random draw elsewhere
  reshuffled the chases and the 3★ test fell to 0 of 5 (the getaway car boxed in by cars pulled
  over for the sirens, then shot at). It passes as committed; a sturdier unstick (shove through,
  bail out sooner) would make it robust.
- **SwiftShader draws the browser build at 0.1 frames a second** (frame 9-16 s at 960x540, even
  at Low on the software adapter); the sim keeps to 0.1-4.5 ms a tick. The browser checks
  wait on log lines with long timeouts; a real GPU is unaffected.
- **VFX not done:** heat haze on the freeway at noon (PLAN §5.11's list; exhaust, dust trails,
  rim sparks and water splashes came in M9's second batch). There are no money pickups to
  sparkle (cash goes straight to the wallet), and broken glass throws dust, not shards.
- ~~Roam soak (900 s, seed 1): one car gave up stuck at a dead-end keyhole turnaround~~ fixed in
  M9: cars wedged out of view are put on rails through it (Decisions → M9). The bug bash's
  roam soaks on seeds 1-3 pass with no stuck car; AI crashes 0-2 per 900 s.
- Evasion bot at 3★ (`evasion_rate`, M9's bug bash): rolling 3/8 (it was 8/8 in session 5;
  M9's traffic changes reshuffled the chases), from a standstill 7/8 (it was 4-5/8). The ones
  lost are shot after long tails or boxed in early, and one (seed 1, rolling) rocks for minutes
  against a car stopped in a one-lane street, its boxed-in check reset by every rock. The test
  holds at 3 of its first 5 chases. Tried in the bug bash and dropped (Decisions → M9): driving
  the open road harder with a unit on the tail, preferring fast roads, and a boxed-in check on
  net progress (it got the rocking car out, but at 2★ the bot was then busted on foot).
- **The death camera after a fall beside a building** can sit against the wall (the WASTED
  card over a close view of the facade, `out/m10/ui/live_09_wasted_b.png`); the card reads, the
  view is just dull.
- Vigilante: getaway cars take turns at 1.375 times the safe speed (only the autopilot and cars
  with a goal are held to it), so on a winding route the bot rarely closes in and a long chase
  is what costs a run (seeds 1-3 win since the placed-car rule; seed 6 of 1-8 ran out level 3's
  clock in session 5's first measure). M9: hold runners to the turn speed too, or ram sooner.
- ~~**Free roam's tip while wanted**~~ fixed in M9: free roam's objective reads "Lose the
  cops." while wanted, and the first time the police are after you a tip says how.
- ~~**Art notes from the landmark captures**~~ fixed in M9: the palms' fronds are a deeper green
  (no lime glow at night), the crosswalk paint a worn white, the neon tubes thicker and the
  wall-lighting tube brighter, and traffic drives with its lights on after dark
  (`out/m9/art/sheet_sunset_row_neon.png`).
- **Captures in one `gtf repl` session keep the renderer's particles across `load`s:** rain
  streaks from a storm capture showed in a later overcast one (each capture advances the
  particles by one frame). Capture rain-free scenes in a fresh session; the game itself is
  unaffected.
- **Helicopters (the looks helper):** the canopy is opaque, so its crew cannot be seen; the
  searchlight's spot on the ground was not identified in a capture (only its origin moved to
  the body's lamp). (Fixed in M9: the helicopter's own control help replaces a car's.)
- ~~**The UI Gallery** in the player's menus~~ fixed in M8 (`freeway/gallery` only).
- DualSense button mapping through gilrs on the user's Windows machine (a user check).
- Dense traffic can lock a junction box into a queue that never clears (why missions thin
  traffic). M7/M9: give way by arrival order inside the box, or let the tail re-route.
- `dev_test` takes the bot about 395 s of game time (long drive legs at a safe pace); the whole
  missions suite runs in about a minute in the dev build. M7's missions should keep drive legs
  short or use `traffic` thinning.
- ~~**Perf depends on the container.**~~ Margin in M9: on session 5's container downtown built a
  frame in 5.26 ms (budget 4) until the view stopped building the vehicles and people the camera
  cannot see; now every view builds a frame in at most 2.15 ms and ticks in at most 2.33 ms.
  (Sessions 2-4 measured downtown at 2.8-5.4 ms a frame on different containers: judge perf
  changes by A/B on one machine.)
- **Earlier evidence is not on disk.** `out/` is ignored by Git and containers reset, so the
  M0-M6 captures, filmstrips and soak JSON cited above are gone. M10's final verification
  re-runs the D1-D13/D16 commands and looks at fresh captures.
- ~~**About screen wording**~~ fixed in M8: the credits name the motion libraries (and, since
  M9, the CMU database). (The billboard now reads
  FREEWAY FM 104.04 and the Big Wheel exists: both fixed by the landmarks merge.)
- **Bot test time:** each story mission takes the bot 1-5 minutes of game time, so the
  `story_*` tests are ignored (run them in release, in parallel).
- **The 52in1 page's room for every language is about 0.8 MiB** (session 6, Decisions): the
  line book's long ids cost nearly as much per language as its English. Ways to more room, each
  for a later session: shorter ids before the game is published (translations are filed under
  them); leaving other games' content (Shardfall's, the Pavilion plaza's) out of
  `grand_theft_freeway`'s wasm, an engine change (9.3 MB of data in the wasm); `wasm-opt -Oz` with
  a binaryen newer than 108. SPNN's ads, traffic and weather can join the book once there is room.

## Log
- 2026-10-17 — Planning: engine studied at `0098196`; measured starter bot (3/3 wins), Drift Circuit
  6,886 ticks/s, pavilion world 649 ticks/s with 8,200 instances / 2,025 draw calls / 483k triangles /
  64 lights; single-file web build 3 min 06 s → 11.2 MB, boots in headless Chromium with the egui HUD
  visible; `scripts/vendor-engine.sh` tested on a throwaway clone (1,359 files; starter tests 4/4
  pass in the vendored tree). PLAN.md written.
- 2026-10-17 — Independent plan review (27 findings) verified and applied; `scripts/web-check.mjs`
  gained ordered `until:TEXT:TIMEOUT` steps (tested: a pass and a timeout failure).
- 2026-10-17 — **M0 done.** Engine vendored at `0098196` (`689142b`); engine baseline
  `cargo test --workspace`: 66 suites, 455 passed, 0 failed, 2 ignored. E1 (`9bd019a`): game and
  tool registries, `pav_tools::cli::{Cli, run}`, `pav_app::main_with(AppConfig)`. `gtf_game` +
  `gtf_app` (`2bf7495`): `cargo test -p gtf_game` 2/2 (every `freeway*` scene builds and steps;
  snapshot/rewind/replay exact). `gtf capture` of the lot looked at (`out/m0_lot.png`). Native
  window under Xvfb + lavapipe (`scripts/smoke-gtf.sh 15`): boot complete in 4.2 s, sim 60 tps,
  egui HUD and the lot visible (`out/smoke-gtf/screen.png`). Single-file web build
  (`scripts/build-gtf-web.sh`, 3 min 37 s): `dist/GrandTheftFreeway-BX.html` 11.2 MB (wasm 27.9 MB,
  8.3 MB gzipped); headless Chromium (`web-check.mjs --expect "boot complete" --expect "scene
  'freeway'"`): boots in 0.6 s, scene `freeway`, HUD visible (`out/web-m0/start.png`).
- 2026-10-17 — **M1 done.** E2/E3/E4/E6 (`40772ce`); E8 part 1, E12, E13, E14 (`b5de689`);
  `gtf_game` frontend, orbit camera, weapon wheel, settings, UI gallery (`7686717`); E5 `pav_ui`
  (10-foot kit on egui: Anton + Barlow Semi Condensed under OFL, procedural pad glyphs per device,
  HUD, radar and map from the `MapImage`, screens, moments, weapon wheel, phone, offscreen render)
  wired into `pav_app` (overlay, pointer → `ui.*`, gear, FPS readout) and `capture hud=true`.
  Tests: `cargo test -p pav_core -p pav_world -p pav_ui -p pav_view -p gtf_game` 360 passed,
  `cargo test -p pav_tools --lib --test ui_hud --test asset_errors` 54 passed; clippy clean.
  Captures looked at: `gtf` REPL `load scene=freeway/gallery` + `capture hud=true` at 1920×1080 and
  960×540 (`out/m1/gallery_*.png`: title, menu, map, HUD, cards — legible at both sizes). Native
  window (`scripts/smoke-gtf.sh 25 --scene freeway/roam`, Xvfb + lavapipe): boot complete in
  1.5 s, the FPS readout (software rendering, so red), money, radar with the city map, vitals,
  objective with a keycap glyph, the generated city (`out/smoke-gtf/screen.png`).
- 2026-10-17 — **M2 done.** E14 regions + `pav_world` (terrain, Route 404 + ramps, The Ditch, lane
  graph, signals, walk tiles, cover, dressing with `LIB/gtf_city`), Paloma Bay + the Proving
  Grounds, E7 merged (`97bfc96`: sky, weather, night lights, facade windows, static culling),
  facades by style (`609dcab`), the game's look in `world.toml` (`44ab6af`), `gtf lanes` + the
  city determinism test (`58af7f7`), the web pointer-lock crash fixed (`832b694`). Acceptance:
  city digest identical over two builds (1152 chunks); lane network one strongly connected
  piece; `freeway/tour` 10.6 km at 40 m/s with no holes, <= 146 active / 0 dormant chunks
  (filmstrip `out/m2/tour_filmstrip.png`, golden hour into dusk); `hills_vista` shows the
  district; `gtf perf view=all` within budget (downtown 1.51 M triangles); every view at 11:00,
  18:10 and 22:30 (`out/m2/sheet1.png`, `sheet2.png`; changed after looking: the docks view's
  eye, noon's contrast and smog line, the lit/ACES look); the web build boots into the city with
  the HUD (`out/web-m2/fixed_*`). Tests: pav_world, gtf_game, pav_tools store + store_rooms,
  pav_render + pav_view (46), WGSL in Tint; clippy clean on the touched crates. Carried: street
  lamps are dark at night (props need a night glow), mesh LOD (E7 helper); pier deck and Big Wheel
  (M7).
- 2026-10-17 — **Session 1 ends (handoff).** After M2: on-foot camera (`600975f`), radio skeleton
  (`1da78ce`), pedestrians + E11 low detail (`44f379d`), ambience (`fcf0e72`), on-foot combat
  (`ab0af1d`), E9 vehicles v2 merged (`06b7a62`), E7 night glow + mesh detail merged (`cbff7b1`).
  `HANDOFF.md` lists the state, the next steps in value order and the known issues.
- 2026-10-17/18 — **Session 2: M3, M4, M5 done.** Driving (`146240c`), traffic and the soak
  tools (`f554c62`), `LIB/gtf_vehicles` (`a8fa7f5`), heat, police, Wasted and Busted
  (`d63b142`), cover and grenades (`ce2281e`), WORKSHOP clips (`87bf78b`), the police and the
  evasion bot (`f27969e`), armed opponents (`ad6e362`), clips wired, drive-by, respray
  (`f0d5e2e`), `LIB/gtf_weapons` (`e889af5`), guns in hand (`e76ff72`, `2f8599a`), the map's
  edge, turnarounds and the looping freeway end (`4e8de11`, `3b1bb09`, keyholes in `fec29af`),
  population that never falls through the world and safer traffic (`5d15c3c`), view build time
  (`pav_view` mesh tally, far wheels), the camera's shoulder out of walls. The roam soak found
  every fall-through and most traffic faults: a heli wrecked on a tower falling through an
  unloaded chunk, wrecks with drivers that never slept, shaken cars kept on physics off the
  loaded area, parked cars straddling a chunk border, police rails cutting through houses,
  U-turns bulging into buildings, kinematic cars launching others, traffic flowing through the
  freeway's barrier. Evidence as in the milestone entries above; captures in `out/m3`,
  `out/m5`; soak JSON in `out/soak`.
- 2026-10-18 — **M6 done; session 2 ends (handoff).** Engine: district spots and
  `VehicleInput.grip` (`bf15e85`); game: missions (DSL, validator, runtime, bot), protagonists,
  phone, shops and saves (`e1d2832`); the tests, `docs/gtf/MISSIONS.md` and the fixes made
  after looking at the captures (this commit). Evidence in the M6 milestone entry; captures in
  `out/m6/` (not committed). `HANDOFF.md` rewritten for the next session (M7).
- 2026-10-18/19 — **Session 3: environment check** (no code changes). The container was ready:
  toolchain 1.98.1 with the wasm32 and windows-gnu targets, wasm-bindgen 0.2.129, the
  SessionStart hook's packages and debug `pav`/`gtf` built, lavapipe, mingw + Wine (a
  cross-built `.exe` runs), Node 22 + Playwright + Chromium (`scripts/check-wgsl.sh DIR` compiles
  WGSL in Tint), the shardfall MCP server connected. `cargo fmt --all --check` clean;
  `cargo test -p gtf_game` 98 passed, 8 ignored (3 min 40 s); host clippy `-D warnings` clean for
  `gtf_game` and `gtf_app`; wasm clippy fails (Open issues); release `gtf` built cold in 9 min
  51 s; captures of `freeway/dev`, `freeway/roam` and `freeway/view/downtown_street` with the HUD
  looked at; perf as in Open issues. Notes for later sessions: the MCP server's
  `cargo run -p pav_tools --bin pav` resolves features differently from the hook's combined
  `pav` + `gtf` build, so it compiles the dependency graph a second time at startup (a few
  minutes, harmless). A worktree must not share the main tree's target dir: path crates hash
  relative to the workspace root and `pav_core`'s build script bakes in `CARGO_MANIFEST_DIR`, so
  the worktree's build overwrites the main tree's artifacts. The fix is `cargo clean --release -p`
  for the ten workspace crates, then a rebuild.
- 2026-10-24 — **Session 4: environment check and gap inventory** (no game code changed).
  Toolchain 1.98.1 with the wasm32 and windows-gnu targets, wasm-bindgen 0.2.129, lavapipe
  (llvmpipe, LLVM 20), mingw + Wine 9.0 (a cross-built `.exe` runs), Node 22 with Playwright
  1.63.0 and Chromium 153 (a WebGPU adapter with `web-check.mjs`'s flags), Xvfb, ImageMagick,
  25 GB of disk free. `cargo fmt --all --check` was clean. Wasm clippy fails on the same three
  `pav_tools` lines (Open issues). The release `gtf` built cold in 6 min 33 s. `gtf perf
  view=all` passes all ten views (Now). The debug `gtf` captured `freeway/dev` with the HUD,
  and the capture was looked at: the Proving Grounds' signal station sign, traffic, the
  minimap and the prompts. The shardfall MCP server timed out at startup, so `.mcp.json` now
  runs `gtf mcp` (Decisions). Two read-only audits of the code against PLAN §2, §5 and §9 gave
  **Remaining work**. `HANDOFF.md` now has a shorter `/goal` prompt.
- 2026-10-24 — **Radio (M7, D10 part).** Per-genre music, idents, SPNN's program with
  heat-aware traffic, DJ cards, scanner chatter and the mix (commits `63c64c0`…`b9593dd`).
  Listened with `gtf audio_capture` in a car at 60 s into each station (`radio seek 60`), SPNN
  from its sounder, a DJ break and two stars of scanner: in-band tempo equals each song's
  (107, 92, 161, 95, 73 BPM; raw autocorrelation 184 and 80.5 for boom-bap and surf before
  folding), swing boom-bap 1.82 on sixteenths and smooth 1.91 on eighths against 1.00 for the
  straight genres, the radio's own spectral centroid 639-2065 Hz by station (surf was 5.6 kHz
  until its snare got a band-passed crack), SPNN's beat strength 0.06 (music 0.46-0.88) at
  4.8 syllables/s; peaks ≤ 0.32, no clipping. HUD captures looked at: SPNN's and dispatch's
  subtitles, the DJ card (its line now wraps in the corner instead of running into the
  objective). Cost: 2.5-4.3% of a core per station, 1.0% for talk (native release).
- 2026-10-24 — **The story missions (M7).**
  - **Written and passing:** m1-m3, s1-s3, h0 and h1 in both approaches. Each was traced with
    the bot step by step until it won on seeds 1-3. Commits: `d1c6300` engine (ramps, avoiding
    routes, `play seeds cmd`), `05f651c` game, `dfb3ecf` content, `67ab73c` docs.
  - **Merges:** the radio branch (`d9e3f7c`; 585 tests green on the merged crates) and the
    landmarks branch (`2451340`; conflicts in `views.toml` and `anchor.rs` resolved by keeping
    both sides).
  - **Re-tested after the merges:** the landmarks changed the ground under several missions:
    - the diner lot's low walls;
    - cars parked at the warehouse;
    - s2's yard, which now really exists;
    - s3's showroom.
  - **Fixes:** the bot learned to walk round cars, see low walls, leave cover and drive out of
    yards; s2 moved into the yard; s3 now leaves through Luxe's window. Commits `123445d`,
    `753bff6`, `c2d0a77`, `e8b34e5`.
  - **Store index** regenerated twice: for `LIB/gtf_weapons` and the WORKSHOP clips, then the
    landmarks' 30 props and a material.
  - **Disk:** the 38 GB allowance ran out once while a test build linked. The finished helpers'
    worktree `target/` dirs and stale test executables were deleted. The landmarks helper's
    baseline binary was deleted with them (it lived in the shared scratchpad), so its last perf
    A/B is best-of-2.
- 2026-10-24/25 — **Activities (M7).** The stunt jumps with district `[[prop]]`s (`3fa1a6c`,
  `e461db2`, `bd65cb0`), the Lost Shields and the gold Kaze (`dcfbf94`, `8ad20f1`), the race
  and the hold-ups as missions (`1ffb533`, `862400c`, `ca1dfef`), vigilante and two random
  events (`93a8a2d`, `bbed66b`), their bot tests (`c56a858`), the STATS card (`bd3bbf9`).
  Evidence in Remaining work → Activities.
- 2026-10-25 — **The §7.8 suites and the landmark captures** (`c2f3fa5`; fixes after looking:
  `01bbca8`, `4a9f866`, `7403f2d`), and **bodies and looks** merged from the looks helper
  (`a58c775`: `dc0ea9b`, `78b1b3f`, `14730f2`).
- 2026-10-25 — **M7 done.** The acceptance run on the merged tree found what it was for:
  - **Fixes:** kept bodies hold still over ground not yet streamed in (`6108b09`, engine);
    a placed car blocks every lane it stands in, the autopilot reads its own copy of the lanes,
    vigilante's spawn band widens when nothing fits (`e3df80a`); a mission started away from
    its scene streams the ground in before putting the player down, and a waiting driver is
    seated when its car wakes (`bd2b6db`).
  - **Rates at the final traffic rule** (release, seeds 1-8): h1, s3, the grind, the gas
    station and the race 8/8 each; evasion rolling 8/8 and standing 5/8; vigilante 3/3 on
    seeds 1-3.
  - **Acceptance** as in the milestone entry: 27/27 story runs, 9/9 activity missions, 9/9
    street activities, the whole game by the bots to 98.0%.
  - **Workspace tests (release, `bd2b6db`):** run crate by crate (`cargo test --workspace`
    resolves features again and duplicates every artifact, more than the disk allowance holds):
    pav_audio, pav_ui, pav_render, pav_world, pav_app and gtf_app together, pav_tools's lib
    and 22 suites one at a time (their binaries removed after each): 202 passed, 0 failed, 6
    ignored; pav_core 313 passed; gtf_game 147 passed, 25 ignored (the long bot suites, run
    above); pav_view 47 passed, 1 ignored. `cargo clippy -p pav_app -p gtf_app --target
    wasm32-unknown-unknown -- -D warnings` clean.
- 2026-10-25 — **M8 done** (`5185f23`, `725c06c`, `dad4cd7`, and the fixes in `b77fe2e`): the
  title, menus, settings, About, intro and loading cards, the attract director with its seven
  vignettes, touch = attract only. Acceptance in the milestone entry: `frontend.rs` 16,
  `attract.rs` 8, 30-minute attract soaks clean on seeds 1 and 2, the desktop and phone browser
  flows. The soaks found two pursuit stalls (boxed in; out of the car) and a switch vignette
  whose entity count wandered between plays: a lost chase now ends the vignette, and the soak
  judges entities per complete loop.
- 2026-10-25 — **M9, first batch** (`6d0797b`, `589bca1`, `3365175`, `b77fe2e`, `2164b80`;
  Decisions → M9). Checks before the push (release): gtf_game 171 passed, 0 failed, 26
  ignored (the long bot suites); pav_app, pav_view, pav_ui, pav_world and pav_render 109
  passed, 0 failed; pav_tools's lib and 22 suites one at a time 119 passed, 0 failed; clippy
  `-D warnings` clean on every touched crate; fmt clean. The scenario points' first version
  drew one more random number per arrival and the 3★ evasion test fell to 0 of 5: the clip
  now goes by who sits there.
- 2026-10-25 — **M9, second batch** (the commits after `3346f6f`; Decisions → M9): vehicle
  effects and water splashes, Auto quality, the FPS readout's true frame time, high falls that
  kill, the view no longer building what the camera cannot see (downtown 5.26 → 1.7 ms a
  frame), PLAN §7.1's commands, the Proving Grounds' signs, and the art, audio and performance
  passes with their captures. Checks before the push (release): gtf_game 173 passed, 0
  failed, 26 ignored; pav_core 313 (its lib and 33 suites, one at a time); pav_app and pav_view
  73; pav_world 13; clippy `-D warnings` on pav_core, pav_app, pav_view, pav_world, gtf_game
  and gtf_app, wasm clippy and fmt clean.
- 2026-10-25 — **M9's bug bash** (`19f0a0a`, `d3df786`, `9521985`; Decisions → M9): round 1
  on five seeds failed h1 Smart seed 1, h1 Loud seed 2 and the Pretzel Run seed 2, and a traffic
  car wedged in the seed 1 traffic soak. The fixes were a retry that takes the player out of the
  car, the tail that stops well back, a one-star patrol car at the road's pace, the jump's search
  and wedged cars rescued. Round 2 won everything on seeds 1-5. A third change (the evasion
  bot's boxed-in check on net progress) was measured, made m2 seed 2 busted at two stars, and
  was dropped before it was pushed.
- 2026-10-25 — **M10 done.** The web build (14,187,564 bytes) and the Windows zip (27,522,262
  bytes) were built from the final tree.
  - The browser checks: the sim's time downtown (mean 2.58 ms a tick, budget 8), and the
    desktop and phone flows.
  - The Wine smoke test: boot in 9.1 s, the title, the attract loop.
  - The final verification (`out/final/exits.txt`, every step exit 0):
    - fmt, WGSL, workspace clippy and wasm clippy;
    - 737 tests passed, 0 failed;
    - perf within budget at all 37 views;
    - soaks traffic ×2, peds, roam and attract ×2.
  - Fresh captures, looked at: the night heat (`out/final/heat/`), the Proving Grounds
    (`out/final/d16/`), the browser (`out/final/web_*`), Wine (`out/final/wine/`).
  - A scratch 4★ chase showed a roadblock with a spike strip.
  - Docs: the engine analysis's numbers recounted, and REFERENCE.md for the signs and the
    unseen culling.
  - Then `dist/GrandTheftFreeway-BX.html` was committed, both files were sent, the PR
    description was brought up to date, and the final report was given in chat.
- 2026-11-28 — **Session 6: environment check** (no game or engine code changed). In a fresh
  container, three things broke the tools:
  - **A half-installed toolchain.** The SessionStart hook's `cargo build` and the shardfall MCP
    server's `cargo run` both made rustup install 1.98.1 at once. The installs collided
    (`detected conflict` on the windows-gnu `rust-std`) and left only rustc and rustfmt: the
    hook failed after 13.5 s, nothing was built and the MCP server closed. Reinstalled with
    rustfmt, clippy and the windows-gnu and wasm32 targets; a cloud environment now installs it
    before Claude starts (Decisions).
  - **Wine and TMPDIR.** The image now sets `TMPDIR=/tmp`, and Ubuntu's Wine 9.0 aborts at
    startup (`free(): invalid pointer`) whenever TMPDIR is set: Debian's private wineserver
    directory code frees the variable's string. `scripts/smoke-windows.sh` unsets it.
  - **The Chromium wrapper.** The image's headless shell is now a Chrome 158 build behind a
    wrapper that drops `--use-angle=swiftshader` unless `CHROMIUM_KEEP_GL_SWITCHES=1`. Without
    the switch the WebGPU device is lost ("Destroyed") as the game first draws, in Playwright's
    own Chrome 153 too. `scripts/web-check.mjs` sets the variable; `scripts/check-wgsl.sh` draws
    nothing and passes either way.
  - **Installed:** mingw-w64, x11-apps (`xwd`) and Wine 9.0 (`scripts/setup-linux.sh`);
    wasm-bindgen 0.2.129 (the release binary, SHA-256 checked); the creature compiler (`npm
    ci`; its 6 tests pass).
  - **Checked** (captures in `out/envcheck/`, looked at):
    - debug `pav` + `gtf` built cold in 4 min 44 s; `gtf mcp` answers `initialize` and lists
      86 tools;
    - `freeway/dev` captured with the HUD on lavapipe; the native window under Xvfb boots in
      3.4 s and plays the attract loop;
    - fmt clean; WGSL 7/7 in Tint; clippy `-D warnings` on gtf_game and gtf_app (all targets)
      and wasm clippy clean; gtf_game 174 passed, 0 failed, 26 ignored;
    - the web build is byte-identical to the committed `dist/GrandTheftFreeway-BX.html`
      (SHA-256 `f309a6a4…`); in headless Chromium it boots, shows the title at 90 s and starts
      the attract loop at 431 s;
    - the Windows build (4 min 14 s): the game boots under Wine in 5.4 s and plays the attract
      loop; `scripts/smoke-windows.sh` boots `shardfall.exe` in 0.8 s.
  - **The next phase planned** (`UPDATE_PLAN.md`), from reviews of upstream Shardfall at
    `d199a74` (34 commits since the pin) and of 52in1 at `37e2d82` (its `lib/hub/`
    specifications, checkers and a census of the wall).
    - A trial merge, replaying upstream's changes on the vendoring commit and merging into this
      branch, found 24 conflicting files.
    - Today's page fails 52in1's catalogue checker with 10 errors: `<meta charset>` at byte
      1,958, no `hub:` tags, the icon `data:,`.

- 2026-11-29 — The engine update and the 52in1 release (U0–U6, `UPDATE_PLAN.md`), decided
  without escalating:
  - **Upstream's gearbox tests** (kept by the merge) assumed upstream's torque gearbox; under
    vehicles v2 the brake pedal reverses once stopped and reverse has half the push, so two tests
    lift the brake before the stop and back up for longer. The car model is unchanged.
  - **Fixes found on the way**: a sleeping car with an idle driver stays asleep only while
    upright and dry (impulses had piled up on its body); stunt ramps are off the walk map
    (pedestrians stood on the container ramp); Create + Options stay masked until let go; a hook
    game's rumble reaches the pads in the browser (it was dropped); two displaced doc comments.
  - **`tools/list` budget**: our merged args are paid for by shorter help for Shardfall's ARPG
    tools; `capture hud=` stays an alias of `ui=` without a schema entry.
  - **Perf**: freighter and pier_night tick 0.07–0.08 ms slower than U0 (paired runs), far inside
    the budget; accepted rather than chased.
  - **The line book is several files**: `content/freeway/lines.toml` holds the language, the
    names and the brief; `content/freeway/lines/<area>.toml` the hand-written lines (four agents
    worked on areas at once); lines from data are made by each data module's `add_lines`. The
    game gives text in reading order (`tr!` = `lines::logical`) and the UI kit does the
    right-to-left layout, so markup (`~y~`, `~btn:r2~`) survives every language.
  - **E15 names a round by its scene** (`<key>/round/<mode>/<seat>`, `<key>/moment/<id>`), so
    replays, rewind, reset and the tools work unchanged; ghosts are tinted copies of the objects
    the game names (a hero, a car), so no new view type was needed. The starter game is E15's
    second implementation and its tests.
  - **`wasm-opt -Oz` stays opt-in and unused**: binaryen 108 broke the page twice (Decisions);
    the page ships at 19.9 MB.
  - **U5's checks, in order:** the harness by hand at 1 player found the broken `wasm-opt` page;
    52in1's `hub-check.mjs` passed its 11 cases; `hub_session.mjs` (given `--page`/`--slug`)
    played four real two-player rounds and found the pointer-lock page error; the harness at 4
    players passed parallel and moments; `--settings` failed only on SwiftShader's timing; the
    browser check passed its three sizes (its own language match fixed); the checker passed the
    package against the 3,236 games on the wall.
  - **Polish on the way:** the FPS readout off by default; the attract loop's caption card
    shown; the phone without its holder in Contacts; Paloma Customs named from the book;
    Arabic on the kit's baseline; a round's crook kept and pockets emptied; the hospital bill
    capped; the activities offered in a round; the covers taken by the game with its bots.
  - **A slip:** the rebuilt `dist/GrandTheftFreeway-BX.html` went into `021cbda` with the docs
    (its own `build:` commit was skipped when `git add` warned that `dist/` is ignored, though
    the file is tracked); left as it is rather than rewriting pushed history.
  - **The last round (2026-11-29, 07:30-08:25 UTC):**
    - 52in1's `lib/hub/` was read whole at `aceeac6`, the six documents' hashes recorded. Two gaps
      were fixed: the title's light bar and `hub:controls`.
    - The line book's room for every language was measured with its ids. The radio's talk stays
      out, and the 52in1 page drops the wasm's function names.
    - The plan's night-chase cover was tried three ways and not taken.
    - The U0 evidence was shown with its times, and the sheets looked at again.
    - Every check ran once more on the page as delivered (`out/u8/`).
    - gtf_game's suite passes after the light fix (185 passed, 0 failed, 26 ignored;
      `out/u8/gtf_game-tests.log`), and fmt and the wasm clippy (`pav_app`, `gtf_app`) are clean.
  - **After the hook's second look (2026-11-29, 08:30-10:15 UTC):** the radio's DJs and SPNN's
    anchor joined the line book (52in1's own translations measured 1.6 bytes a character), two kit
    bugs found and fixed on the way (the HUD's centred lines between the corners, right-to-left
    runs by script), the plan's night cover taken with the game's `photo` camera, every check run
    again on the page (`out/u9/`), and the game put on 52in1 at the owner's word (52in1
    `3ef2a077`, deployed).
  - **Into `main` (2026-11-29, from 12:30 UTC):** the owner cleared the goal and asked for this
    branch to be merged. PR #3 was marked ready; GitHub refused a merge commit (the repository
    no longer allows them), so it went in squashed. The old branch `claude/keen-cerf-g5vksy`
    (PRs #1 and #2, all in `main`) could not be deleted: this session's git access refused it.
    GitHub deleted the merged branch itself, as the repository is set to, so these notes were
    corrected in a second, one-commit PR.
  - **Codex on PR #5 and the touch check (2026-11-30, 02:53 UTC on):**
    - Codex's one finding on PR #5 was checked against `main`: `WindowEvent::Focused(false)`
      cleared the input and Shardfall's touch layer, but not the touch pad. Fixed in `beb7b7d`.
      Its test holds the stick and R2 and queues a tap, then loses focus; it fails on the old
      `release`.
    - 52in1's new `hub-check --touch` (52in1 `1aeccd2c`) failed on the page then live and on
      the new one alike. Enter changed 92-98% of the first screen, and a tap changed 4-12%, as
      much as leaving it alone: the boot card took no tap. Fixed in `a406094`. Its test fails
      without the change.
    - The crates' checks: fmt, native and wasm clippy clean; pav_kit 23, pav_app 41 and
      gtf_game 188 tests pass.
    - The package: the checker's one ✗ is the name already on the wall.
    - On 52in1, on the page in place (974 of 974 lines carried; `translate.mjs --games` 0 calls):
      - `hub-check.mjs --touch`, its 11 cases, `--settings` and `--lines` pass;
      - `pnpm test` on Node 24 passes.
  - **Codex's findings and the phone (2026-11-29, 13:12-15:45 UTC):**
    - Codex's five findings were checked against `main`; all five are real.
      - The game's three are fixed, each with a test shown failing on the old code: Repo Man
        started in a round; 78.6% with everything done; the ghost gone while driving.
      - The two co-op bugs are written up for upstream (ENGINE_ANALYSIS.md §6b).
    - The owner's S25 report was reproduced in an emulated phone (360 × 780, touch). The live
      page went from the title into the attract kiosk, and a tap did nothing
      (`TouchMode::AttractOnly`).
    - The on-screen controller: `9b8a4c8`, `1d01906`, `0322392`, `78b74da`, `df6b356`.
    - The crates' checks:
      - fmt, native and wasm clippy clean;
      - the touched crates' tests pass: 303 in pav_kit, pav_app, gtf_game and gtf_app, and every
        pav_tools test after its help trims;
      - `tools/list` fits its 48,000 characters again.
    - Native captures with `touch=true` (780 × 360 and 360 × 780) of the title, the menu, on
      foot, driving, pause and the phone were looked at after each change.
    - The emulated phone played the final page on the wall with real touch events, sideways and
      upright: a tap on the title, the menu, New Game, ○ skipping the intro, play, walking on the
      left stick, the camera on the right, Options to pause, ○ back.
    - On 52in1, on the page in place (974 of 974 lines carried; `translate.mjs --games` 0 calls;
      `--catalogue` $0.091):
      - `hub-check.mjs`: all 11 cases, `--settings` and `--lines`, run on the final page;
      - catalogue-check: 123 of 124 (the ✗ is the name already on the wall: this game);
      - `pnpm test` on Node 24: 1,228 pass, 0 fail.
    - Pushed as 52in1 `40dc02bf` and deployed: Workers build `940a0a3d`, success, 15:40 UTC.
