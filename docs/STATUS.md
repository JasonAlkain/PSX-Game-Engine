# Status

Last updated: 2026-12-05 (README progress badges; multi-selection in the editor: Ctrl-click, Shift-click ranges, box select, group gizmo/duplicate/delete/inspector; game view fills the window at any size; HUD text and images, dialogue boxes, pixel font, Game UI settings; free mouse cursor, fixed views and clickable things, Seated point-and-click template; Assets panel manages scripts, folders, data files and deletes; scripting language chosen in the New project form; C# gameplay scripting on .NET 10, one script API for Lua and C#; scripts in the editor: Problems panel, Scripting settings, New Lua script; Lua gameplay scripting; Play mode pause, resume and step; audio mixer and sound preview; project look shared by scenes; scene workflow: new/save as/rename/move/delete; hierarchy search, collapse and drag-and-drop; project settings panel; dockable editor panels, toolbar, snapping, asset browser; editor-only workflow: project hub, automatic asset import, Build menu; crash and bug reporting; renamed to Copperframe Engine; Milestone 6: hardening and platform evidence; all six milestones implemented, Windows 11 automated checks run on 2026-11-05, hand checks outstanding).

## README progress badges (2026-12-05, v0.18.1)

The README shows three rows of badges under the header: latest itch.io
release, the version in `Cargo.toml` on `main` and on `testing`, milestones
(6/6, a static badge to edit by hand), an itch.io download link; CI on
`main` and `testing`, the docs build and a wiki link; last commit, open
issues and pull requests, Rust 1.97, wgpu 30 and the MIT licence. CI now
also runs on pushes to `testing` so its badge has a result to show.

## Select several entities (2026-12-05, v0.18.0)

The editor can select more than one entity. In the hierarchy, `Ctrl`+click
toggles a row, `Shift`+click selects the rows between the last click and
this one (`Ctrl+Shift` adds the range) and `Shift+↑/↓` grows the range. In
the viewport, `Ctrl`+click toggles, `Shift`+click adds, and dragging off the
gizmo draws a box that selects every model whose bounding-box centre is
inside it. `Ctrl+A` selects everything. The gizmo sits on the active (last
clicked) entity and the rest follow: the same move, each turning or
scaling about its own pivot. Duplicate, Delete, Snap selection to the grid,
hierarchy drag and drop and the inspector's transform fields act on the
whole selection, each as one undo step (`History::execute_group`), with a
selected child going along with its selected parent. Components are still
edited one entity at a time. Not checked on Windows 11 yet.

## Fill the window at any size (2026-12-04, v0.17.0)

The game view now covers the whole window or screen, with no black bars.
**Project settings > Window > Fill window** (on by default, `project.json`
v8 `display.fill_window`) keeps about the style's line count in
whole-number pixel blocks (1080p renders 480 × 270 at 4×, 1440p and 4K
427 × 240) and widens the picture with the window, so the vertical field of
view stays the camera's own setting and wide or ultrawide screens see more
at the sides. When the window height is not a multiple of the block size
the last row or column of blocks is up to one window pixel short. With Fill
window off the old fixed frame (internal size, integer or fit scaling, black
bars) is used. The editor's **Game frame** view shows the picture the game
renders at the project's window size. Not checked on Windows 11 yet.

## Wiki stays published (2026-12-04, v0.16.2)

The wiki at https://jasonalkain.github.io/PSX-Game-Engine/ was sometimes a
404. Cause: the repository's Pages source was "Deploy from a branch"
(main, `/docs`), so GitHub's own Jekyll build ran on every push to main and
replaced the mdBook wiki with a Jekyll render of `docs/` that has no index
page. The wiki came back only when a later push touched `docs/wiki`.
The real fix is a repository setting: Settings > Pages > Source:
**GitHub Actions**. `docs.yml` now also republishes daily, never cancels a
deploy half way, checks the live site answers after each deploy, and fails
with an explanation if the Pages source is a branch again.

## UI folder in Add component (2026-12-04, v0.16.1)

`psx.interactable` and `psx.dialogue` moved from Behaviours > Engine >
Interaction to a new top-level **UI** folder in the Add component menu,
between Audio and Behaviours, with pink card edges. Any behaviour a game
registers in a folder starting with `UI` goes there too.

## HUD elements, dialogue and the pixel font (2026-12-04, v0.16.0)

Gameplay can place text and images on the HUD (`Ctx::set_hud` with
`copperframe_game::hud::HudElement`; `hud_text`, `hud_image`,
`hud_remove`, `hud_clear` in Lua and C#). Positions use a canvas 240 units
tall (as wide as the view's aspect) with nine anchors, so layouts match
across window sizes and styles. Images are project PNG/JPEG files loaded
by the game window on first use with nearest filtering.

Dialogue: `say(speaker, text)` queues lines in a box at the bottom of the
view that types them out (project `ui.dialogue_speed`, default 40
characters per second); the interact action completes then advances;
while it shows, nothing else is interactive and `psx.player` waits.
Lines log `dialogue` events and the end `dialogue_finished`. New built-in
`psx.dialogue` (prompt, speaker, `|`-separated lines, event, once).

Fonts: `project.json` v7 `ui {font, dialogue_speed}`; `font` is
`default`, `pixel` (the engine's own 5×7 bitmap font,
`copperframe_game::pixel_font`, drawn as squares) or a project `.ttf`/
`.otf` (also used by the menus). Project settings has a **Game UI** page.
The Seated template uses the pixel font and adds a radio that talks.

Verified by CI only. Not yet checked on Windows 11.

## Mouse cursor, fixed views and clickable things (2026-12-04, v0.15.0)

For seated and point-and-click games. Gameplay can free the mouse cursor
(`Ctx::set_cursor_free`, `ctx:set_cursor_free` in Lua and C#): the game
window then shows it, stops mouse look and passes its position over the
3D view to the simulation (`ActionState::pointer`, normalised device
coordinates, with the view's aspect). With a free cursor the interaction
check casts its ray from the camera through the cursor instead of the
player's aim, so existing `interaction_prompt`/`on_interact` behaviours
(Rust, Lua, C#) work by clicking; the prompt follows the cursor and the
cursor becomes a hand over usable things. New `Ctx` methods: `pointer`,
`pointer_ray`, `pick`, `hovered`, `active_view`, `set_active_view`, all
also in the shared script API (49 methods) with C# bindings.

New built-in behaviours: `psx.view` (a fixed view: owns the camera while
active, freezes `psx.player`, sets the cursor mode, optional look limits
that follow the cursor or mouse, switched with the messages
`activate`/`deactivate` or an input action) and `psx.interactable`
(prompt; on use shows text, sends a message to a target, logs an event,
optionally once). A new project template, **Seated point-and-click**
(`--template seated`), uses both with no code. Headless scripts gained a
`pointer` per step (`psx_script` v2; v1 unchanged).

Verified by CI only (the cloud session that wrote it could not reach
crates.io). Not yet checked on Windows 11.

## Scripts and files in the Assets panel (2026-11-06, v0.14.0)

The Assets panel shows `scripts/` beside `assets/` and `scenes/`, with a
**Scripts** filter. **Create** (and right-click menus) makes folders in any
of the three, scenes, Lua and C# scripts (through the New script dialog,
in the open scripts folder) and `.txt` or `.json` data files in `assets/`.
Scripts, data files and assets **Open** in the system's program for them.
**Delete…** works on assets, scripts, data files, scenes and folders: it
moves them (an asset with its `.meta.json`) to `.psx/deleted/` and first
lists the scenes that use the asset, the script's behaviour or the scene.
Shared rules in `copperframe_assets::files`. Material files were not added:
materials come from models plus per-entity overrides.

The New project form (and `copperframe new --scripting lua|csharp`) picks
the scripting language: Lua by default, or C#, which turns C# on and Lua
off in `project.json` and warns when no .NET 10 SDK is found.

Not yet checked on Windows 11.

## C# gameplay scripting (2026-11-05, v0.13.0)

Behaviours can be written in C#. With `scripting.csharp` on
(`project.json` v6; off by default, v5 files migrate), the game compiles
`scripts/**/*.cs` with the .NET SDK (`dotnet build`, into `.psx/csharp/`,
only when a script or the engine changed) and hosts the .NET 10 runtime in
the game process (`netcorehost`; the child-process architecture is
unchanged). Each public class deriving from `Copperframe.Behaviour` is a
behaviour kind `cs.<snake_case>` with inspector fields from its public
fields (number, bool, text, entity), `[Help]`, `[Hide]` and
`[Behaviour(Description, Folder, Name)]`, and the usual callbacks plus
`Prompt`. Lua and C# share one `ctx` API (`copperframe_game::script_api`,
42 methods), so the two cannot drift apart; a test fails when a method has
no C# binding. Compiler errors are diagnostics with file, line and code;
an exception switches off that behaviour and is reported with the line in
the script (from the PDB), the entity and the callback. Exports build the
scripts first and carry the compiled assembly without sources.

In the editor: a **C# scripts** switch and the `.cs` scripts with their
kinds on the Scripting page; **New script…** offers Lua or C# (class name,
folders become the Add component folder); saving a `.cs` file rebuilds and
updates the inspector; C# cards show **Edit script**; the Problems panel
shows compiler and runtime errors.

Fixed: exports left out `scripts/`, so an exported game with Lua
behaviours did not play.

Verified on Linux with .NET SDK 10.0.114: 7 integration tests (schema,
fields and folders, movement over 60 ticks, messages between classes, game
state, events, prompts, exceptions with lines, compiler errors, the
project switch, the template compiling, every ctx method bound) and unit
tests for names, templates, the build stamp and compiler output parsing.
By hand under Xvfb: a compiler error was listed at start with its line,
deleting the file cleared it within 2 s, a C# class appeared in Add
component under its folder and was attached with its fields, Play showed a
C# exception at the right line in the game and in the Problems panel, and
New script › C# `Puzzles/Lever` created and attached `cs.lever`. The first
build of a project takes about 25 s, later ones 1 to 2 s. Not yet checked
on Windows 11 (CI runs the tests on Windows with .NET 10).

Limits: players need the .NET 10 runtime; C# is not sandboxed and an
endless loop hangs the game; a running game keeps the scripts it started
with (.NET cannot unload them).

## Scripts in the editor (2026-11-05, v0.12.0)

The editor works with Lua scripts directly:

- A **Problems** panel lists scripts that do not load (from the game's
  schema) and errors raised during Play (sent by the game on stdout as
  `copperframe_script_problem` lines), with the file, line, entity,
  callback and tick, the lines around the error read from the file, and
  **Open**. It opens by itself when a new problem appears; the status bar
  counts them.
- **New Lua script…** (Game menu, Add component > Behaviours > Scripts,
  Project settings > Scripting) checks the name, writes a template to
  `scripts/`, adds the behaviour to the selected entity (one undo step)
  and opens the file in the system's editor for `.lua`.
- **Project settings > Scripting** switches Lua on or off and lists the
  scripts with their kinds and problems. Saving a change reads the
  behaviour kinds again.
- The folder watcher includes `scripts/`: saving a script updates the
  inspector and Add component without **Reload behaviour kinds**, and the
  editor reads the kinds at start when the project has scripts.
- Lua behaviour cards show the file and **Edit script**.

Fixed: the editor (and `copperframe schema --project`) did not list Lua
kinds for projects without a `game/` crate, because the stock player was
asked for its schema without `--project`. Fixed: the message for a script
with an invalid name contained runs of spaces.

Still to do: opening a script at the error line (the system handler opens
the file; editors differ in how to pass a line), and reloading scripts while
the game runs. (C# followed in 0.13.)

Verified on Linux under Xvfb with a Lua-only project: the Problems panel
opened at start with a syntax error (line 3 excerpt), Play added a runtime
error at tick 90 with its excerpt, New Lua script `puzzles/door` wrote
`scripts/puzzles/door.lua`, attached `lua.puzzles.door` to the selected
entity and the watcher re-read the kinds; the Scripting page listed the
three scripts. Unit tests cover name checks, the template, script listing,
diagnostics serialisation, the problem line protocol and the panel's
load/runtime bookkeeping. Opening files with the system handler was not
checked (the container has none). Not yet checked on Windows 11.

## Lua gameplay scripting (2026-11-05, v0.11.0)

Behaviours can be written in Lua 5.4 (mlua, Lua compiled in, nothing to
install). `scripts/**/*.lua` become behaviour kinds `lua.<path>` in the same
registry as Rust behaviours, so scenes, the inspector (through
`--schema`), saves and headless tests handle them unchanged, in game
crates and in the stock player. `project.json` v5 adds `scripting {lua}`
(on by default; v4 files migrate). Scripts declare typed fields and the
usual callbacks and reach the simulation through a `ctx` table with about
40 methods (transforms, physics, raycast, sound, animation, input,
messages, events, game state, scene flow). The Lua state is sandboxed (no
file or OS access) and seeded for determinism. A callback error or an
endless loop switches off only that behaviour and becomes a diagnostic
(file, line, entity, callback, tick) in the log, the game window and
headless reports, where it fails the run; scripts that do not load are
reported at start.

Not done yet (next PRs): editor support beyond the inspector (Project
settings page, New script, a Problems panel, opening a script at the
error), reloading scripts while the game runs, and C# (waiting on the
runtime decision).

Verified on Linux: 13 integration tests in
`crates/copperframe_game/tests/lua_scripts.rs` (schema and folders,
parameters, messages, events and state, runtime errors with line numbers
and switch-off, bad `ctx` arguments, the instruction budget, load errors,
headless failure, sandbox and repeatable random numbers, the project
switch, `ctx` inside coroutines, every `ctx` method documented on the wiki
page) and the stock player running a Lua-only project headless. Release
build: 200 scripted entities, 600 ticks in 0.28 s. Not yet verified on
Windows 11 beyond CI (which builds Lua with MSVC).

## Play mode pause, resume and step (2026-11-05, v0.10.0)

The editor can pause, resume and single-step a running game. Play starts
the game with `--control stdin`; Pause/Resume (F6) and Step (F7, one
60 Hz tick) are lines on its stdin, and the game reports its state and
tick back on stdout (`copperframe_play_status` v1, shown on the toolbar
and in the game window's corner). Steps run through the normal
`Simulation::tick`, so they match headless runs. Stop now asks the game to
close (unload and `Game::shutdown` run) and kills it after 3 s; a game
whose stdin closes exits, so a crashed editor or a killed `cargo run` no
longer leaves the game running. The child-process design is unchanged.

Verified on Linux (Xvfb, lavapipe): protocol and pacing unit tests; the
debug `lever_room` driven by hand-written commands (pause at tick 0, step
1 then 30 → tick 31, an invalid `step 0` reported and ignored, resume for
0.5 s → about 30 more ticks, stdin closed → exit 0); the editor's
toolbar Pause, three Steps (*Paused · tick 3* in the editor and the game
window), Resume and Stop with the game closing cleanly. Not yet verified
on Windows 11.

## Audio mixer and sound preview (2026-11-05, v0.9.0)

A project mixer in `project.json` v4 (`audio`): Master plus Music, SFX,
Voice and Ambient buses with volume and mute, and a limiter on Master.
Audio sources route to any bus (scene format 8). The game builds the mixer
with kira sub-tracks and applies it on start; players' volume sliders
multiply on top. A new `copperframe_audio` crate holds the mixer, meters
(a peak effect on every track, with clip detection) and the editor's
sound preview. The editor gains an **Audio mixer** panel (faders, dB,
mute, editor-only solo, peak meters with hold and clip lights, limiter)
editing the Project settings draft, an **Audio** page in Project
settings, and preview controls for sounds in the Assets panel (play,
pause, stop, seek, position and duration, preview volume, bus).

Not done, on purpose: per-bus effects (EQ, reverb, compression per bus)
and mixer snapshots; kira supports them but there is no game feature that
needs them yet. A running game does not follow mixer edits until the next
Play (it is a separate process). Meters reflect editor previews only.

Verified on Linux: unit tests on kira's mock backend (bus routing, mute,
solo, limiter, metering and clipping, preview play/pause/seek/stop, game
emitters on the project mixer), and the panel and preview controls under
Xvfb. The container has no sound device, so nothing was listened to. Not
yet verified on Windows 11.

## Project look and scene overrides (2026-11-05, v0.8.0)

Shared settings now live at project level with per-scene overrides. Global
already: window, input, physics, build, the player's PS1/PS2 default. New:
the project look (`project.json` v3 `style.look`), the console look every
scene set to *Project look* renders with in the editor, player and
benchmark. Fog, background, lighting and start camera stay per scene.
Scenes gain `settings.look` (scene format 7). Scenes from before keep their
own look, so nothing changes until you switch them, one at a time in Scene
settings or all at once from Project settings > Look (after a
confirmation, keeping fog/background/lighting). New scenes and new
projects use the project look. The viewport previews unsaved project look
edits.

Verified on Linux (Xvfb): switching the example room to the project look,
the Look page, and a live PS2 preview from the draft. Unit tests cover the
resolution (`scene_style`), the v6 scene and v2 project fixtures, and the
v7 round trip. Not yet verified on Windows 11. Audio settings became
project-level in v0.9.0 (below).

## Scene workflow (2026-11-05, v0.7.0)

New Scene (Ctrl+N, File menu, Assets panel Create and right-click) with a
name, folder and template (Empty or Basic), never overwriting a file and
asking about unsaved changes first; Save Scene As (Ctrl+Shift+S, new scene
ID, keeps editing the copy); Open Scene > Browse… and Recent Scenes
(`.psx/recent_scenes.json`). The Assets panel lists scenes under a
`scenes` root and a Scenes filter: double-click opens, right-click renames,
deletes (to `.psx/deleted/`) or sets the start scene, drag onto a folder
moves. Renames and moves update the start scene, recent list and
behaviour parameters equal to the old path in every scene. The Hierarchy
header shows the open scene and an unsaved marker.

Verified on Linux (Xvfb): Ctrl+N with the Basic template, the Scenes
filter, the unsaved prompt on double-click (Save, then switch), the Save As
dialog. `session::tests::scenes_save_as_move_delete_and_keep_references`
covers the file operations and reference updates. Not yet verified on
Windows 11 (including the Browse… file dialog).

## Hierarchy panel (2026-11-05, v0.6.0)

The Hierarchy has a case-insensitive name search that keeps matching
entities' parents visible (dimmed), collapsible parents (state kept per
entity for the editor session), alternating row shading with hover,
selection and drop indicators, in-place rename (double-click or F2),
right-click menus, arrow-key navigation, and drag and drop to reorder,
reparent or move to the scene root. Drops go through the new
`move_entity` command (undoable, also in batches): cycles and parenting a
rigidbody are refused, world position is kept by default, and the order
is the scene file's entity order. Only visible rows are laid out.

Verified on Linux (Xvfb, lavapipe, debug editor on a copy of
`examples/room`): search, collapse, drag into a parent, a refused drop
(red), rename, and undo of a move; unit tests cover rows, search, drop
resolution and the command's revert. Not yet verified on Windows 11.

## Project settings (2026-11-05, v0.3.0)

A **Project settings** panel (toolbar cog, **File > Project Settings…**) edits
settings for the whole game as a draft with Save/Revert: name and start scene,
the game window size and first-run fullscreen/vsync, the default PS1/PS2 look
and whether players may change it, the default keys (`input.json`, with custom
actions), and export defaults (folder, start check and its script). They are
stored in `project.json` (format version 2; version 1 loads with defaults) and
used by the player, Build > Export Game and `copperframe build`. Layouts saved
by older editors gain the panel, closed.

Verified on Linux (Xvfb, lavapipe): the panel opens from the cog, pages
switch, and Save writes version 2 with the change. Not yet verified on
Windows 11; the player's use of the window size and first-run defaults is
covered by unit tests, not by a windowed run.

## Editor layout and tools (2026-11-04)

Panels are dockable, resizable and closable (`egui_tiles`), with a **Window**
menu and a saved layout; **Scene settings** is its own panel. A toolbar holds
the Move/Rotate/Scale tools (Q/W/E, with rotate and scale gizmos new), World /
Local axes, Frame, grid snap steps, vertex snap (hold V) and model snap, view
options and Play/Stop. The viewport fills its panel (**Game frame** keeps the
old letterboxed view) and **Sharp** views the scene without the retro effects.
The Assets panel is now a browser with folders, tiles, texture thumbnails,
search and drag into the viewport. The editor has a copper theme.

Cube and quad primitives are split into 4×4 quads per face, because entities
scale them up to whole walls and one quad warped badly under affine UVs. This
reduces the warping but does not remove it: it is the PS1 effect, and Sharp or
Affine UVs off turn it off. Primitives can now tile their texture by world size
(`tile_size`, scene format 4), so scaled walls no longer stretch it. The example
room uses it, and its reference images are regenerated on llvmpipe for these
visual changes.

Game crates created on Windows no longer get `//?/` paths, and existing ones
are repaired when their game target is resolved.

Verified on Windows 11 (NVIDIA, Vulkan) in the running editor on a copy of the
Lever Room: selecting, Q/W/E, moving, rotating, scaling, undo, closing and
reopening a panel, docking a tab elsewhere, vertex snap, model snap, Sharp, Game
frame, the grid, asset folders, thumbnails and dropping a model in the viewport.
The layout was seen to persist between runs. A copy of a project with the
`//?/` manifest repaired itself, built and passed its walkthrough.

## Editor-only workflow (2026-11-03)

Making a game no longer needs the command line. Started without a project,
the editor opens a **project hub**: recent projects (open, show in folder,
remove), Open project (native folder picker via `rfd`), and New project
(name, location, template Empty / Starter / Lever Room, optional Rust game
code); a new project opens at once. `cargo editor` (alias in
`.cargo/config.toml`) starts it from the source tree. The editor watches
`assets/` and `scenes/` (1 s polling, reported once files are stable):
new files are registered, changed loaded assets are reimported in place, and
a scene changed on disk reloads (or asks, with unsaved edits). New **File**
items switch project and scene (New/Open Scene, Set as Startup Scene). A
**Build** menu runs Validate, Export Game (with Browse…), Run Test Script and
Advanced > Benchmark in the background with a results window. Projects with
game code show an install prompt when Rust is missing. Projects without
game code can now be exported from the editor, including from the itch.io
bundle (it copies the bundle's `NOTICES.txt`). Templates and the headless
runners moved into `copperframe_assets` and are shared with the CLI
(`copperframe new --template`).

Verified on Linux under Xvfb with lavapipe: hub start, New project
(Lever Room) opens the project and records it in `recent_projects.json`, a
PNG copied into `assets/` registers within the poll interval, Build >
Validate and Run Test Script show results, Build > Export Game on a
starter project without game code exports and passes its check run, and an
external scene edit reloads. Unit tests cover templates, the recent list,
the watcher and scene switching. Keyboard input to the hub form could not
be driven under Xvfb (no window manager), and the native folder picker and
the Windows behaviour are not verified.

## Editor responsiveness and lock recovery (2026-11-03)

The editor redraws on demand instead of every frame (idle new project: about
2.3 CPU cores to 0 on lavapipe; example room with its animation preview: 2.3
to 0.3). A lock file left by a crashed editor no longer blocks the project:
the editor holds an OS file lock, so a leftover file is detected and
replaced. CI cancels superseded runs and has timeouts; Dependabot proposes
weekly updates. Verified on Linux (Xvfb + lavapipe); unverified on Windows 11.

## Crash and bug reporting (2026-11-03)

Every engine binary saves a crash report and a log file in the user's data
folder; the editor offers to email unseen crash reports (and Help → "Report
a bug…") as a draft in the user's own mail program, to
`zacharyaars+copperframeengine@gmail.com`. Games keep reports locally and
never offer that address. Release builds keep line tables. Verified on Linux
(Xvfb + lavapipe): a real startup panic produced a report, the editor showed
it on the next start. Opening the mail draft is unverified on Windows 11.
See [IMPROVEMENTS.md](IMPROVEMENTS.md) and ARCHITECTURE "Crash and bug
reports".

## Rename to Copperframe (2026-11-03)

Crates, binaries, the CLI (`copperframe`), window titles, test environment
variables and the OS settings/save folder now use the Copperframe name; data
formats (`psx_*` tags, `psx_style.json`, `.psx/`, `psx.*` behaviours) are
unchanged. See [MIGRATION.md](MIGRATION.md#rename-to-copperframe). The
editor, player and sandbox have the Copperframe window icon, and the editor
and player title screen open with a skippable splash. Verified on Linux
(Xvfb + lavapipe); the icon and splash are unverified on Windows 11.

## Working

Milestone 1 behaviour (window lifecycle, recoverable surface handling, fixed
60 Hz simulation with interpolation, input edges, fly camera, CI) is
unchanged. Milestone 2 adds the PS1 visual slice:

- **Internal-resolution rendering:** the world renders into a linear
  `Rgba16Float` + `Depth32Float` target (default 320×240, any 16–4096 size),
  then a composite pass upscales it into the window. With low resolution off
  the world renders at the native size of the on-screen rectangle.
- **Upscale and letterbox:** integer scaling (largest whole factor, centred,
  black bars) or aspect-correct fit. Windows smaller than the internal image
  fall back to fit. Camera aspect follows the internal image, never the window.
- **Vertex snapping:** clip X/Y quantised to the internal pixel grid with
  adjustable grid size (0.25–64 px) and strength; Z/W preserved; vertices at
  or behind the camera are left to the clipper.
- **Affine UVs:** `@interpolate(linear)` varying selected per frame, with a
  per-material opt-out.
- **Colour reduction and dithering:** 1–8 bits per channel in sRGB-encoded
  space, 4×4 Bayer dither anchored to internal pixels with adjustable
  strength. Independent of each other.
- **Fog and atmosphere:** linear distance fog (exact per-fragment distance),
  background colour, camera near/far.
- **Materials:** opaque, alpha cutout, alpha blended (sorted back-to-front per
  object), lit or unlit, smooth or flat shading, double-sided, tint; vertex
  colours preserved. Texture filtering and mipmaps are style settings
  (Milestone 5).
- **Style settings:** `RetroStyle` with PS1 and Clean presets, `Custom`
  detection, validation, versioned JSON file with atomic save and `.bak`
  copy, future-version rejection.
- **Comparison scene** in `copperframe_sandbox`: room and fogged corridor with
  pillars, tiled floor, brick walls, gradient panel, smooth and flat spheres,
  cutout fence, glass pane and the spinning crate. Keys 1–7 toggle each
  effect, `[ ]` and `- =` adjust bits and snap grid, `P` switches preset, `C`
  shows a split view (left current style, right effects off), F5/F9
  save/reload. The window title shows the active style.

## Milestone 3: authoring loop

- **Scenes:** versioned JSON scene files (`copperframe_scene`) with persistent UUID
  entity IDs, parent hierarchy (cycles, missing parents, depth > 64
  rejected), local transforms, primitive or imported-model meshes with
  per-entity material overrides, and per-scene style, lighting and camera
  start. Unknown fields and future versions are rejected; saves are atomic
  with a `.bak` copy; revisions detect concurrent edits.
- **Commands and undo:** nine commands shared by editor and CLI; failed
  commands change nothing; undo/redo restores exact state; drags merge into
  one step; dirty tracking survives undo back to the saved state.
- **CLI (`copperframe`):** `new`, `schema`, `validate`, `import`, `inspect`,
  `apply` (all-or-nothing batches, `--dry-run`, `expected_revision`,
  refuses while the editor is open), text or `--json` output, documented
  exit codes.
- **Assets:** `.meta.json` sidecars hold stable asset IDs; static glTF
  (`.gltf`/`.glb`) and PNG/JPEG import with the support matrix in
  ARCHITECTURE; malformed, truncated, out-of-project and unsupported files
  fail with a message, never a panic. A failed reimport keeps the last good
  GPU data; missing assets draw a magenta checker.
- **Editor (`copperframe_editor`):** egui menu bar, hierarchy, inspector (name,
  parent, position/rotation/scale, mesh, material overrides), scene
  settings (style preset and fields, lighting, camera start), assets tab
  (register, add to scene, reimport), console, status bar with dirty and
  revision state. Viewport renders with the scene's retro style; click to
  pick, translate gizmo with optional snapping, right-drag fly camera.
  Unsaved-changes and save-conflict dialogs; editor lock.
- **Example project:** `examples/room` (floor, walls, pillars, crates,
  imported models and texture), built by `examples/room/build_room.batch.json`.

Completion criteria from the brief:

| Criterion | Evidence |
| --- | --- |
| A room assembled in the editor survives restart with the same entities and assets | `copperframe_editor::session` test `room_survives_restart_cli_edit_and_undo` (create, import, save, reopen, compare IDs); manual Xvfb run: gizmo move, File > Save, restart shows the move |
| It can be modified through the CLI | same test applies a batch with `copperframe_scene::apply_batch`; `apps/copperframe_cli/tests/cli.rs` runs `copperframe new/import/apply/validate/inspect` end to end, including lock refusal |
| It stays valid after undo/redo and failed imports | same test undoes/redoes every step and validates; `scene_resources` GPU test breaks a model file and checks the last import is kept and drawn; 10 glTF fixture failure tests |

## Milestone 4: playable PS1-style MVP

Milestone 4 delivered the playable PS1-style MVP; Milestone 5 (below) adds
the PS2 workflow on top of it.

- **Gameplay runtime (`copperframe_game`):** `Game`/`Behavior` API with a registry
  and typed behaviour schemas; `Simulation` builds a `hecs` world from a
  scene and runs fixed 60 Hz ticks in a documented order; state map,
  messages, spawn/despawn, finish. Built-in `psx.player` (first-person
  character), `psx.camera_zone` (fixed cameras) and `psx.spin`.
- **Scene format v2:** collider, audio source and behaviour components,
  with v1 migration. Editor inspectors for all three (behaviour fields come
  from the game's schema) and collider wireframes (Edit > Show colliders).
- **Physics:** rapier3d static/kinematic/dynamic bodies, sensors with
  enter/exit events, ray casts, capsule character controller that also
  stops against moving kinematic bodies.
- **Input:** named actions in `input.json`, user rebinding in settings,
  mouse sensitivity and invert-Y, cursor capture, focus loss pauses.
- **Audio:** kira music/effects buses with volumes, looping, fades,
  spatial emitters and one listener; a missing audio device is a warning,
  not an error.
- **Player:** title screen, HUD (crosshair, prompts, messages), pause,
  settings, Continue from a save, finished screen; settings and saves in the
  OS user folders.
- **Headless runs:** `--headless --script` and `copperframe test-scene` run the
  same simulation without window, GPU or audio and print a JSON report.
- **Editor play mode:** F5 / Play runs the game as a child process on a
  copy of the current scene; Stop kills it; console shows its logs.
- **Export:** `copperframe build` and Game > Export produce a standalone folder
  (executable, data, licence notices) and verify it by running it.
- **Templates:** `copperframe new` writes a game crate (`game/`) with an example
  behaviour; `--no-game` projects use the stock `copperframe_player`.
- **Demo:** `examples/room` is "The Lever Room": walk, inspect objects, a
  locked door, pull a lever to open it, walk a corridor under a fixed
  camera with a humming machine, reach the exit.

Completion criteria from the brief:

| Criterion | Evidence |
| --- | --- |
| Edit the demo | Editor under Xvfb: inspector shows collider, audio and behaviour components with schema fields; collider wireframes; `apply` batches `build_demo` and `fixed_camera` build the demo through the command layer |
| Play it | Editor F5 launched the game on the `.psx/play` copy, logs streamed into the console, Stop ended it. Windowed player under Xvfb: title, walking, mouse look, "It won't budge" interaction, pause, settings, rebinding saved, quit-to-title save and Continue, fixed camera showing the player body, finished screen |
| Stop without changing the authored scene | `examples/room/game/tests/walkthrough.rs` checks the scene file bytes are unchanged after a full play; the simulation never writes the `Scene` |
| Export it | `copperframe build --project examples/room --out "<dir>/Lever Room"`: 18 files, 29.3 MiB, notices for 464 crates |
| Complete it in the standalone package | The exported executable, run from a folder whose path has spaces, completed `scripts/walkthrough.script.json` (535 ticks, `Finished`, all expected events). A windowed run of the export started, reached the game, and received keyboard input; completing it by synthetic mouse input under Xvfb was not achieved (see Not verified) |

## Milestone 5: PS2 workflow

- **PS2 preset** next to PS1 and Clean (editor Scene settings, sandbox `P`):
  640×448 fit, no snapping, perspective UVs, full colour, filtered
  mipmapped textures, per-pixel lighting. Style file v2 (`textures`,
  `shading`, `shadows`); v1 files get PS1 values.
- **Filtered and mipmapped textures:** full mip chains are always uploaded;
  the style chooses nearest/linear and mipmaps on/off per frame, so
  switching never reimports or re-uploads.
- **Skeletal animation:** glTF skins (≤ 64 joints, parent-first reordering)
  and clips (STEP/LINEAR, CUBICSPLINE approximated with a warning) import as
  importer version 2; GPU skinning in the retro pipeline (snapping after
  skinning); `animator` component (clip, speed, loop, autoplay);
  `Ctx::play_animation` crossfades between clips, `stop_animation` fades to
  rest, `AnimationFinished` events; editor viewport previews autoplaying
  clips; `copperframe import` lists joints and clips; `copperframe validate` warns about
  unknown clips.
- **Bounded local lights:** `light` component (colour, intensity, range),
  up to 8 nearest the camera, per vertex (PS1) or per pixel (PS2).
- **Shadow option:** `shadow` component draws a blob shadow on lit,
  upward-facing surfaces below the entity; style switch and opacity.
- **Scene format v3** with the three components (v1 and v2 load unchanged),
  editor inspectors for each, batch ops `set_light`, `set_animator`,
  `set_shadow`.
- **Player:** Settings > Graphics style (As authored / PS1 / PS2) renders
  the same content in either style.
- **Demo:** *The Lever Room* gains the caretaker (a generated skinned
  character with `idle` and `wave` clips, `room.caretaker` behaviour:
  talk, crossfade to the wave, fade back to idle), a ceiling lamp, coloured
  lights on the exit and the machine, and blob shadows (built by
  `examples/room/visuals.batch.json`).

Completion criteria from the brief:

| Criterion | Evidence |
| --- | --- |
| The same project can use either style without rebuilding content | `scene_resources::example_room_renders_in_both_styles_from_the_same_content` renders `examples/room` with its PS1 style and the PS2 preset from one upload (captures `target/tmp/room_ps1.ppm`, `room_ps2.ppm` inspected: caretaker, crates, pillars, blob shadow under the caretaker); windowed `lever_room --play` under Xvfb with `graphics_style` `scene` and `ps2` (screenshots inspected); style switching is a per-frame sampler/uniform choice |
| An animated character works | `copperframe_game` animation unit tests (clip end reported once, crossfade midpoint, reversed and held playback, non-finite input); `simulation::animated_models_play_crossfade_and_report_finished_clips`; `walkthrough::the_caretaker_waves_then_returns_to_idle` (scripted walk up, talk, `wave`, `AnimationFinished`, back to `idle`); GPU test `skinned_models_draw_in_their_animated_pose`; renderer image test `skinning_moves_vertices`; editor under Xvfb shows the caretaker's animator, light and shadow inspectors with the model's clips |
| Geometry and UVs are stable under the PS2 preset | Image test `ps2_preset_keeps_geometry_and_uvs_where_perspective_puts_them`: over six sub-pixel camera moves the far edge stays within 1 px and the texture boundary within 1.5 px of the perspective projection, while the same content under PS1 is off by more than 4 px (affine warping) |

## Milestone 6: hardening and platforms

- **Performance measurement:** every game executable has `--bench`
  (offscreen, no window or audio; real simulation; authored, PS1 and PS2
  styles; mean/p50/p95/max tick and frame times; adapter and driver in the
  report) and `copperframe bench --project` builds the game in release and runs it.
  CI runs a short benchmark on Linux as a smoke test.
- **Lifecycle:** a scene change frees cached CPU models and decoded sounds
  the new scene does not use, and the player releases GPU models and
  textures of the previous scene (`SceneResources::release_unused`). A
  soak test restarts the scene 50 times and checks entity, body, emitter
  and cache counts stay constant.
- **Regression coverage:** reference images of the example room (two
  poses × PS1/PS2, 320×240, caretaker mid-idle) in
  `crates/copperframe_runtime/tests/golden/`, compared with a tolerance on the
  llvmpipe reference adapter (as on CI); committed fixtures for scene v1
  and v2, style v1 and Milestone 4 player settings.
- **Docs:** [MIGRATION.md](MIGRATION.md) (every format version, importer
  versions, game API changes per milestone) and
  [PLATFORMS.md](PLATFORMS.md) (what ran where, and the Windows/macOS/
  hardware-Linux checklists).

Performance on the reference software adapter (llvmpipe, LLVM 20.1.2, 256
bits, Vulkan, in a container; release build; the walkthrough script as
input; 300 measured frames per style; frame = tick + render + wait for the
GPU):

| Output | Style (internal) | Frame mean | Frame p95 | Frame max | Tick mean |
| --- | --- | --- | --- | --- | --- |
| 1280×720 | PS1 (320×240) | 8.3 ms | 10.4 ms | 14.4 ms | 0.14 ms |
| 1280×720 | PS2 (640×448) | 12.1 ms | 14.9 ms | 20.8 ms | 0.16 ms |
| 640×480 | PS1 (320×240) | 5.4 ms | 7.2 ms | 13.9 ms | 0.12 ms |
| 640×480 | PS2 (640×448) | 8.3 ms | 10.0 ms | 22.7 ms | 0.14 ms |

The scene has 27 draws and 786 triangles. The simulation tick is far below
its 16.7 ms budget; on this CPU rasteriser even the PS2 style at 720p stays
under 16.7 ms at the 95th percentile. Hardware GPU numbers have not been
measured.

## Windows 11 run (2026-11-05)

Machine: Windows 11 Pro 10.0.26200, NVIDIA GeForce RTX 5090 (driver 610.88,
Vulkan backend) plus Intel UHD 770, two 1920 × 1080 monitors at 96 DPI.
Commit b0de56c on `main`. Run through a remote session on the machine;
windows were opened and closed by `--frames`, not played by hand.

| Check | Result |
| --- | --- |
| `COPPERFRAME_REQUIRE_GPU=1 cargo test --workspace --locked` | 285 passed, 1 failed, 1 ignored. The failure is `color_reduction_and_dither` ("164 is not a 5-bit level") on the RTX 5090; see Not verified |
| `cargo build --workspace --release --locked` | pass (53 s) |
| `copperframe validate --project examples/room` | pass, 0 errors, 0 warnings |
| `copperframe test-scene` with the walkthrough script | pass, 535 ticks, finished |
| `copperframe bench --project examples/room` (release) | about 0.16 ms per frame in every style at 1280 × 720 and 1920 × 1080; tick about 0.027 ms; 27 draws, 3696 triangles |
| `copperframe build` of `examples/room` (release) | pass; the exported game completed the walkthrough |
| Sandbox and editor windowed (`--frames`, release) | pass, exit 0; the editor left the scene file unchanged |
| `lever_room --play --frames`, as authored and PS2 | pass, exit 0, on the **debug** build: Windows Defender quarantined the release `lever_room.exe` (see Known limitations) |
| Audio | no missing-device messages; not listened to |

Seen on that machine but not caused by the engine: Vulkan layer errors from
an installed Social Club overlay in debug runs. The sandbox window shows
white for about 1.5 s before the first frame.

## Verification record

Environment: Ubuntu 24.04 container, Rust 1.97.0, Vulkan backend on Mesa
25.2.8 llvmpipe (software, "lavapipe"), Xvfb X11 display, no window manager.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `COPPERFRAME_REQUIRE_GPU=1 cargo test --workspace --locked` | pass: 207 tests, 1 ignored (a documentation example) |
| M5 image tests: linear filtering, mip averaging (trilinear distant texels ≈ the texture mean), point lights bounded and lit per vertex or per pixel, blob shadows (on lit floors only), skinning, PS2 geometry/UV stability | pass |
| M5 GPU tests: skinned model drawn in its animated pose; example room in PS1 and PS2 from the same resources, no validation errors | pass, captures inspected |
| M5 editor under Xvfb (debug): opens `examples/room`, Scene settings show PS2 and the new style switches, selecting Caretaker shows Animator (clip list from the model), Point light and Blob shadow inspectors; `--frames` exit, no wgpu validation errors | pass, screenshots inspected |
| M5 player under Xvfb (debug): `lever_room --play --frames 900` with graphics style "as authored" and "PS2" | pass, screenshots inspected |
| M6 reference images (example room, 2 poses × PS1/PS2) on llvmpipe; soak test of 50 restarts; `--bench` and `copperframe bench` (release, numbers above); migration fixtures | pass |
| M5 `copperframe build` of `examples/room` (release): 20 files, 29.6 MiB, 464 crates in NOTICES; the exported executable completed the walkthrough script headless (535 ticks, finished, no warnings) | pass |
| `copperframe test-scene --project examples/room --script examples/room/scripts/walkthrough.script.json` | pass, 535 ticks, finished |
| `copperframe build` of `examples/room` (release) with the walkthrough verification | pass |
| `copperframe new` then `copperframe test-scene`, with and without a game crate | pass |
| M4 windowed player and editor play mode under Xvfb (see the table above) | pass, screenshots inspected |
| `cargo build --workspace --release --locked` | pass |
| `copperframe validate --project examples/room` | pass, 0 errors, 0 warnings |
| M3 image test: emissive adds after lighting and is fogged | pass |
| M3 GPU test: imported model colour, missing-asset fallback, failed reimport keeps last import, ray picking | pass |
| M3 editor under Xvfb (release): opens `examples/room`, renders with PS1 style, click picking selects, gizmo drag moves a parent with its child, File > Save writes revision 2 and `.bak`, Edit > Undo marks dirty, quit with unsaved changes shows the dialog, "Quit without saving" exits and removes the lock, `--frames 120` exits cleanly; no wgpu validation errors | pass, screenshots inspected |
| Image test: vertex snapping (grid 4 puts every edge on a multiple of 4; strength 0 equals off) | pass |
| Image test: floor through and behind the camera with snapping + affine, 7 poses (only valid colours, floor reaches the bottom edge) | pass |
| Image test: affine vs perspective boundary row matches the analytic prediction (±1.5 px); material opt-out stays perspective | pass |
| Image test: 5-bit levels only; no dither = identical rows; dither = 4-row period | pass |
| Image test: sRGB vs UNORM output agree within 1 (no double gamma) | pass |
| Image test: integer 2× upscale equals the internal image block for block, bars black; fit fallback for a small window | pass |
| Image test: cutout holes show what is behind (either draw order); blended pane drawn after opaque regardless of order | pass |
| Image test: fog before start / partial / fully fogged / off | pass |
| Image test: flat shading gives ≤ 1 colour per triangle | pass |
| Comparison scene: 192 frames over 8 positions (inside walls, crate, below floor, grazing near plane, outside) × 4 yaws × 3 pitches (±89°) × 2 snap grids, no validation errors | pass |
| Split view: left half equals PS1 render, right half equals clean render | pass |
| `copperframe_sandbox --frames 120` and `--split` under Xvfb | pass, no wgpu errors |
| Resize 960×720 → 500×300 (1× with bars) → 200×150 (fit downscale) → 1280×720 (3× pillarbox) → 961×721, unmap/remap | pass, images inspected |

Debug images from the tests are written to `target/tmp/*.ppm`.

## Not verified

- **Windows 11 by hand** (primary target): the automated steps ran on
  2026-11-05 (section above), but nobody has yet played the demo through,
  rebound a key, resized or moved a window between monitors, used Alt+Tab
  with the mouse captured, opened the project hub, or checked crash reports
  there; see the checklist in [PLATFORMS.md](PLATFORMS.md).
- **`color_reduction_and_dither` on the RTX 5090:** the test finds a channel
  value (164) that is not a 5-bit level, so the colour reduction does not
  give exact levels on that adapter. It passes on lavapipe. Not yet
  investigated.
- **Keyboard style controls in a real window:** synthetic key events are not
  delivered without a window manager here. The key mapping is unit tested
  (`style_controls`), and every effect is exercised through the renderer API.
- **Editor keyboard shortcuts and fly camera** (Ctrl+S/Z/Y/D, Delete,
  right-drag + WASD): same reason; the menu items they trigger were
  exercised with the mouse. Windows manual check:
  `cargo run -p copperframe_editor --release -- examples/room`, move a crate with the
  gizmo, Ctrl+S, close, reopen, confirm the crate stayed; Ctrl+Z then close
  and confirm the unsaved-changes dialog; run
  `cargo run -p copperframe_cli --release -- inspect --project examples/room`.
- **High-DPI editor layout:** picking accounts for the scale factor in code
  and unit tests, but only scale 1.0 was run.
- Hardware GPUs, DX12 and Metal backends, macOS: only lavapipe on Linux
  was available.
- Performance on hardware GPUs: only the software adapter was measured
  (table above). Run `copperframe bench --project examples/room` on the target
  machine.
- **Audio output:** the container has no sound device. Audio playback paths
  are exercised headless (emitters, buses, fades are computed) and the
  missing-device path was seen in every windowed run; hearing the demo
  needs a real machine. Windows manual check:
  `cargo run -p lever_room --release`, confirm the machine hum gets louder
  near the machine and the volume sliders work.
- **Completing the demo windowed in the exported package:** under Xvfb the
  game received synthetic keys, but synthetic relative mouse motion arrives
  through the X server's pointer acceleration and cursor capture, so the
  scripted view turns were not reproducible and the lever could not be
  aimed at. The same executable completed the walkthrough headless.
  Windows manual check: `cargo run -p copperframe_cli --release -- build --project
  examples/room --out "%USERPROFILE%\Desktop\Lever Room"`, run
  `lever_room.exe` from that folder, finish the demo, quit, and confirm
  settings appear under `%APPDATA%\Copperframe Engine\the-lever-room\config`.
- **M5 in a window:** talking to the caretaker and switching the graphics
  style from the Settings menu were not driven by synthetic input here
  (focus and relative mouse issues as above); both are covered headless and
  by the settings file. Windows manual check: `cargo run -p lever_room
  --release`, walk to the caretaker on the right, press E, watch the wave
  blend back to idle; open Settings and switch Graphics style between PS1
  and PS2 while playing.
- Gamepads: not implemented.

## Known limitations

- Windows Defender can flag the unsigned release build of the demo game
  (`lever_room.exe`) as `Trojan:Win32/Bearfoos.A!ml`, a machine-learning
  detection, and quarantine it (seen 2026-11-05). The debug build and the
  editor were not flagged. The executables are not code-signed.
- The OpenGL ES fallback backend is untested: it needs float render targets
  (`Rgba16Float`) and `noperspective` interpolation, which some GLES 3.0
  drivers lack. Vulkan, DX12 and Metal support both.
- Transparent objects are sorted per object by origin distance, not per
  triangle.
- Local lights: at most 8 per view (the nearest to the camera), no
  per-object light selection; lights do not cast shadows. Blob shadows are
  discs (no real occlusion), at most 8, and only fall on lit materials.
- Animation: one skin per model, 64 joints, rotation/translation/scale
  channels only (no morph targets), CUBICSPLINE approximated as linear,
  two-clip crossfades (no layered or additive blending). The palette updates
  per simulation tick (60 Hz) and is not interpolated between ticks.
  Colliders of skinned models use the rest pose.
- Style is per scene (and per view); there are no per-material style
  overrides beyond `allow_affine`.
- C# scripts: players need the .NET 10 runtime; scripts are trusted code
  (no sandbox, an endless loop hangs the game); a running game keeps the
  scripts it started with.
- The sandbox comparison scene is still hard-coded Rust data; the editor and
  example project use scene files. Sprites/billboards are not implemented.
- Editor gizmos translate only; rotation and scale are edited numerically in
  the inspector. Copy/paste between scenes and drag-and-drop reparenting
  in the hierarchy are not implemented. (Later: gizmos rotate and scale,
  the hierarchy reparents by drag and drop, multi-selection in v0.18.0.)
- Asset hot-reload is manual (Assets tab: Reimport / Rescan assets folder); file watching is
  not implemented. Moving an asset outside the editor requires moving its
  `.meta.json` with it.
- glTF: no morph targets or PBR textures (see the support matrix in
  ARCHITECTURE). Imported models share one texture per primitive; glTF
  samplers are ignored (filtering is a style setting).
- Picking tests triangles on the CPU every click; fine for small rooms, not
  for scenes with millions of triangles.
- Saves hold the scene and the game state map, not the player's position;
  Continue restarts the saved scene at its start with the saved state.
- Collider sizes are multiplied by the entity's scale, so scaling an entity
  in the editor scales its collider too.
- The demo floor's texture is stretched over the whole floor (no UV
  tiling control yet).
- Software rendering can run slower than 60 Hz; the simulation then drops
  ticks rather than spiralling, so walks take longer in wall-clock time.
- A generated game crate depends on the engine by path, so it builds only
  while the engine checkout it was created from exists.
- Exports are about 30 MB because binaries are not stripped.
- Editor Game > Export needs a game crate; projects without one export with
  `copperframe build`.
- Gamepad input is not implemented.
- If `wgpu-hal` fails to create a replacement surface on Vulkan/X11 it panics
  internally (`expect` in wgpu-hal 30.0.1); this can only be reached when a
  live window's surface is lost twice in a row.
