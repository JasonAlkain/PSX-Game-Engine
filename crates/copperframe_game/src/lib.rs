//! Gameplay runtime for Copperframe Engine.
//!
//! - [`api`]: the game-facing API ([`Behavior`], [`Game`], [`Registry`]).
//! - [`sim`]: the runtime world built from a scene and advanced in fixed
//!   ticks; runs headless (no window, GPU or audio device needed).
//! - [`actions`]: named input actions and bindings files.
//! - [`physics`]: rapier3d integration (bodies, character controller,
//!   sensors, ray casts).
//! - [`animation`]: skeletal animation playback and crossfades.
//! - [`audio`]: kira integration (buses, spatial emitters, listener).
//! - [`hud`]: HUD text and images, dialogue boxes; [`pixel_font`]: the
//!   built-in pixel font.
//! - [`bench`]: offscreen frame and tick timing (`--bench`).
//! - [`control`]: editor Pause/Resume/Step of a running game
//!   (`--control stdin`).
//! - [`lua`]: Lua 5.4 gameplay scripts (`scripts/**/*.lua`) as behaviour
//!   kinds `lua.<path>`.
//! - [`builtin`]: engine behaviours (`psx.player`, `psx.camera_zone`,
//!   `psx.view`, `psx.interactable`, `psx.spin`).

pub mod actions;
pub mod animation;
pub mod api;
pub mod audio;
pub mod bench;
pub mod builtin;
pub mod control;
pub mod csharp;
pub mod headless;
pub mod hud;
pub mod launch;
pub mod lua;
pub mod physics;
pub mod pixel_font;
pub mod player;
pub mod script_api;
pub mod settings;
pub mod sim;

pub use api::{
    Behavior, BehaviorDescriptor, Entity, FieldDescriptor, FieldKind, Game, GameEvent, Params,
    Registry, ScriptDiagnostic, TimedEvent,
};
pub use sim::{CameraState, Ctx, Outcome, Simulation, TICK_DT, TICK_HZ};

pub use launch::main;
