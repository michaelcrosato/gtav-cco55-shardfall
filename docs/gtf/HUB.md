# Grand Theft Freeway-BX on 52in1

How Grand Theft Freeway-BX takes part in 52in1 (https://52in1.com; the repository is
`michaelcrosato/52in1`): its sessions (AI Hub Session Protocol v1, `lib/hub/README.md` there), its
wall entry, the player's settings and the DualSense (AI Hub Catalogue v1, `lib/hub/catalogue.md`)
and its languages (AI Hub Languages v1, `lib/hub/languages.md`). Players know the hub as 52in1;
AI Hub is the protocol's name. Shardfall's side of the same is [`docs/AI_HUB.md`](../AI_HUB.md):
the engine parts (the page's bridge, `pav_app::round`, the packer) are shared.

## The page
`scripts/build-gtf-web.sh --hub content/freeway/hub.json --model NAME --effort LEVEL [--out PATH]`
builds the game for the browser and packs one self-contained page (`scripts/pack_single_html.py`):

- the session client (`web/hub/session.js`, 52in1's own file, unmodified: client 1.4.0) as the
  first script, right after `<meta charset>`;
- the catalogue's tags from [`content/freeway/hub.json`](../../content/freeway/hub.json): name,
  tagline, description, theme colour, type, genre, tags, controls, harness, source and series,
  `hub:webgpu required`, `hub:players 1-4`, `hub:multiplayer` (`parallel 1-4, ghost 1-4, moments
  1-4`), `hub:dualsense` (`light bar, adaptive triggers, haptics, touchpad`), the session tags
  (`hub:session` 1, parallel when nothing says which, 1-4 players, 6 minutes, the goals and the
  how-to) and one `hub:moment` per moment;
- `hub:model` and `hub:effort` from the command line: the model that wrote the build and the
  effort it ran at, as its maker names them, never written into the repository;
- the emblem (`content/freeway/emblem.svg`, a Route 404 shield over a sunset road) as the icon;
- the `game-lines` block (`gtf lines`: the line book, 974 lines, about 30,300 characters of
  English) with `<html lang="en">`, then the fonts for every script the hub translates into
  (`assets/fonts`, OFL) as `font-NAME` blocks.

The page is about 19.0 MB (the wasm is 32.2 MB, 10.4 MB gzipped, built without the functions'
names: `build-web.sh --no-names`), inside the hub's 25 MiB. It is not run through `wasm-opt`:
Ubuntu's binaryen 108 breaks wasm-bindgen's externref table, and `scripts/build-web.sh` refuses
`--wasm-opt` with it.

**Room for the translations.** Each language the hub adds repeats every line under its id: about
80 kB a language for this book (its ids, 31 kB, weigh nearly as much as its English, at the 1.6
bytes a character 52in1's own translations average). With all 79 the page comes to about
24.2 MiB of the 25, so keep the book about this size: a line added costs its id and about 1.6
times its English in every language. The radio's DJs and SPNN's anchor are in the book; SPNN's
ads (brand parody) and its live traffic and weather reports stay English flavour, as the
billboards do (`PROGRESS.md`, Decisions).

Outside a session (no hub, or not in the hub's frame) the page plays as it always has: the boot
splash, the title over the city, the story and free roam, the attract loop on phones.

## The player's settings
In 52in1 the game reads the player's settings from `window.AIHubSettings` (the page's bridge
hands them over as JSON, again whenever they change). `effects` multiplies the game's loops
(engines, sirens, rain and the city's beds) and `music` its music (the radio, the score); the hub
applies the master volume and scales every rumble by `vibration` itself (`pav_app::hub::volumes`).
The game's own settings (its Audio page) still apply under them.

## The DualSense
The hub holds the controller; the game asks for its extras with `AppRequests::pad`
(`crates/gtf_game/src/dualsense.rs`) and the host sends them through 52in1 only, only while the
player allows each (`AIHubSettings.dualsense`), and gives them back when a round ends. Each adds to
a control that works on any pad and on keys:

- **Light bar:** the crook played's own colour (Dez green, Mack blue, Roxy pink); police red and
  blue in turn at three stars or more; a dark red while wasted or busted. On the title, the menus
  before play, the loading cards and the attract loop nobody is playing: the light goes back to
  52in1, which glows it from the page's `theme-color`.
- **Adaptive triggers:** at the wheel R2 (the throttle) pushes back lightly and L2 (the brake)
  firmly; on foot with a gun in hand R2 takes 52in1's `weapon` effect, a trigger's break. Every
  page but play lets both go (the pause menu keeps the light).
- **Haptics:** the game's rumbles (`AppRequests::vibrate`: crashes, landings, gunfire, hits),
  played by the hub's bridge in the browser.
- **Touchpad:** its press opens the map.

## A round
`pav_app::round` (the app's side, E15) and `crates/gtf_game/src/session.rs` (the game's):

- **No title, no menus.** In a session the page opens straight into the round: the hub's card
  covers the game until the start.
- **The world.** When the hub says who plays (`info`), the round's scene is built
  (`freeway/round/<mode>/<seat>` or `freeway/moment/<id>`), the same on every copy for the
  round's seed. Then `ready()`, with no key press: 2.2 s after `hello` on SwiftShader.
- **The start.** The world holds still under the card and the 3-2-1, then plays.
- **The end.** On `time-up` the copy reports its result; on `end` it stops.

The scene name is the round, so replays, rewind, reset and the agent tools see a round as any
other scene (`gtf capture scene=freeway/moment/freeway-gap`, `gtf play scene=... bot=true`).

### Parallel and ghost: "Earn the most cash before time runs out"
Every copy starts in the same place (the seed picks the quay beside the Container Ramp or the beach
road lined up with the Pier Ramp, at golden hour) with an Okami Kaze beside the player. The seat
picks the crook (Dez, Mack, Roxy, Dez) and keeps them: no switching, since each crook has a wallet
of their own. Pockets start empty, so the cash on the HUD is the score. What pays: the five stunt
jumps, the two hold-ups and the Pretzel Run (offered from the start, each once; the story's
missions are not, as they outlast a round), the street jobs, and anything else that pays in the
story; a stay in hospital ($250 or what the player has) and a respray cost.

Progress about once a second (the label `$1,250`); the result carries the score and six stats:
cash, stunt jumps, cars taken, stars escaped, top speed (km/h) and times wasted or busted.

Ghost: each copy sends what its player is (on foot or in a car) and where; the others are drawn
as tinted copies of their crook or their car (`RoundView::ghost`, `pav_app::round`), seen but not
there: they never touch this copy's world.

### Moments: "Clear each moment's goal before its time runs out"
A round of moments is three of them, each loaded afresh. Each is a short mission
(`content/freeway/missions/mo_*.toml`, the scene `freeway/moment/<id>`) opened straight into play:
won when it passes, lost when it fails or the time runs out undecided.

| Moment | Verb | Seconds | Goal | The bot (seeds 1-5) |
|---|---|---|---|---|
| `pier-ramp` | jump | 20 | Land the Pier Ramp stunt jump | 8.3 s |
| `freeway-gap` | jump | 20 | Clear the Freeway Gap in one piece | 6.7 s |
| `lose-the-cops` | escape | 45 | Lose your two wanted stars | about 20.5 s |
| `repo-run` | park | 40 | Steal the marked car and park it at the lot | 11-19 s |
| `dock-shootout` | defeat | 40 | Take down the dock gang | 7-12 s |
| `pretzel-sprint` | race | 45 | Win the sprint through the Pretzel | 26.3 s |

Doing nothing fails each (`crates/gtf_game/tests/session.rs`, `GTF_SEEDS=5` for five seeds; the
page's list must be `session::MOMENTS`, in order, and the test checks it).

## Languages
Every line a player reads comes from the line book (`crates/gtf_game/src/lines.rs`,
`content/freeway/lines.toml` and `lines/*.toml`, plus the lines data files make). The page carries
it as its `game-lines` block; 52in1 adds the translations when it imports the game. The radio's
DJs (on the radio card) and SPNN's anchor and callers (subtitles) speak from it too, said for as
long as their English takes. What stays English is what is painted in the world (street and shop
signs, billboards), SPNN's ads and its live traffic and weather reports. The UI kit lays
right-to-left languages out from the right on the face's own baseline, a Latin name or a number
in an Arabic line on the face itself. Check a language with
`scripts/gtf-shots.sh OUT_DIR target/release/gtf ar-XB` (every screen), the radio with
`radio freeway_fm` then `radio seek end` (a DJ's break) or `radio spnn` then `radio seek 13` in
`gtf repl`, and in the browser with `?lang=CODE`.

## Phones and tablets
A touch screen plays the game with the on-screen controller (`pav_kit::touch_pad`,
`TouchMode::Pad`; PLAN.md §5.8). Every button the game reads is on the screen, with the glyph
its prompts use:
- the face buttons bottom right, with R1, R2 and R3 above them;
- the D-pad on the left, with L1, L2 and L3 above it;
- Options and the touchpad's press (the map) top right.

A thumb on the left half of the screen is the left stick (walk, steer). On the right half it is
the camera. A tap on a menu row or a phone tile picks it, and a tap anywhere starts from the
title. The page's head says so: `hub:tags` has `touch` (plays by touch alone), and
`hub:controls` ends "gamepad or touch to play". So the wall offers the game to phone players,
and game nights deal it to them.

Sideways (the way to play), the HUD keeps between the thumbs:
- the minimap sits right of the left stick;
- the vehicle card, the prompts and the crook's phone sit left of the face buttons;
- the tip box sits right of the L buttons;
- a page (the pause menu) sits between the two thumbs' buttons;
- the menus' hint bar sits centred along the bottom.

Upright, the pad has the bottom of the screen, and pages, the HUD and the title's prompt lay out
above it. The minimap is smaller, in the top left, and the kit is sized by the screen's width.

Check it without a phone:
- `gtf capture hud=true touch=true width=780 height=360` (and `width=360 height=780`) draws the
  pad over the game's UI natively.
- An emulated phone in headless Chromium plays the page with real touch events: title, New
  Game, the intro cards, walking, the camera, pause and back.

## Testing
All of these run on SwiftShader (headless Chromium) on a machine without a GPU.

- **52in1's own check**, `scripts/hub-check.mjs` from a 52in1 checkout, on the page placed in that
  checkout's `games/` (a scratch copy of its `scripts/`, `lib/hub/` and small folders is enough;
  never push to 52in1). With Playwright on `NODE_PATH` and `CHROMIUM_KEEP_GL_SWITCHES=1`:
  ```bash
  node scripts/hub-check.mjs games/Grand-Theft-Freeway-BX.html --browser-args "--enable-unsafe-webgpu --enable-features=Vulkan --use-vulkan=swiftshader --use-webgpu-adapter=swiftshader --use-angle=swiftshader"
  ```
  It plays parallel at 1 and 2 players, ghost at 2, 3 and 4, moments at 1 and 2, each with the
  host leaving too, all at 150 ± 50 ms and 5% loss, then the page on its own. With `--settings`
  it checks the player's settings and the controller: on its own a pad's Cross or Options does
  on the first screen what Enter does; on the wall the game finds `AIHubSettings` and a
  DualSense, hears the volumes change, reads the pad as it plays and still draws. Both pass on
  SwiftShader: the page latches a pad press between two slow frames (`web/index.html`), and a CPU
  renderer draws a tenth of a megapixel without outlines (`pav_app::quality`).
- **Real sessions**, `scripts/hub_session.mjs CHECKOUT OUT_DIR --modes=parallel,ghost,moments
  --relay=ghost --page=games/Grand-Theft-Freeway-BX.html --slug=grand-theft-freeway-bx`: two players
  through the hub's own session page, lobby, card and results (run the checkout's
  `scripts/scan.mjs` first, so its `data/games.json` has the game).
- **The browser check**, `scripts/gtf-browser-check.mjs PAGE OUT_DIR`: 1600 × 900, 2100 × 900
  and 1200 × 900 filled, in en-XA, zh-XC and ar-XB, no console errors.
- **The checker**, `node CHECKOUT/lib/hub/catalogue-check.mjs target/hub/package`.

## The package
`scripts/gtf-hub-package.sh --model NAME --effort LEVEL [--hub-checkout DIR]` builds the page into
`target/hub/package/games/Grand-Theft-Freeway-BX.html`, takes the three covers with
`scripts/gtf-hub-covers.sh` into `covers/grand-theft-freeway-bx/`, runs the hub's checker on the
folder and zips it as `target/hub/Grand-Theft-Freeway-BX-package.zip`. The covers are 1920 × 1440
baseline JPEGs at quality 90 that the game takes of itself (`gtf capture`, the page's own game and
renderer), the moments' bots at the wheel, so every run gives the same frames: `0.jpg` the title
screen over the city, `1.jpg` the Freeway Gap jump in the air over the harbor road, `2.jpg` the
three-star night under the SPPD helicopter: the escape moment at 23:30, the cruisers and officers
closing in on the Kaze, from a still camera ahead of it (the game's `photo` command). Look at
every cover before handing it in.

The package is handed over, not committed. It went onto the wall on 2026-11-29 at the owner's
word (52in1 `3ef2a077`), brought in with 52in1's import:

```bash
pnpm ingest PATH/TO/package --dry-run
pnpm ingest PATH/TO/package
node scripts/translate.mjs --games games/Grand-Theft-Freeway-BX.html --model claude-sonnet-5-5
node scripts/translate.mjs --catalogue grand-theft-freeway-bx --model claude-sonnet-5-5
```

**A new build can't come in that way.** The import never overwrites: it would add the build as a
second game (`Grand-Theft-Freeway-BX-2.html`). So a new build goes on in place, in a 52in1 session,
by 52in1's own CLAUDE.md: its PATCH-NOTES line, `pnpm test` on Node 24, and a push to its `main`,
which deploys. The steps, as for the build of 2026-11-29 afternoon:

1. **The translations come along.** The new page gets the wall page's `game-translations` block,
   keeping each line whose English is unchanged. 52in1's `scripts/lib/languages.mjs` has
   `gameBlocks` and `withTranslations` for this. The new page then replaces
   `games/Grand-Theft-Freeway-BX.html`, which keeps the game's slug, votes, plays and date.
2. **Any new or changed line is translated:**
   `node scripts/translate.mjs --games games/Grand-Theft-Freeway-BX.html --model claude-sonnet-5-5 --effort medium`.
3. **Then the catalogue's changed text** (`hub:controls`, the description, the session words):
   `node scripts/scan.mjs`, then
   `node scripts/translate.mjs --catalogue grand-theft-freeway-bx --model claude-sonnet-5-5 --effort medium`.
4. **A record for the build** goes into `data/import-registry.json`: the fingerprint from
   `node scripts/ingest.mjs PACKAGE --dry-run --json`, the game as `52in1:grand-theft-freeway-bx`,
   and its revision.
5. **The covers stay** unless the new ones differ.

   For a new build, the package's checker always reports one ✗: the name is already on the wall.
   That is the game itself. The package script stops there, before its zip, so zip
   `target/hub/package` by hand:
   `(cd target/hub && zip -qr Grand-Theft-Freeway-BX-package.zip package)`.
6. **52in1's checks run on the page in place:** `hub-check.mjs` with `--settings` and `--lines`,
   and `pnpm test`.
