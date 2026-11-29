# Reference

The detail behind `AGENTS.md`, read on demand: open the section you need, not the whole page.
`pav help` lists every tool with its arguments.
- [Code map](#code-map): what each crate and data folder holds.
- [Sky, weather and night](#sky-weather-and-night): the sky dome, time of day and weather,
  night lights, facade windows, static-region culling.
- [Studios](#studios): animation, objects and creatures, edited live.
- [Tools](#tools): each tool family with examples.
- [Browser and phones](#browser-and-phones): running the web build headless, emulating a phone.
- [Controls](#controls): keyboard, gamepad, touch and the fixed system keys.
- [Tests](#tests): what each suite covers.
- [Urban kit (pav_world)](#urban-kit-pav_world): district files, terrain, freeways, channels,
  lanes, walking, cover.

## Code map
```
crates/
  pav_core    simulation, no window/GPU/audio deps: Sim, entities, physics (rapier3d),
              static regions (statics.rs: terrain chunks, rooms, hub; active or dormant;
              blocks, decor and baked library props: drawn by the view's region cache, one
              collider box each, no entity),
              world.rs (pavilion layout, streaming, room tracking), plaza.rs (the plaza's
              stations, where the game opens: the rift into Shardfall and the engine's tools,
              built, with the station the player stands at in `HudFrame::plaza`), room.rs (room files),
              terrain.rs (procedural wilderness), tile levels (level.rs), characters
              (character.rs: movement models instant/momentum/grid/committed, jump,
              crouch/crawl, ladders, ledge grab/mantle, swimming, axis lock, moving platforms,
              knockback, pushing shares momentum, bombs, ice slide), puppet (puppet.rs: body
              plans biped/spider/lizard/beetle/blob/quadruped, procedural animation, hit recoil,
              creature lunges, foot IK, legs that stride the way the body travels, idle breathing
              and blinks, cutout look and camera cheats; the biped is a `Skel` of joints that the
              procedural animation, moves and clips each produce and `dress` turns into parts,
              so what it wears follows every animation: hair styles and beards under headwear,
              caps, hard hats, tactical helmets, sunglasses, bags, badges, vests, ties —
              "Characters" below),
              moves.rs (attacks and gestures as data, anim/moves.toml: arcs around the shoulders,
              wind-up from wherever the hands were, strikes with lunge/lean/twist/hop/spin,
              follow-through; skills name a move, a look may name its own per skill and combo
              swing: `attack_moves`), clips.rs (motion clips: readable key poses
              translated from open animation libraries, retargeted onto the biped with IK,
              crossfaded over the procedural animation, upper body only or mirrored; performers,
              idle clips, walk clips played as fast as the character moves), anim.rs (the /anim files: embedded, live reload), rig.rs (creature feet that plant and step,
              follow-the-leader spines, verlet tails/antennae), ai.rs (NPC brains: idle,
              wander, patrol, circle, follow; they drive characters through InputFrames),
              nav.rs (walkable grid from blocks and props, A* paths, flow fields),
              games/ (the hook a new game implements, `Game`, and `GAMES`, the list that
              makes each one a scene; starter.rs + starter.toml, the template:
              docs/MAKE_A_GAME.md),
              fxdef.rs (object lights / particle emitters / distortion, view-only),
              vehicle.rs + vehicle/ (vehicles v2: cars on rapier's raycast springs with the
              engine's tyre model and free pitch and roll, damage, doors, seats, lamps, a
              kinematic mode, water; arcade helicopter; feel tracks: "Vehicles" below),
              health.rs (shootable rapier objects: hp, score, boss phases/bar, finish),
              stealth.rs (guard sight cones with line of sight and an alert meter),
              zones.rs (trigger zones + labels), course.rs (timers, gates, checkpoints, pits,
              pads, camera cues, hits/respawn), behaviors.rs (movers, rotators, emitters,
              spawners), projectile.rs (lightweight bullets), feel.rs (feel metrics),
              softbody.rs (rapier soft bodies: jelly, balls, cloth, ropes), joints.rs (joints
              owned by entities, recreated on wake), destruct.rs (crumbling/breakable tiles,
              conveyors and bounce pads for props), history, params
  pav_render  wgpu renderer (Vulkan/DX12): Scene description -> particles (compute) -> sun +
              point-light shadow passes (shadows.rs) -> MSAA scene pass (+ GPU particles) ->
              bloom chain and distortion (fx.rs) -> composite (outlines, screen-space GI,
              tonemap, filter stack: pixelate/CRT/scanlines/dither/palettes/grading, split;
              pixel art on part of the scene: objects flagged `flags::PIXEL`, chosen in the view
              by `view.filter.pixel_target` = all/characters/hero/others/world/entity/objects/
              environment; every filter can aim at a part: `flags::OBJECT` marks characters &
              objects, the normal buffer carries it, `*_on` = all/objects/environment; painterly and
              print styles: Kuwahara oil paint, CMYK halftone, ASCII, pencil sketch (`filter.stylize`);
              hazy air: volumetric sun shafts ray-marched through the sun's shadow map and lamp
              halos in closed form (`view.haze`, `shafts`, `halos`); screen transitions (iris,
              diamonds, dissolve, mosaic, blinds, fade); wind in the vertex shader for instances
              flagged `flags::SWAY` (leaves) / `flags::GRASS` (tufts that part around the player)).
              Procedural meshes + analytic SDF spheres/capsules/rounded cones, SDF-font text in
              the world (text.rs). Procedural materials: rows of a storage buffer read by one
              kernel library (shaders/materials.wgsl, matched pixel for pixel by
              `pav_core::material::eval`); `pav_view::materials` interns them into slots for
              prop parts, static blocks (world-mapped) and decor. `render_scale` draws below the target's resolution and
              upscale.rs stretches it over (phones). Offscreen capture -> PNG.
  pav_view    sim frame -> render Scene: camera rig (tilt/yaw/distance/fov/ortho, all live),
              look.rs + looks.toml (the Look & Filters layer: filter sections, presets, whole looks),
              water.rs (water zones ripple: a CPU wave equation on a height grid, stirred by
              whatever crosses the waterline, splashes, blasts and rain; drawn as a dynamic mesh),
              assets.rs (`emit_asset`: a library asset drawn from game state each frame),
              interpolation between ticks, visual settings (ViewSettings)
  pav_audio   synthesized sound: oscillators/noise/envelopes/filters, event -> sound bank,
              loops with live parameters, radio music by genre and talk (music/), babble
              voices (voice.rs), cpal output (optional), offline .wav rendering
  pav_tools   agent layer: tool registry + `pav` CLI (one-shot, REPL) + MCP stdio server +
              live bridge client (bridge.rs), and the motion importer (mocap/: glTF and FBX
              libraries, CMU's ASF/AMC, BVH; Rigify, Unreal, Mixamo/MotionBuilder, 100STYLE and
              Bandai Namco skeletons; loops cut at their best cycle; fitted into readable key
              poses, number for number what my-3D2dge's own importer writes; the whole CMU
              database surveyed and translated), and the asset importer (import/: what both
              importers share, one `Scene` read from glTF/OBJ, normalisation, translation into
              props with fidelity metrics, the licence gate that routes packs to lib/ or
              local/; `asset_import`, `docs/ASSET_IMPORT.md`)
  pav_app     the game (`shardfall` binary): window, boot diagnostics, input (keyboard/mouse,
              gamepad via gilrs), system keys, tuning panel, pause menu, sim thread
              (simhost.rs; stepped from the frame loop in the browser), live bridge server
              (bridge.rs), egui input (uiinput.rs), graphics quality (quality.rs: render
              scale, dynamic resolution). Builds natively and for wasm32 (WebGPU).
  pav_ui      Shardfall's game UI in egui, drawn by the window and by the tools: the HUD
              (arpg_ui.rs: orbs, skill bar, banners, minimap), the windows (arpg_items.rs:
              inventory, shop, stash, character, skills; arpg_tree.rs: the passive tree), touch
              screens (touch.rs: finger routing, invisible stick, button fan, auto-attack,
              swipe-to-dismiss), the plaza (plaza.rs: station names, the welcome, the card of
              the station the player is at, the Language window), the splash (splash.rs), the
              tools panel (tools.rs: the pause menu's), and headless.rs (the same UI on a
              windowless context: a text reading by window, clicks, and an egui-wgpu overlay
              painted over captures).
anim/         animation data, embedded and hot-reloadable (`anim_reload`): moves.toml (the moves table)
              and clip sets (*.json: QUATERNIUS, MESH2MOTION, CMU, STYLE100: 437 clips with credits).
              anim/cmu/ holds every take of the CMU database (4,770 clips) and anim/100style/ the
              100STYLE runs, backward walks and runs, sidesteps and idles (780 loops), on disk
              only: `clips load=cmu`, `clips load=100style`. anim/local/ (git-ignored) holds what
              is translated from libraries whose licences forbid sharing it (Bandai Namco, LaFAN1,
              Mixamo): `clips load=local`. anim/catalogs/ says how each set is made (tags,
              descriptions, sources, picks): `clip_import catalog=...` rebuilds it from the
              libraries.
rooms/        room data files (TOML: info card, station guide `[learn]`, wing, primary device, movement model, camera,
              params, keys, entrance, ASCII tile layers + legend, [[object]]s). Every file
              here is embedded in the exe at build time AND hot-reloaded at runtime.
              `_template.toml` documents every field.
```

## Sky, weather and night
The renderer's atmosphere (`pav_render::scene`), which the view fills each frame from a hook
game's `ViewIntent` (`pav_core::present`):
- `Scene::sky: Option<Sky>`: a sky dome drawn after the opaque geometry at the far plane
  (`None` keeps the flat `clear_color` exactly). A zenith/horizon/ground gradient, the sun's disc
  (`to_sun`, angular `sun_size`, HDR `sun_color`, so it blooms) and `glow`, the moon (`to_moon`),
  `stars` 0..1, soft fbm `clouds` 0..1 in `cloud_color` drifting by `wind * time`, and a
  `lightning` flash. With a sky, fog fades into the sky's own colour toward each pixel (no seam
  looking up, level or down), sky pixels take the post haze as distant geometry does, and lit
  surfaces catch a little of the sky at grazing angles.
- `Scene::wetness` 0..1 (darker, glossier surfaces; puddles on level ground mirror the sky and
  the lamps), `street_lights` 0..1 (scales the emissive of instances flagged `flags::NIGHT`),
  `windows` 0..1 (lights the panes of `windows` material layers).
- `Scene::regions`: `StaticRegion { min, max, meshes: Arc<..>, sdfs: Arc<..> }`, static regions'
  cached instances, the same `Arc`s every frame until a region changes. The renderer culls each
  box against the camera frustum (and the sun's shadow box for the shadow pass) and appends the
  visible regions' instances to the per-mesh batches `Scene::meshes` fills: one instanced draw
  per mesh kind. Distance classes (`Scene::cull`): `flags::SMALL` beyond 90 m, `flags::DETAIL`
  beyond 150 m, whole regions past the fog's end (horizontal distance from the fog's centre).
  `Scene::all_meshes()` and `all_sdfs()` walk the regions' instances, then the loose ones.
- The view builds no vehicle or person the camera cannot see (`pav_view` `build.rs`): one whose
  bounding sphere lies more than 8 m outside the frustum (a low sun's shadow or a headlight's
  pool can still reach into the picture) or past the fog's end is skipped before its parts are
  made. The renderer culled them anyway, so the picture is unchanged; building them cost the
  CPU about 30 µs a car.
- Mesh detail by screen size: the regions' instances of the round built-ins (`MeshKey::Sphere`,
  `Cylinder`, `Cone`; 32 segments) draw as `MeshKey::Coarse` with 16 segments under 26 px of
  radius and 8 under 6.5 px (`MeshKey::for_size`: the outline stays within half a pixel), one
  instanced draw per mesh and coarseness. Scenes keep naming the full meshes; loose instances
  (objects, previews) keep every segment.
- The view classes static dressing by size: decor under 0.5 m across (baked props under
  1.2 m) is `SMALL`, under 6 m (8 m) `DETAIL`, bigger stays; glowing things never drop out.
  `Decor::glow` and `PrimDraw::glow` = `Glow::Night` (serde default `always`) set
  `flags::NIGHT`, and their glow lights follow `street_lights`; so do prop parts written
  `"glow":"night"` (a format-2 surface field that cascades like `emissive`; their `light`s
  too) wherever the prop is drawn: baked into a region, placed, or from a draw list (the
  `LIB/gtf_city` street lamps, billboard lamps, bus-stop ads, mast beacons). With more than 64
  point lights the renderer keeps those whose reach is in view, nearest the camera first.
  Blocks wearing an
  object-mapped material are seeded by their position (facades differ building to building).
- `ViewIntent` → scene (`pav_view::play::apply_view`): sun and ambient light, `sky` (`moon_dir`
  points toward the moon; no sun disc when the light is the moonlight), `fog` (fades into the
  sky), grading, `wetness`, `rain` (GPU streaks in a box ahead of the camera, drops per m² per
  s, slanted by `wind`; a new shower starts in full swing), `wind` (clouds and foliage),
  `SkyIntent::lightning` (sky flash and an ambient boost), `street_lights`, `windows`,
  `shadow_radius` (the shadow square sits half a radius past the camera target along the view,
  snapped to shadow texels). The look over the session's view settings (None keeps them):
  `style`, `style_objects`, `style_environment` (`lit`, `cel`, `flat`, `per_object`), `outlines`,
  `tonemap` (`clamp`, `soft_knee`, `aces`), `bloom_threshold`, `haze_height`, `gi`; static
  region caches key on the resulting style.
- Facades: the `windows` material layer (`docs/MATERIALS.md`) and `MAT/gtf/glass_curtain`,
  `office_concrete`, `stucco_windows`, `brick_windows` (`assets/materials/gtf/`, embedded).
- Looking at it: `set path=view.atmosphere value=dusk` (`scene`, `dawn`, `noon`, `golden`, `dusk`,
  `night`, `rain`, `storm`, `lightning`, `fog`; `pav_view::atmosphere`) replaces any scene's
  atmosphere and keeps a game's look and shadow radius (a tool session starts each new preset
  without the last one's rain streaks). `capture stats=true` adds `regions`,
  `regions_drawn`, `regions_shadow`, `shadow_instances`, `view_ms` (the view's CPU build) and
  `heaviest` (the mesh kinds the triangles go to: [kind, instances, triangles]).
  `cargo test -p pav_tools --test e7_city -- --ignored` renders Paloma Bay with the facades from
  the street, at the skyline, from the drone and into the sun, and the four facades side by
  side, under every preset (`out/e7/city_*.png`).

## Studios
Animation Studio: `scripts/animation-studio.sh` or `shardfall --animation-studio` opens an
isolated preview and the live bridge. Use `.mcp.animation-studio.json` for visible MCP edits.
`anim_edit` creates/copies/inspects/edits clips, with revisions and 32-step undo/redo;
`anim_preview` plays, pauses, scrubs, and inspects their poses. Every accepted edit saves and
updates the live library. The preview preserves the game state. Native animation files also
reload automatically. See `docs/ANIMATION_STUDIO.md`. REPLs accept structured JSON lines:
`{"tool":"anim_edit","args":{"action":"key","name":"WORKSHOP/Wave","time":0.5,"pose":{"armR":[80,20,50,25,0]}}}`.
Use the returned `revision` as `if_revision` on later edits. Copy source clips before editing;
keep local source copies and their history in `anim/local`.

Object Studio: `scripts/asset-studio.sh` or `shardfall --asset-studio` opens reusable prop
authoring on the same live bridge (`.mcp.studio.json`). `assets find=words` searches templates
(`BUILTIN/`), library packs (`LIB/pack/name`; `LIB/core` is embedded in every build, other packs
load from disk natively, `assets/props/local/` is git-ignored) and saved definitions, ranked,
with `category= tags= tier= similar=` filters. `asset_edit` creates/copies/inspects/patches
readable JSON with stable part names, atomic batches, revisions, and 32-step history.
`asset_preview` opens the isolated stage; `views=true` returns a framed 4-view contact sheet
(`figure=true` adds a 1.8 m figure) and leaves the stage and camera as they were. `capture stats=only` returns render cost without
an image. `asset_spawn` places one-root instances in the preserved scene. Edits refresh visuals
and compound collision together. Native file changes reload after 250 ms of quiet. Saved
definitions are `assets/props/workshop/*.json` (`PAV_ASSETS` overrides the props root).
`studio_status ticket=N` confirms frame submission for live edits without a capture. The
Animations / Objects / Game tabs retain each workspace's controls and camera. See
`docs/ASSET_STUDIO.md` (tools and format) and `docs/ASSET_STUDIO_LIVE.md` (the live studio).
Keep procedural parts as text; use `if_revision` and batch related part changes in one `ops`
array. Materials (planks, brick, cobbles … as per-pixel recipes, `docs/MATERIALS.md`): parts say
`"mat":"MAT/oak_planks"` or a key in the asset's `materials`; `kind=material` on `assets`,
`asset_edit` (workshop materials `MAT/workshop/x` in `assets/materials/workshop/`, `PAV_MATERIALS`
overrides the root; revisions `mat1-`) and `asset_preview` (a swatch with each layer's legibility
at the game camera). Game code draws units and scenery from its own state with library assets,
one call per thing per frame: `pav_view::assets::emit_asset(scene, "BUILTIN/crate",
Placement::at(pos).yaw(deg).id(id), seed, &palette)` (no physics needed; `docs/ASSET_STUDIO.md`,
"Library assets in game code"). Game data and rooms may name only assets every build carries
(embedded, or a shipped pack's: `props::store::SHIPPED`).

Creature Studio: `scripts/creature-studio.sh` or `shardfall --creature-studio` opens the
procedural creature stage. `tools/creature-compiler` vendors the exact SpawnForge core/modules
pin and bundles it with `npm ci --ignore-scripts && npm run build` (run in that directory).
Keep the pin and source hashes intact; do not resolve against a moving upstream checkout.
`creature_catalog`, `creature_edit`, `creature_preview`, and `creature_status` expose theme,
template, blueprint, named-part and surface authoring through the same MCP bridge. Edits
queue asynchronous builds. Wait for `published`, `failed`, or `superseded`; only publication
gets a frame ticket. Use the new source `revision` for the next edit, and `studio_status`
for actual frame submission. Failed/obsolete builds keep the last valid native mesh.
Sources, history and disposable caches are under `assets/creatures` (`PAV_CREATURES`
overrides it). Node runs outside the simulation. The Windows package includes the bundle
and portable Node. See `docs/CREATURE_STUDIO.md` for native material limits and the tool
contract. This is an authoring/preview stage; gameplay spawning of these rigs is separate.

## Tools
- Import: `asset_import` alone lists the open model libraries; `get=kenney/mini_dungeon` downloads
  a pack its catalog pins (`assets/catalogs/<lib>.json`) into .cache/assets, checked by SHA-256;
  `from=<model> list=true` summarises a .glb/.gltf/.obj (parts, triangles, size in cm, materials,
  main colours, warnings); `from=<model|folder|lib/pack>` translates into format-2 props
  (primitives, plus one read-only vertex-coloured mesh part for what they cannot fit; `fit=prims|mesh`)
  with the catalog's category and tags, routed by the licence gate: CC0/CC-BY packs to
  `assets/props/lib/<pack>/` (committed, with `PACK.json`; then the index and `CREDITS.md`),
  other licences, packs whose catalog says `"local"` and loose files to the git-ignored
  `assets/props/local/<pack>/` (or `out=`), with their fidelity (six-view IoU, ΔE, Chamfer mm,
  tier; `docs/ASSET_IMPORT.md`); `survey=<lib/pack|folder>` fits without writing
  and fills the ledger (`assets/catalogs/<lib>/<pack>.tsv`, keeping each row's `note`; `fit=false`:
  census only); `check=<asset.json> compare=true` measures a translation again and returns
  source-over-translation views. `up= yaw= scale= place=` bring a model into the engine's frame
  (a translation records them in `source.norm` for `check`).
- Games on the hook (`pav_core::games`, `docs/MAKE_A_GAME.md`; scene `starter`): `play` gives
  the running game's HUD lines, outcome and `status`; `play bot=true` lets its bot play on
  (`ticks=`, default 60 s); `play bot=true seeds=10` plays fresh runs on seeds 1..10 and leaves
  the session alone: `wins`, one `[seed, outcome, seconds]` row each, and the state of every
  run not won.
- Shardfall (scenes `town`, `arena`): `game` is the status, `autoplay seconds=30` lets a bot
  fight, `loot_roll level=40 count=5000` summarises loot tables without playing, `give
  unique=skyfall equip=true` hands over gear, `inventory` describes everything worn/carried,
  `game_cmd do=sell id=12` does any menu action exactly as the player would (it rides in the
  input frame, so replays include it). The game UI: `ui` reads what the player sees as text
  (the HUD, each open window by title, touch controls with their rects); `ui open=inventory,tree`
  / `close=all`, `device=touch width=844 height=390` (a phone), `hover=[x,y]` (a tooltip),
  `click=[x,y]` (presses what is there; its commands run), `tree_zoom=0.5` (the passive tree at
  half its opening zoom; 0 all the way out: with a pad or touch, the view that frames the main
  tree and the Astral rings near the hero) and `image=true` (the game with the UI over it). `capture` draws the UI too when a game runs (`ui=false` leaves it out); the windows
  `ui` opened stay open for later captures. `tree find=fire`, `tree take=Unbowed` (allocates the
  path), `tree_map` (PNG of the generated passive tree), `genome seed=7 parts=wings,horns`
  (grow a creature), `turntable seed=7` / `family=` / `boss=` (render it from all sides),
  `animsheet` (its attack frame by frame), `bestiary count=500` (generator variety), `boss`
  (spawn a designed or generated boss). Playable characters (`game/heroes.toml`: the Wanderer,
  Kestrel, Ysolde; the Hall of Heroes in town): `hero character=kestrel` plays as one (each keeps
  their own hero; the stash is shared), `game_cmd do=character name=ysolde` as the player would
  (in town), `turntable character=` / `animsheet character= skill=slash swing=3` show one. Levels: `level depth=17` (what a depth is: name,
  palette, mechanics, boss; `to=` for a range), `level` (the live one: every feature with its
  position and state), `levelmap depth=7 seed=3` (top-down PNG of a freshly built level, no
  GPU), `go place=level depth=9` (travel there, waypoint unlocked), `goto_feature kind=keg`
  (stand next to one), `game_cmd do=use spot=N` (the way down, a cursed chest);
  `autoplay` walks levels to their exits by itself.
- Building and judging content: `see` is a screenshot with numbered marks on monsters, the
  hero, townsfolk, loot, spots and level pieces plus a legend (talk about "mark 7" and know
  it's a rare Frost Ghoul at 40%); `campaign from=1 to=12 wall=300` lets the bot play down
  through the levels and reports each (time, deaths, kills, levels gained): run it after data
  changes; `turntable family=ghoul def={"parts":[{"kind":"wings"}],"shirt":"#3050a0"}` authors
  a creature as JSON over any family/boss/genome (or `{"body":"quadruped",...}` for a new one)
  and reports its anatomy; `theme_swatch depths=13-20` shows palettes; `levelmap nav=true`
  shows what the AI thinks is walkable and its planned way out. Game data lives in `game/*.toml`
  (`game_reload` re-reads it live; the tree is generated from `game/tree.toml`; levels from
  `themes.toml` and `levels.toml`, dressed with LIB/core props from the sets in `props.toml`).
- Languages (`docs/LANGUAGES.md`): `lines lang=zh-XC` switches the session's language (the test
  languages en-XA, zh-XC and ar-XB, or any code a translation has), `lines id=hud.potions`
  shows one line, `lines out=FILE` writes the game-lines block; then a capture on the plaza
  (`load scene=world`: the station names, welcome and cards) or `ui open=language image=true`
  shows the UI in it.
- Looks: `look` lists the Look & Filters sections, presets and whole looks; `look name=HD-2D`,
  `look section=pixel preset=Chunky on=objects` set the session's look layer (applied in every
  capture); `look bench=all` renders this moment under every look in one numbered PNG. Filters
  aim at `all`, `objects` (characters & objects) or `environment` through `view.*_on` /
  `view.filter.*_on` / `pixel_target`, and `view.style_objects` / `view.style_environment`.
- Teaching: `room key=bloom` includes the room's station guide (`learn`) and its pads' notes;
  `guide term=kuwahara` / `guide search=shadow` read the field guide
  (crates/pav_core/src/field_guide.toml), `guide asks=true` lists every room's "ask for it"
  phrases.
- `course` shows the running course timer, gates, hits, falls, last result and best times;
  `feel` shows feel metrics (response ticks, time to top speed, stopping, turnaround, jump).
- Animation: `animsheet move=roundhouse` draws any move frame by frame (`hit=`, `side=-1` for the
  alternate swing), `animsheet clip=CMU/Cartwheel` any motion clip (`mirror=`, `upper=`,
  `travel=`; on the hero by default, `def=` for another look). `clips` lists the sets, `clips
  find=dance` searches names, tags and descriptions, `clips name=SET/Clip` shows one as readable
  key poses with its source and licence, `clips load=cmu` adds the on-disk CMU library.
  `clip_import from=<set.js|set.json|folder>` translates a set, `from=a.glb,b.glb sources=A,B
  catalog=anim/catalogs/mesh2motion.json set=MESH2MOTION` a glTF library (Rigify, Unreal-style or
  Mixamo rigs; `rm=` each file's root-motion twin, as Quaternius ships them, gives loops their
  speed), `from=lib.fbx` an FBX file (every animation stack a clip), `from=take.bvh at=2-9
  loop=true set=X` a BVH take (`way=back|left|right` for a loop that goes that way), and
  `catalog=anim/catalogs/cmu.json set=CMU` (a catalog with "$pick": cmu, 100style, bandai or
  lafan1) cuts its moments out of a capture database, downloading the takes; it checks the result
  reads back and reports the fit (`log=N` notes). `mocap` describes the open databases (CMU,
  100STYLE, Bandai Namco, LaFAN1, Mesh2Motion, Quaternius, Mixamo), `mocap find=limp` searches
  their takes, `mocap get=02_01,Zombie_FW` downloads (a 100STYLE or LaFAN1 take alone out of its
  archive; `get=cmu`: all 2,548 CMU takes), `mocap survey=ledger` / `survey=library` measures
  every CMU take into anim/cmu/takes.tsv / translates them into anim/cmu, and `mocap cut=13_17
  at=1.5-2.6 name=Jab set=MINE` (or `loop=true`: the best cycle; `way=`) fits one moment into
  anim/<set>.json. Room NPCs perform with `clips = [...]` / `moves = [...]`; any
  look's `idle_clip` plays while standing still and `walk_clip` (a walk loop that records its
  `speed`, e.g. STYLE100/Old_Walk) while walking, at the rate its stride matches the ground,
  `run_clip` above the pace between the two; `death_clip` is a captured fall and `attack_clips
  = { claw = "QUATERNIUS/Zombie_Scratch" }` captured attacks by skill, timed so the clip's
  strike (shown by `clips name=`; `@seconds` after the name overrides it) lands on the hit, or
  a list of them, one per swing of the skill's combo; `attack_moves = { cleave = "sweep" }`
  swings a move of anim/moves.toml in place of the skill's own (a list per swing too);
  `dodge_clip` is a captured dodge in place of the tumble (bipeds: game/monsters.toml,
  bosses.toml and heroes.toml looks, and the genome's biped `gaits`, `idle_clips`,
  `death_clips`, `attack_clips`; `animsheet family=ghoul skill=claw` shows one);
  `anim.tempo` / `anim.mirror` steer performers.
- `camera_bench` renders the current moment from several camera presets/tilts in one PNG.
- `signal name=drop` fires spawners listening for a pad signal (no need to walk onto the pad).
- `filmstrip` tiles N frames (optionally while driving the player) into one PNG: the cheapest
  way to check motion and animation. `audio_capture` renders a session's sounds to .wav.
- `stream point=[x,y,z]` adds a streaming interest point (agents exploring the world).
- `input` drives the player: `move=[x,z]` world direction (x = east, z = south), `hold=`/`press=`
  buttons (jump, crouch, crawl, use, focus, interact, primary), `aim=[x,y,z]`, `ticks=N`.
- `record_save` + `replay` reproduce a session exactly (same machine/build) and check the hash:
  use them for bug reports. The game saves `replays/last.replay.json` from the tuning panel.
- One-shot calls accept `scene=`, `seed=` and `ticks=` to set up the session first.
- `pav repl` keeps one session across lines (lines are `tool key=value ...`; `#` = comment).
- Look at captures with your image-reading tool; prefer small sizes (e.g. `width=640 height=360`).

## Browser and phones
Headless Chromium can run the browser build (WebGPU on SwiftShader): launch with
`--enable-unsafe-webgpu --enable-features=Vulkan --use-vulkan=swiftshader --use-angle=swiftshader`
(other flag sets show a blank canvas). `?room=NAME&seed=N` picks the start room, `?scene=NAME`
the start scene; `?perf=1` (native: `--perf`) logs a line every 5 s — frame rate, frame time,
the sim's ms per tick, ticks per second, entities and the render scale — for checks that read the
console. On a software adapter (wgpu `DeviceType::Cpu`: SwiftShader, lavapipe, WARP) Auto
quality is Low with a quarter-megapixel target and dynamic resolution; SwiftShader still takes
seconds a frame for a city, so browser checks poll log lines (`scripts/web-check.mjs until:`).
`scripts/pack_single_html.py --header FILE` puts a text block at the top of the single page as
an HTML comment (a game's source information).
Phones: emulate one in headless Chromium with Playwright (`viewport 844x390, isMobile, hasTouch,
deviceScaleFactor: 1`; Chrome's DPR emulation leaves the canvas at CSS size) and drive it with
CDP `Input.dispatchTouchEvent`; SwiftShader frames take about a second, so send a tap's start and
end back to back.
From WSL2 you can launch the Windows build directly: `./target/x86_64-pc-windows-gnu/dist/shardfall.exe`.

## Controls
Controller first (a DualSense, or any pad: gilrs maps pads natively through SDL's controller
database, and in the browser the page reads a pad Chrome leaves unmapped in the standard layout:
buttons in order, the D-pad from its hat switch; on a TV at ten feet); keyboard and mouse play the same game on the same screens; touch is an add-on.
`pav_ui::controls` is the one table of what each pad button, key and mouse button does: the
input reads it and every prompt draws from it. Prompts follow the device used last and are
drawn, not typed (`pav_ui::glyph`): PlayStation's ✕ ○ □ △ by default, Xbox's A B X Y in
Settings, keycaps and mouse buttons on a keyboard. Lines write `{key:action}` and draw it with
`t_rich!`; hook games return `Game::prompts`. The UI grows with the screen
(`pav_ui::ten_foot_zoom`: 1080p is half as big again as 720p) times Settings' size.

Keyboard+mouse: WASD move, Space jump (hold = higher), C/Ctrl crouch, Z crawl toggle, F or left
click throw bomb at the cursor, Shift walk slowly, walk into ladders to climb, jump at a ledge
and keep pushing toward it to grab it (push again/Space = pull up, C = drop), Space/C swim up/down,
committed model: C while running = dodge roll; right-drag rotate camera, wheel zoom, 1–8 camera
presets. Controller: left stick move, right stick aim, Cross jump, Circle crouch, Triangle crawl,
Square/R2 bomb, L2 slow, L1/R1 rotate camera, D-pad zoom, Options menu, hold Create rewind.

Shardfall: WASD move, LMB/RMB/Q/E/R/F skills, Space dodge, 1 potion, Shift attack in place,
G use (vendor, stash, portal, gambler, alchemist, the way down, cursed chests), I/Tab
inventory, P passive tree, C character, K skills, M map, T town portal. Controller: Square,
Triangle, Circle, R1, L1, R2 skills, Cross dodge, L2 attack in place, D-pad up potion, D-pad
right use, D-pad left or the touchpad's press map, D-pad down the hero's panels (L1/R1 or a
touchpad swipe turn them), Options the menu.

Menus on a controller (`pav_ui::padnav`, every egui window as it is): the D-pad or the left stick
moves between the items (a gold ring shows which), Cross takes and Square is the item's other
action (right click), each on the press however long it is held, Triangle is Shift, the right stick scrolls, Circle goes back; a slider
takes the D-pad's left and right (scroll bars are no stops); on the passive tree the stick moves a pointer and the D-pad
hops to the nearest node that way (`padnav::SNAP_POINTS`), whose card docks at the tree's right
edge; item cards dock beside their window (`arpg_items::item_card`), a mouse's at the pointer. The pad starts from the item the mouse was on (hovering moves the focus); a screen can name where it lands when a window it opened appears or the item it was on goes (`padnav::FOCUS`: the skill chooser starts on the button's skill and gives the pad back to that button's row). Circle (or Esc) backs out of what is on top first (the skill chooser, a mastery's options), then closes the hero's windows (`GameUi::back`). PS and Create + Options together are 52in1's: unused. The pause
menu (menu.rs) is one column of big buttons with pages: Settings (button prompts, vibration,
sound effects, menu and HUD size, graphics, language; auto-attack on touch; with a DualSense
in 52in1, Motion aim, its sensitivity and Controller speaker; in 52in1, Shout to roar), Controls (the device's glyphs),
Difficulty, Engine tools, Developer. `cargo test -p pav_app settings_page_capture -- --ignored`
draws the Settings page at 1080p to PNGs (`MENU_CAPTURE_DIR`, lavapipe will do).

The hero's screens read at ten feet, the same on every device. The passive tree opens on its core
(the start and the sectors' first levels fill the canvas; the Astral rings wait past its edges
until the player zooms out; Centre brings the fitted view back), with the points to spend big
and framed in gold; its search field and the shapes' legend are the mouse's (a pad's docked card
and a finger's panel name a node's kind). Zoomed out past the opening view it has a level of
detail (`arpg_tree::detail`): the start, notables, keystones, masteries, skill upgrades, the
stars of the Astral rings near the hero (the first ring everywhere and, in each sector's wedge,
out to one ring past the deepest the hero has a node on or can take one on there: `near`), the
path taken, what can be taken now, search hits and the node under the pointer keep full
strength; ordinary minor nodes and their links fade smoothly (main-tree minors to faint dots,
the Astral rings' to nothing), the rings beyond the near ones fade to faint outlines in their
sectors' colours, fainter ring by ring (`ring_outline`), and the sector names move out over
their sectors (kept on the canvas). A pad or a finger zooms out only as far as fits the box
round the main tree and the near rings on the canvas (`floor_zoom`; the detail is all gone
there), and its fitted view (as the tree opens, Centre, `tree_zoom=`) is on the start as far as
that frames them. Dragged, it pans on each axis by the canvas's own size as far as keeps that box
and every node the hero could take with their unspent points (`affordable`) in view, a finger's
lowest nodes clear of its panel (`room`); a mouse keeps the whole endless field. The D-pad snaps only to nodes drawn at least 2 points in radius and at half
strength or more (`Look::selectable`); the pointer still names any node under it. The Skills window is six big rows (the button's glyph,
the skill's picture, name, mana and what it does on one line); pressing a row opens a chooser of
every hero skill as cards (one not learned yet greyed with its level, another button's skill
marked with that button's glyph, since choosing it swaps the two; a pad reads the ringed card in
full under them), and Circle or Back leaves it unchanged. The bag's auto-pickup is one button
naming the level ("Auto-pickup: magic +"): a press steps to the next, a right-click (Square)
steps back.

The controller's extras (pad_fx.rs): short rumbles on any pad that has them (hurt, crits, slams
and blasts close by, a level-up, a unique, death, a car's gear shift); a DualSense in 52in1
(`hub:dualsense`) also shows the hero's life on its light bar, makes R2 stiff while its skill
can't be cast, turns panels with a touchpad swipe, adds the controller's turns to the pad's aim
(motion.rs) and plays short cues from the controller's speaker (a potion, a rare or unique
pickup, a level-up). In 52in1, once the player allows games the microphone there, Shout to roar
(voice.rs; any controller or the keys: the DualSense's microphone or the device's own): a loud
shout casts War Cry, as its bar button does, when it is on the bar and ready, and "Roar!"
shows; `docs/AI_HUB.md`, "The DualSense". Controller flows can be scripted and screenshotted: `shardfall
--pad-script FILE` (lines `<frames> [left=x,y] [right=x,y] [hold=Cross,Triangle] [tap=Down]`,
see `PadScript` in input.rs).

Same-screen co-op (couch.rs): up to three more controllers join with Cross or Options ("✕
Join" in the bottom right), each playing a party hero (`Sim::add_party_hero`) with the game's
pad layout (no trading); hold Options to leave. The camera frames the party; stragglers come
back beside the hero. Pad scripts drive extra controllers with `pad=2`..`pad=4`.

Touch (phones, tablets; the browser build): put a thumb down anywhere and drag to move (an
invisible stick); attacks are automatic (the nearest foe in reach; a menu setting); the fan in
the bottom right: dodge (big button), skills (tap: at the nearest foe · drag: aim, let go to
cast, back onto the button to cancel · hold: keep casting), potion, and a "use" button that
appears when something is in reach; top right: menu and bag. Swipe messages, banners and the
minimap away; tap the minimap for the big map; tap the game outside a window, or flick a
window sideways, to close it. Upright or sideways: the camera keeps its field of view across a
tall screen; item grids (bag, stash, the smith's wares) size their cells to a phone's width. Assists for a thumb: auto-attack in Shardfall; a skill dragged near a foe aims at
it (`touch::assist_aim`); in the blaster rooms (Bullet Hell) the blaster fires by itself while a foe is in reach (`Sim::foe_near`); at
the wheel of a car the throttle stays full while steering (a pad drives with R2 as an analog
throttle and L2 as the brake; on every device the car's gearbox shifts by itself). Mouse: a place's use prompt (the
smith's "G: trade") is a button; loot names pick up on a click. `scripts/pad_check.py` plays
the browser build with a virtual pad (standard mapping, `--unmapped` a hat-switch pad Chrome
doesn't map, `--dualsense` with 52in1's settings injected: light bar, triggers, rumbles, the
touchpad, motion aim (gyro reads), the speaker's cues, Shout to roar as Kestrel with a stand-in
microphone: openMicrophone asks, shouts heard, War Cries cast, getUserMedia only to reopen 52in1's device with gain control off); `scripts/touch_check.py` drives it with real touch events on an
emulated phone, upright and sideways (the touch card swiped away, two thumbs at once, the bag and the pause menu each flicked closed, auto-attack fighting hands-off).
Graphics quality and auto-attack are in the pause menu's Settings.

H (world demo): how the room you are in works (the station guide: steps, pads, live settings,
uses, ask-for-it phrases, cost, the engine's code, words); outside rooms the field guide
(guide_ui.rs). Stepping on a pad with a note shows the note at the bottom for a while.
Fixed system layer (never rebinds): Esc pause menu · F1 tuning panel · F2 rooms (teleport) ·
F3 boot diagnostics · F4 leave room · F5 reset room · F6 pause · F7 step · F8/F9 slower/faster ·
F10 edit mode (sandbox) · hold Backspace rewind · F11 fullscreen · F12 screenshot.
The pause menu's *Look & filters* window (also atop the F1 panel) puts every filter on the whole
scene, the characters & objects or the environment, with sliders, presets and whole looks; it
is a layer over the scene's own settings, saved to `shardfall_looks.json` (look_ui.rs).
Rooms may remap game keys while you are inside (`[keys]` in the room file); system keys never change.

## Tests
`cargo test` includes `crates/pav_core/tests/gameplay.rs` (walk, jump onto a crate, climb the
ladder, bomb the floor and drop through, crawl the tunnel, rewind repeatability, snapshot files),
`tests/world.rs` (pavilion layout, streaming, props persisting while dormant, room
enter/exit/reset, overrides, saved-object round trip), `tests/movement.rs` (courses, pads,
ledge grab, swimming, pits, grid/committed models, projectiles, moving platforms, hazards),
`tests/physics.rs` (rope bridge, chain, soft bodies, conveyor, bounce, crumble/regrow, glass,
spawner pads, rewind with soft bodies; its room is `tests/physics_room.toml`, a compact example
of every physics feature) and `tests/rooms.rs` (every room file builds; courses complete).
`tests/motion.rs` (clips decode like the format's reference player, every embedded clip plays
cleanly, a set file round-trips, fades, chained moves, kicks, performers, idle clips, the hero's
captured death, walkers and villagers keeping their styles' pace); `tests/monsters.rs` also has
a ghoul shambling, running, clawing and falling in captured motion and generated bipeds drawing
theirs from the genome; `crates/pav_tools/tests/mocap.rs`
(a glTF rig and a CMU take translate number for number like my-3D2dge's importer, whose output is
in tests/fixtures/mocap; the CMU survey measures a take as the committed ledger says; a BVH walk
cuts into a loop that closes; a sidestep take gives a loop each way, facing forward; an FBX file
written by the test reads as a take); `tests/import.rs` (glTF and OBJ models built in code read
back exactly, mirrored nodes stay outward, texels give exact face colours, malformed files are
errors, normalisation, the `asset_import` tool), `tests/import_fit.rs` (a table folds into a top
and mirrored legs, a vase is a lathe, a blade an extrusion, a noisy blob a mesh part within budget;
the engine reads every translation back; byte-identical twice; translate, check, compare and
survey through the tool), `tests/import_library.rs` (packs go to lib/ or local/ by licence
with their `PACK.json`, credits, index and catalog tags; unknown licences refused),
`tests/planted_defects.rs` (the store's five planted defects, each caught: size_band,
below_floor, socket_missing, a missing texture failing the import), `tests/store_rooms.rs` (the
Library Hall is current, the store rooms pass room_check, every id a sign names resolves, each
Limits sign is true, the Catalogue pages through every row with rewind and snapshots, the Store
Showcase shows every core material, the Clip Browser moves its whole cast together, Kenney Mini
Dungeon through every step), `tests/figures.rs` (S3b: the KayKit adventurers check clean
as props and figures, every embedded clip poses three of them whole, finite and on the floor,
limbs follow the puppet's side, a planted defect is caught, `assets find=knight`) and
`tests/import_khronos.rs` (opt-in,
`-- --ignored`: 12 Khronos sample models at a pinned commit). `pav_core/tests/prop_materials.rs`
(props wear library and inline materials, format 1's colours and revisions hold, unknown names,
one edit that adds and uses a material, snapshots) and `pav_tools/tests/material_preview.rs`
(a swatch renders headless with its layer lines).
The game UI: `pav_tools/tests/game_ui.rs` (`ui` reads the HUD, windows and touch controls and
clicks a button; captures draw the UI). Lines: `pav_core` `lines` unit tests (plural rules,
number formats, language matching, the test languages, right-to-left order, every id the code
names is in the book). AI Hub shared world: `pav_core/tests/coop.rs` (party heroes move by their
own input, a member casts, dies and gets up, the same inputs give the same world).
Games on the hook: `pav_core/tests/games.rs` (the starter's bot wins on ten seeds, standing
still loses, snapshot files, rewind and replays are exact, every game key names one scene)
and `pav_tools/tests/play.rs` (the `play` tool reports, drives and sweeps seeds).
Shardfall: `tests/arpg.rs` (combat) and `tests/loot.rs` (drops, equipping, town trade, travel,
rewind across travel, unique powers), `tests/skills.rs` (all 16 skills, tweaks, channels, the
passive tree through commands, keystones, the bot spending points), `tests/monsters.rs`
(archetypes, broods, bombers, affixes, bosses through their phases, the Menagerie),
`tests/levels.rs` (every designed level has its mechanics, each mechanic works, endless
depths, the sealed exit, waypoints, rewind in a level; dressing never moves a mechanic or a
monster, is reproducible, keeps its snapshot budget and the paths; baked props collide, sleep
and restore), `tests/town.rs` (townsfolk, gambling,
brewing, saves), `tests/feel.rs` (gibs, kill streaks, boss entrances), `tests/heroes.rs`
(playable characters: the hall, switching with a shared stash, strikes per combo swing,
captured dodges).
View: `pav_view/tests/pixel_art.rs`, `parts.rs` (characters & objects vs environment, filters per
part, styles per part, styles/haze reach the renderer, transition loop), `look.rs` (look
sections, presets, whole looks), `water.rs` (ripples spread and fade, rain, pool strips merge)
and `learn.rs` (station guides and the field guide stay consistent with the engine);
`material_parity.rs` renders every material kernel on the GPU (lavapipe will do) and compares
it with the CPU reference (facade windows on a wall, by day and lit); `statics.rs` (regions'
bounds and shared lists, night flags and lights, distance classes).
Extend it when you add movement features; it is the cheapest way to catch feel regressions.
Also, named for what they cover: `pav_core/tests/` `animation.rs`, `animation_preview.rs`,
`asset_library.rs`, `bench_holdout.rs`, `fx.rs`, `genre.rs`, `prop_families.rs`,
`prop_format2.rs`, `prop_instances.rs`, `prop_patch.rs`, `shipped_pack.rs` (the KayKit figures
load with no asset files), `vehicles.rs` (the demo's drift car and helicopter), `vehicles_v2.rs`
(pitch on a grade, lean in a turn, righting, crashes, fire, kinematic mode, doors and seats,
water, the feel tracks); `pav_tools/tests/`
`animation_preview.rs`, `asset_errors.rs`, `asset_format2.rs`, `asset_library.rs`,
`asset_preview.rs`, `foundations.rs`, `reply_budget.rs`, `store.rs`.

## Vehicles
`pav_core::vehicle` (vehicles v2). A car is a dynamic body on four raycast wheels (front left,
front right, rear left, rear right): rapier's raycast vehicle springs them with its own friction
off, and `vehicle/car.rs` turns each wheel's load into tyre forces: a slip-angle curve sideways
(peak at 8°), the engine (traction control), brakes (60% front) and rolling resistance along,
inside a friction ellipse; the handbrake locks the rear wheels, which slide at `drift_grip`.
Pitch and roll are free: forces act nearer the centre of mass's height than the contact
patches, anti-roll bars, a low centre of mass, damped rotation and light control in the air,
and righting after 3 s on its side or roof keep it on its wheels. Water floats it for 3 s, then
it sinks and the engine drowns.
- **Data:** `VehicleDef` (a room's `vehicle = { .. }`, a game's archetypes:
  `content/freeway/vehicles.toml` documents every field). Positions are in the body frame: the
  ground under the centre at rest is the origin, +z the front, +x the vehicle's own left. Left
  out, the wheels, clearance, centre of mass and drag follow from `size` (the demo's cars).
- **Driving:** `VehicleInput { throttle, brake, steer, pitch, handbrake, horn, siren }` from the
  game's `Game::vehicles` map, else a held input (`Sim::set_vehicle_input`, tools and tests),
  else the demo's keys for the player's car; the brake reverses once nearly stopped. A car with
  nobody in it and no input is parked (it holds still).
- **Seats and doors:** `enter_vehicle` (driver) / `enter_vehicle_seat(who, vid, seat)`,
  `exit_vehicle` (out on the seat's side), `Vehicle::occupants`, `set_vehicle_door(vid, door, open)`.
- **State:** `Sim::vehicle_status(vid)` → speed, rpm, gear, throttle, slip, drift, health,
  smoking / burning / wrecked, dents (front, back, left, right), burst tyres, broken lamps,
  engine, headlights, brake and reverse lamps, siren, horn, wheels down, airborne, upside down,
  water, occupants. `set_vehicle_lights`, `set_vehicle_engine`.
- **Damage:** contact forces on the body give `SimEvent::Crash { vehicle, other, impulse, pos }`,
  dents, broken lamps and lost health; below `SMOKE_BELOW` it smokes, below `FIRE_BELOW` it
  burns and explodes after `EXPLODE_AFTER` (or burning on its roof). `damage_vehicle`,
  `burst_tyre`, `break_vehicle_light`, `repair_vehicle`, `explode_vehicle`.
- **Traffic LOD:** `set_vehicle_kinematic(vid, true)` then `move_kinematic_vehicle(vid, feet,
  yaw)` each tick; back on its wheels it keeps the speed it was moved at.
- **Feel:** `vehicle::feel::run(&def, &Test::ALL)` builds test tracks in an empty world (a 4 km
  slab, a 15% grade, a 12 m kicker) and measures 0–100 km/h (80% of top speed for slower
  vehicles), top speed, braking, skidpad g, handbrake slide, the climb and the jump.
- **Drawing** (`pav_view::vehicles`): a `body_asset` prop (a car's or a helicopter's) placed on
  the ground under the centre, its door parts (`door_l`, `door_r`, or a group) swung by the
  doors, parts in a dented zone pushed in, lamp parts lit by state (`head_*`, `tail_*` brighter
  braking, `rev_*`, `siren_*` red and blue in turn); `wheel_asset` at each wheel (authored at
  0.33 m radius, hub toward +x); busts in taken seats; smoke and fire by damage. A
  helicopter's body turns its `rotor` group by `VehicleView::rotor` about the mast (up through
  the group's middle) and its `tail_rotor` group 1.7 times as fast about its own axle (the way
  the group is thinnest); crewed, its `beacon*` parts blink and `nav*` lights glow. Without a
  body prop (or when it is missing): the box with a cabin, wheels and lamps, or a helicopter's
  cockpit, tail, crossed blades and skids. `pav_view::assets::emit_asset_tweaked` draws any
  asset with per-part turns, offsets and glow.

## Characters
The biped (`pav_core::puppet::PuppetDef`; a room's `look = { .. }`, a game's own looks) is
built from its proportions (`head_radius`, `neck` — 0 keeps 0.55 × the head radius —
`torso_length`, `leg_length`, ...) and dressed in `dress`, from the skeleton every animation
path produces (procedural, moves, clips, low-detail characters alike), so what it wears follows
the head and torso. `hair` = `buzz | short | long | bun | ponytail | curly | afro | bald` in
`hair_color` (a cap of hair with its hairline above the eyes, plus a hanging part, bun or a
tail that swings as it walks), `beard` = `stubble | mustache | goatee | full`. `gear`: `helm` =
`cap` (a beanie) `| ballcap | hardhat | tactical | hood` and Shardfall's armour helms; under
headwear only the hair at the nape shows (and long hair or a ponytail below it), a hood hides it
all. `glasses` (a colour: sunglasses in place of the eyes), `bag = backpack | shoulder` with
`bag_color`, `badge`, `vest` and `tie` (colours; empty = none). Each is a few rounded cones; the
new fields are left out of a look's serialization while unset, so older looks keep their bytes.
`Rng::fork(salt)` gives choices added to old content (a crowd's hair and accessories) a stream of
their own without shifting the draws after them.

## Radio and voices
A station is data (`pav_core::radio::StationDef`: genre, tempo range, seed, slot length, title
and artist words, DJ); `radio::at(st, clock)` gives the song on air and the seconds into its
slot, live on the clock the game keeps. The game hands the host `present::Music` (station, song,
offset, volume, muffle, `segments`) in its `AudioScene`; `pav_audio::music` renders it.
- **Genres:** `synthwave` (gated snares, arpeggios, saw leads), `boombap` (swung sixteenths,
  vinyl, electric piano, sub bass), `surf` (driving drums, driven square guitars through a
  spring, tremolo picking), `cumbia` (güiro, accordions, bouncing bass), `smooth` (brushes and
  ride, seventh chords, a filtered-saw sax with vibrato), `talk` (no songs). Songs have
  sections (`music::sections`: intro, verses, choruses, a bridge in longer songs, outro); each
  note is a function of the time since it began, so a song plays from any offset. After the
  song the station's ident (its own motif and key, from its seed) and a quiet bed.
- **Talk:** `radio::Segment { kind, start, seconds, voice, seed }` laid on a slot: `voice`
  (babble), `chime` (the station's sounder), `jingle` (a short bed under an ad). The music dips
  under a voice; a talk station plays a news bed under its voices. The game shows the words
  (subtitles, cards); `radio::speech_seconds(text, rate)` says how long a line takes.
- **Voices:** `radio::Voice { pitch, formant, rate, energy, radio }` → `pav_audio::voice::Babble`
  (formants gliding between vowels, consonant noise, syllables in phrases with a falling pitch,
  `radio` band-limits and drives it like a two-way set). As a loop: cues `voice` and
  `voice.radio` (`pitch` 1 = 120 Hz, `param` liveliness), e.g. a police scanner.
- **Mix:** `AudioScene.ducking` is the decibels the radio and the ambience beds duck by
  (dialogue, menus); the mixer glides to it. `AudioScene.voice` is the voices' volume: a
  one-shot whose cue starts `voice.` plays at it, everything else at `effects`
  (`AudioScene::gain_for`; the app and the offline render alike).
- **Listening:** `audio_capture` renders a run's mix (events, loops, the radio and its talk) to
  .wav; a game's CLI calls `pav_tools::tools::register_sounds(its cue file)` so its own cues
  are in it. `music::render` and `voice::render` render a song or a line alone.

## Player settings and looks (present)
What a game's settings page needs from its host, and looks for frontend pictures:
- **Display:** `AppRequests.display: Option<DisplayRequest>` — `serial` (a new one is applied),
  `fullscreen` and `vsync` (the window's; a browser page leaves them to the browser), `quality`
  (`auto`: the host picks, Medium on a touch screen and Low on a software adapter, else High;
  or `low`, `medium`, `high`: the app's presets), `render_scale` (0.25-1, multiplies what the
  preset draws) and `dynamic` (resolution follows the frame rate on any device, not only touch).
  `pav_app` applies it to its quality preset, its scaler and the window.
- **Subtitles and contrast:** `UiModel.subtitle_scale` (0.6-2) sizes subtitles;
  `UiModel.high_contrast` draws backplates nearly opaque with a light outline and puts subtitles
  on a plate of their own.
- **Painterly and print looks:** `ViewIntent.stylize: Option<StylizeIntent { kind, size, mix,
  color }>` (`paint`, `halftone`, `sketch`; stroke, dot or hatch size in px; how much shows;
  how much colour stays) runs the view's stylize filter over the whole picture (a loading card,
  an intro).
- **Loading cards over the world:** `LoadingCard` on a `clear` backdrop draws no art of its own
  (the world shows: e.g. a character posed under `stylize`), only a scrim under the words;
  `tag` names the word before the tip (None: "TIP", empty: none); a card with no bar
  (`progress` < 0) has no spinner either.
- **Bodies:** `Sim::set_solid(id, false)` makes an entity's body stop colliding and stop rays
  (a fallen character: people walk over it, bullets and sight lines pass it).
- **Particles from a game:** `SimEvent::Fx { preset, pos, dir, scale }` draws one burst of a
  `pav_view::fx` preset (`smoke`, `sparks`, `dust`, `splash`, `exhaust`, `trail`...; an unknown name draws
  `fire`): a dozen particles at scale 1, thrown along `dir` when it is not zero. Push it from
  `pre` or `post` like a sound. `SimEvent::Splash { pos }` throws water up with rings on the
  surface.
- **Attract card:** a `TitleCard` with `small_logo` puts the logo and caption top left and its
  `prompt` (no button glyph) breathing at the bottom right; set `UiModel.perf = false` while it
  is up (the FPS readout shares the corner).

## Urban kit (pav_world)
`pav_world` turns a district file (TOML) into an immutable `City` (`City::from_toml`, a pure
function of the text: build once, share as `Arc<City>`). The city is a
`pav_core::region::RegionProvider`: hand it to `Sim::set_region_provider` with
`StreamSettings` and streaming loads its 32 m chunks around the player, vehicles and
`world.interest` points; `PlayFrame.far` takes `city.far` (low-detail view of everything) and
`PlayFrame.map` takes `city.map` (1 px/m picture). Paloma Bay is `content/freeway/district.toml`;
the small developer district is `content/freeway/dev_district.toml`.
- **Map:** `map` rows of characters (north first, 16 m `cell`s from `origin` [x, z]); `[legend]`
  maps a character to a `zone` or a `road` class (`alley`, `street`, `avenue`, `boulevard`,
  `channel`, `path`). Roads one character wide are streets (two lanes, parking, sidewalks);
  avenues and the boulevard are drawn two characters wide. Zones (`[zones.<name>]`): `ground`
  (concrete, grass, sand, water, asphalt, dirt, plaza, brush), lot widths/depth/setback, building
  `styles` (tower_glass, tower_concrete, stucco_shop, apartment, bungalow, shed, warehouse),
  heights, street dressing densities (`props`), `level` (ground offset; -0.15 = road level).
  `[zones.<name>.signs]` puts `names` on the sign bands of shops fronting the `roads` classes
  listed (each from the shop's own random stream), a `neon` share of them outlined in a tube of
  one of `neon_colors` that glows after dark.
- **Landmarks** (`[[landmark]]`): a cell rectangle taken over by an `assembly` (tower_bank,
  police, hospital, open, paloma_sign, lookout...), with a map `blip`; `level = true` flattens the
  terrain under it. A landmark with parts is built from them instead (`parts.rs`; all in its own
  frame: metres from its north-west corner, x east, z south, rectangles `[x0, z0, x1, z1]`,
  heights `y` above its ground, colours `#rrggbb`, `MAT/name` or `MAT/name #rrggbb`): `ground`
  (paving over the whole rectangle); `[[landmark.room]]` (walls round `rect` with `door`
  openings and `glass` runs cut in, `inside` lining, `floor`, `roof`, `parapet`, ceiling
  `lights`; its floor and doorways are `Indoor` walk tiles); `mass` (solid blocks, `cap`);
  `wall` / `fence` (lines, or round a rectangle with `gate`s: `wall`, chain-link `fence`,
  `rail`; `cover = true` makes low cover); `slab` (floors, decks on `piles`, canopies on
  `columns`, `walk`, `glow`); `ramp` (a wedge cars drive up, `rise` toward a side, `y0` → `y1`);
  `prop` (library props, rows of `count` × `step`, `cover`); `park` (lot places: `kind` names a
  vehicle archetype, `always` keeps one there — `City::lots`, for the game to fill); `sign`
  (wall words on an optional `board`, `neon` tube glowing at night, `pole`); `lamp` (glowing
  panels that light the room); `wheel` (a Ferris wheel: legs and deck baked, rim and cars drawn
  by the game turning from `City::wheels` — `WheelGeom::rim_at(t)`, `cars_at(t)`); `hull` (a
  ship moored in the water); `ladder` (a climbable strip up a wall face). Glass panes are
  invisible destructible colliders in visible frames (the renderer draws no transparency, so
  the inside shows) with a frosted `band`; `breakable` runs are listed pane by pane in
  `City::panes` (each box holds its pane, band, sill and mullions: a game breaks it with
  `Sim::break_blocks_in(min, max, from)`, debris flying from `from`; explosions break any glass).
  Gates and doors 2.6 m or wider keep the kerb outside free of parked cars.
- **Spots** (`[[spot]]`: `name`, `at` in cell coordinates, `yaw` degrees from north, `y` metres
  up on a deck or a roof): `City::spot`, `spot_height`; `landmark_at(p)` is the landmark with
  parts whose cells hold a point.
- **Terrain:** `terrain` rows (same size as the map: `0`-`9`, `a`-`z` × `terrain_step` m),
  smoothed into 4 m samples (`City::terrain`, `Terrain::height_at`); cells with height become
  meshes with exact colliders, roads on slopes are flat across. `City::ground_y(p)` is the
  walkable height anywhere (road, lot, terrain, water surface; in a landmark its paving, a deck
  people walk on, a room's floor).
- **Freeways** (`[[freeway]]`): a smoothed centre line in cell coordinates, deck `height`,
  `lanes` each way, `closed_start`, `broken_end`, and `[[freeway.ramps]]` (`from` beside the
  deck, `to` on a street stub, `kind` on/off). Deck and ramps are swept meshes with exact
  colliders; `City::freeways` keeps the sampled paths.
- **Channels:** `channel` road cells running north-south become a sunken bed (6 m) with sloped
  walls; roads crossing them keep their own characters and become bridges; `[[channel_ramp]]`
  adds ramps down the walls. Channel roads never join street roads in road roles.
- **Placements:** `[[jump]]` (a kicker wedge: `at` cell coords, `yaw`, length/width/height),
  `[[sign]]` (words on a post: `text`, `height` 3.2 m, letter `size` 0.9 m and `color`, default
  `#f4f1ea`; a `\n` in the text starts a second line; dark letters read against the sky) and
  `[[prop]]` (a library prop or a row of them, as a landmark's `prop` but with `at` in cell
  coords, standing on the ground there).
- **Lanes** (`City::lanes`, `lanes::LaneGraph`): every drivable lane as a polyline in its
  direction (right-hand traffic), connectors through junctions (straight/left/right, U-turns at
  dead ends), freeway and ramp lanes, channel lanes (closed to ambient traffic), lane-change
  neighbours, `Junction`s with `SignalPlan`s (`light(ns, t)`, `walk(ns, t)`: pure functions of
  time), `parking` spots, `nearest(p, filter)`, `route(from, to)` (A*) and `route_points`.
- **Walking** (`City::walk`, `walk::WalkMap`): 2 m tiles (sidewalk, crossing tied to its
  junction's signal, path, open ground, indoor: landmarks' rooms, where people can be put and
  walk but crowds neither spawn nor wander), `at(p)`, `random(rng, filter)`,
  `path(from, to, budget)`.
- **Cover** (`City::cover`): points along building walls facing walkable ground (high) and low
  walls and barriers (low), each with the direction away from its wall; `near(pos, threat, r)`.
- Checks: `cargo test -p pav_world` (district builds and is deterministic, the open lane network
  is one strongly connected piece, routes, signals, walking, cover); the game's `gtf citymap
  layers=lanes,signals,parking,walk,cover crop=[x0,z0,x1,z1]` draws them over the map.
