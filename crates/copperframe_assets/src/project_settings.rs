//! Project-wide settings kept in `project.json` (version 2 and later) and
//! edited in the editor's Project Settings panel.
//!
//! Every section is optional in the file: a missing section, or a missing
//! field inside one, takes its default, so version 1 files load unchanged.
//! The player reads the display and style sections when it starts; the
//! editor and `copperframe export` read the build section.

use copperframe_core::RetroStyle;
use copperframe_scene::{AudioBus, LookSource, SceneSettings};
use serde::{Deserialize, Serialize};

/// The game window, and the defaults a player starts with until they change
/// them in the game's settings screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DisplaySettings {
    /// Window size in logical pixels when the game opens windowed.
    pub width: u32,
    pub height: u32,
    /// Players start in fullscreen.
    pub fullscreen: bool,
    /// Players start with vsync on.
    pub vsync: bool,
    /// The game view covers the whole window at any size or shape (since
    /// project version 8). The picture keeps about the style's line count
    /// and widens with the window, so the vertical field of view is
    /// unchanged and wide screens show more at the sides. Off: the style's
    /// fixed internal size, scaled and centred with black bars.
    pub fill_window: bool,
}

impl DisplaySettings {
    pub const WIDTH_RANGE: std::ops::RangeInclusive<u32> = 320..=7680;
    pub const HEIGHT_RANGE: std::ops::RangeInclusive<u32> = 240..=4320;
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 960,
            fullscreen: false,
            vsync: true,
            fill_window: true,
        }
    }
}

/// Which look the game renders with. The content is the same either way:
/// switching never reimports anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphicsStyle {
    /// The style each scene was authored with.
    #[default]
    Scene,
    /// The PS1 preset (affine textures, snapping, nearest filtering).
    Ps1,
    /// The PS2 preset (filtered, mipmapped, per-pixel lit).
    Ps2,
}

impl GraphicsStyle {
    pub const ALL: [GraphicsStyle; 3] = [Self::Scene, Self::Ps1, Self::Ps2];

    pub fn label(self) -> &'static str {
        match self {
            Self::Scene => "As authored",
            Self::Ps1 => "PS1",
            Self::Ps2 => "PS2",
        }
    }

    /// The style to render a scene authored with `scene`: the preset's
    /// look with the scene's own fog and atmosphere (which belong to the
    /// level, not the console style).
    pub fn apply(self, scene: &RetroStyle) -> RetroStyle {
        let mut s = match self {
            Self::Scene => return scene.clone(),
            Self::Ps1 => RetroStyle::ps1(),
            Self::Ps2 => RetroStyle::ps2(),
        };
        s.fog = scene.fog;
        s.atmosphere = scene.atmosphere;
        s
    }
}

/// The game's look.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StyleSettings {
    /// The look players start with.
    pub default: GraphicsStyle,
    /// Whether the game's settings screen offers the PS1/PS2 choice. When
    /// false, the game always renders with `default`.
    pub player_can_change: bool,
    /// The project look (since project version 3): the console settings
    /// every scene set to [`LookSource::Project`] renders with. Its fog and
    /// atmosphere are not used; those belong to each scene.
    pub look: RetroStyle,
}

impl Default for StyleSettings {
    fn default() -> Self {
        Self {
            default: GraphicsStyle::Scene,
            player_can_change: true,
            look: RetroStyle::ps1(),
        }
    }
}

impl StyleSettings {
    /// The style a scene is authored with: its own, or the project look
    /// with the scene's fog and atmosphere. [`GraphicsStyle::apply`] then
    /// applies a player's PS1/PS2 choice on top.
    pub fn scene_style(&self, settings: &SceneSettings) -> RetroStyle {
        match settings.look {
            LookSource::Scene => settings.style.clone(),
            LookSource::Project => {
                let mut s = self.look.clone();
                s.fog = settings.style.fog;
                s.atmosphere = settings.style.atmosphere;
                s
            }
        }
    }
}

/// Defaults for Build > Export Game and `copperframe export`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildSettings {
    /// Export folder, relative to the project folder or absolute. Empty
    /// means `dist/<project name>`.
    pub export_dir: String,
    /// After exporting, run the exported game headless from its own folder
    /// to check that it starts.
    pub check_after_export: bool,
    /// Test script (relative to the project) the check runs instead of an
    /// idle run. Empty means an idle run.
    pub check_script: String,
}

impl Default for BuildSettings {
    fn default() -> Self {
        Self {
            export_dir: String::new(),
            check_after_export: true,
            check_script: String::new(),
        }
    }
}

/// Project-wide physics settings.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PhysicsSettings {
    /// Acceleration applied to every dynamic body (m/s², scaled per body by
    /// its rigidbody's gravity scale).
    pub gravity: glam::Vec3,
}

/// Largest accepted gravity component (m/s²).
pub const MAX_GRAVITY: f32 = 1000.0;

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            gravity: glam::Vec3::new(0.0, -9.81, 0.0),
        }
    }
}

impl PhysicsSettings {
    pub fn problem(&self) -> Option<String> {
        if !self.gravity.is_finite() || self.gravity.abs().max_element() > MAX_GRAVITY {
            return Some(format!(
                "physics.gravity must be finite and within ±{MAX_GRAVITY} m/s²"
            ));
        }
        None
    }
}

/// Gameplay scripting languages the project uses (since project version
/// 5). Rust game code (`game/`) is always available; these switch on the
/// script languages whose files the game loads from [`SCRIPTS_DIR`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScriptingSettings {
    /// Load `scripts/**/*.lua` as behaviour kinds `lua.<path>` (see
    /// [`crate::scripts`]).
    pub lua: bool,
    /// Compile `scripts/**/*.cs` and load its behaviours as kinds
    /// `cs.<name>` (since project version 6; see [`crate::csharp`]). Off
    /// by default because it needs .NET.
    pub csharp: bool,
}

impl Default for ScriptingSettings {
    fn default() -> Self {
        Self {
            lua: true,
            csharp: false,
        }
    }
}

/// Folder (relative to the project) that holds gameplay scripts.
pub const SCRIPTS_DIR: &str = "scripts";

/// One mixer bus.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BusSettings {
    /// Gain in decibels, [`BusSettings::DB_RANGE`].
    pub volume_db: f32,
    /// Silences the bus.
    pub mute: bool,
}

impl BusSettings {
    pub const DB_RANGE: std::ops::RangeInclusive<f32> = -60.0..=12.0;
}

impl Default for BusSettings {
    fn default() -> Self {
        Self {
            volume_db: 0.0,
            mute: false,
        }
    }
}

/// The project's audio mixer (since project version 4): a master bus and
/// one bus per [`AudioBus`], applied by the game and the editor's preview.
/// Players' volume sliders multiply on top.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AudioSettings {
    pub master: BusSettings,
    pub music: BusSettings,
    pub effects: BusSettings,
    pub voice: BusSettings,
    pub ambient: BusSettings,
    /// A limiter on the master bus that pulls peaks down before they clip.
    pub limiter: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master: BusSettings::default(),
            music: BusSettings::default(),
            effects: BusSettings::default(),
            voice: BusSettings::default(),
            ambient: BusSettings::default(),
            limiter: true,
        }
    }
}

impl AudioSettings {
    pub fn bus(&self, bus: AudioBus) -> &BusSettings {
        match bus {
            AudioBus::Music => &self.music,
            AudioBus::Effects => &self.effects,
            AudioBus::Voice => &self.voice,
            AudioBus::Ambient => &self.ambient,
        }
    }

    pub fn bus_mut(&mut self, bus: AudioBus) -> &mut BusSettings {
        match bus {
            AudioBus::Music => &mut self.music,
            AudioBus::Effects => &mut self.effects,
            AudioBus::Voice => &mut self.voice,
            AudioBus::Ambient => &mut self.ambient,
        }
    }

    pub fn problem(&self) -> Option<String> {
        let all = [
            ("master", &self.master),
            ("music", &self.music),
            ("effects", &self.effects),
            ("voice", &self.voice),
            ("ambient", &self.ambient),
        ];
        for (name, b) in all {
            if !(b.volume_db.is_finite() && BusSettings::DB_RANGE.contains(&b.volume_db)) {
                return Some(format!(
                    "audio.{name}.volume_db must be between {} and {} dB",
                    BusSettings::DB_RANGE.start(),
                    BusSettings::DB_RANGE.end()
                ));
            }
        }
        None
    }
}

/// A project name as a folder or file name: ASCII letters and digits, the
/// rest replaced by `_`.
pub fn file_slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let s = s.trim_matches('_').to_owned();
    if s.is_empty() { "game".into() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_defaults() {
        let d: DisplaySettings = serde_json::from_str(r#"{"width": 640}"#).unwrap();
        assert_eq!(d.width, 640);
        assert_eq!(d.height, DisplaySettings::default().height);
        // Projects from before version 8 fill the window.
        assert!(d.fill_window);
        let s: StyleSettings = serde_json::from_str(r#"{"default": "ps2"}"#).unwrap();
        assert_eq!(s.default, GraphicsStyle::Ps2);
        assert!(s.player_can_change);
        let b: BuildSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(b, BuildSettings::default());
        assert!(serde_json::from_str::<DisplaySettings>(r#"{"widht": 640}"#).is_err());
    }

    #[test]
    fn presets_keep_the_scenes_fog() {
        let mut authored = RetroStyle::ps1();
        authored.fog.enabled = true;
        authored.fog.start = 3.0;
        let ps2 = GraphicsStyle::Ps2.apply(&authored);
        assert_eq!(ps2.fog, authored.fog);
        assert_eq!(ps2.textures, RetroStyle::ps2().textures);
        assert_eq!(GraphicsStyle::Scene.apply(&authored), authored);
    }

    #[test]
    fn scenes_take_the_project_look_but_keep_their_fog_and_background() {
        let project = StyleSettings {
            look: RetroStyle::ps2(),
            ..Default::default()
        };
        let mut scene = SceneSettings::default();
        scene.style.fog.enabled = true;
        scene.style.fog.start = 4.0;
        scene.style.atmosphere.background = [10, 20, 30];
        // Older scenes keep their own look.
        assert_eq!(scene.look, LookSource::Scene);
        assert_eq!(project.scene_style(&scene), scene.style);
        scene.look = LookSource::Project;
        let s = project.scene_style(&scene);
        assert_eq!(s.textures, RetroStyle::ps2().textures);
        assert_eq!(s.fog, scene.style.fog);
        assert_eq!(s.atmosphere, scene.style.atmosphere);
    }

    #[test]
    fn slugs() {
        assert_eq!(file_slug("Lever Room!"), "Lever_Room");
        assert_eq!(file_slug("  "), "game");
    }
}

/// Game UI: the HUD and dialogue font and how fast dialogue types (since
/// project version 7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UiSettings {
    /// Font of HUD text, prompts, messages and dialogue:
    /// [`UiSettings::FONT_DEFAULT`] (the menus' font),
    /// [`UiSettings::FONT_PIXEL`] (the engine's built-in pixel font), or a
    /// project-relative `.ttf`/`.otf` file, which the menus use too.
    pub font: String,
    /// Characters per second dialogue types at; 0 shows each line at once.
    pub dialogue_speed: f32,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            font: Self::FONT_DEFAULT.into(),
            dialogue_speed: 40.0,
        }
    }
}

impl UiSettings {
    pub const FONT_DEFAULT: &str = "default";
    pub const FONT_PIXEL: &str = "pixel";
    pub const MAX_DIALOGUE_SPEED: f32 = 1000.0;

    /// The font file, when `font` names one.
    pub fn font_file(&self) -> Option<&str> {
        let f = self.font.trim();
        (f != Self::FONT_DEFAULT && f != Self::FONT_PIXEL && !f.is_empty()).then_some(f)
    }

    pub fn problem(&self) -> Option<String> {
        if !(self.dialogue_speed.is_finite()
            && (0.0..=Self::MAX_DIALOGUE_SPEED).contains(&self.dialogue_speed))
        {
            return Some(format!(
                "ui.dialogue_speed must be between 0 and {} characters per second",
                Self::MAX_DIALOGUE_SPEED
            ));
        }
        if let Some(file) = self.font_file() {
            let lower = file.to_ascii_lowercase();
            if !(lower.ends_with(".ttf") || lower.ends_with(".otf")) {
                return Some(format!(
                    "ui.font `{file}` must be \"default\", \"pixel\" or a .ttf/.otf file"
                ));
            }
        }
        None
    }
}
