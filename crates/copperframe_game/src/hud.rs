//! On-screen game UI requested by gameplay: text and images placed on the
//! HUD, and dialogue boxes.
//!
//! HUD positions use a **canvas 240 units tall** (as wide as the game
//! view's aspect: 320 at 4:3), so a layout looks the same at any window
//! size and graphics style; at PS1 resolution one unit is one pixel. An
//! element's `anchor` names both the point of the view it is placed from
//! and the point of the element that sits there: `top_left` with `(8, 8)`
//! is 8 units in from the top-left corner, `bottom_right` with `(-8, -8)`
//! is 8 units in from the bottom-right corner, `center` with `(0, 0)` is
//! centred. +x is right and +y is down.
//!
//! Elements stay until removed or until the scene changes.

use std::collections::VecDeque;

use serde::Serialize;

/// Height of the HUD canvas in units.
pub const CANVAS_HEIGHT: f32 = 240.0;
/// Text size used when none is given (units; one line of the pixel font).
pub const DEFAULT_TEXT_SIZE: f32 = 8.0;
/// Largest text size accepted (units).
pub const MAX_TEXT_SIZE: f32 = 120.0;
/// Longest HUD or dialogue text accepted (bytes).
pub const MAX_TEXT_BYTES: usize = 4096;
/// Most HUD elements at once.
pub const MAX_ELEMENTS: usize = 256;

/// Which point of the view (and of the element) a position refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    pub const ALL: [Anchor; 9] = [
        Anchor::TopLeft,
        Anchor::Top,
        Anchor::TopRight,
        Anchor::Left,
        Anchor::Center,
        Anchor::Right,
        Anchor::BottomLeft,
        Anchor::Bottom,
        Anchor::BottomRight,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Anchor::TopLeft => "top_left",
            Anchor::Top => "top",
            Anchor::TopRight => "top_right",
            Anchor::Left => "left",
            Anchor::Center => "center",
            Anchor::Right => "right",
            Anchor::BottomLeft => "bottom_left",
            Anchor::Bottom => "bottom",
            Anchor::BottomRight => "bottom_right",
        }
    }

    pub fn parse(name: &str) -> Option<Anchor> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|a| a.name() == name || (name == "centre" && *a == Anchor::Center))
    }

    /// The anchor point as fractions of a box: (0, 0) top-left, (1, 1)
    /// bottom-right.
    pub fn fraction(self) -> (f32, f32) {
        let x = match self {
            Anchor::TopLeft | Anchor::Left | Anchor::BottomLeft => 0.0,
            Anchor::Top | Anchor::Center | Anchor::Bottom => 0.5,
            Anchor::TopRight | Anchor::Right | Anchor::BottomRight => 1.0,
        };
        let y = match self {
            Anchor::TopLeft | Anchor::Top | Anchor::TopRight => 0.0,
            Anchor::Left | Anchor::Center | Anchor::Right => 0.5,
            Anchor::BottomLeft | Anchor::Bottom | Anchor::BottomRight => 1.0,
        };
        (x, y)
    }

    /// Top-left corner, in canvas units, of an element of `size` placed at
    /// `offset` on a canvas of `canvas` units.
    pub fn place(self, canvas: (f32, f32), offset: (f32, f32), size: (f32, f32)) -> (f32, f32) {
        let (fx, fy) = self.fraction();
        (
            canvas.0 * fx + offset.0 - size.0 * fx,
            canvas.1 * fy + offset.1 - size.1 * fy,
        )
    }
}

/// sRGB colour with alpha.
pub type Rgba = [u8; 4];

pub const WHITE: Rgba = [255, 255, 255, 255];

/// Parses `#rgb`, `#rrggbb` or `#rrggbbaa` (the `#` is optional).
pub fn parse_color(s: &str) -> Option<Rgba> {
    let hex = s.trim().trim_start_matches('#');
    if !hex.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    match hex.len() {
        3 => {
            let mut c = [255; 4];
            for (i, ch) in hex.chars().enumerate() {
                let v = ch.to_digit(16)? as u8;
                c[i] = v * 17;
            }
            Some(c)
        }
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(0)?, byte(2)?, byte(4)?, byte(6)?]),
        _ => None,
    }
}

/// What an element shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HudContent {
    /// Text in the project's HUD font; `\n` starts a new line.
    Text {
        text: String,
        size: f32,
        color: Rgba,
    },
    /// A texture asset (project-relative path, for example
    /// `assets/ui/map.png`). A size of 0 uses the image's own size in
    /// pixels as units; one of them 0 keeps the aspect.
    Image {
        path: String,
        width: f32,
        height: f32,
        tint: Rgba,
    },
}

/// One thing on the HUD.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HudElement {
    pub content: HudContent,
    /// Offset from the anchor point, in canvas units (+y down).
    pub x: f32,
    pub y: f32,
    pub anchor: Anchor,
}

impl HudElement {
    /// White text of the default size at the top-left corner.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            content: HudContent::Text {
                text: text.into(),
                size: DEFAULT_TEXT_SIZE,
                color: WHITE,
            },
            x: 0.0,
            y: 0.0,
            anchor: Anchor::TopLeft,
        }
    }

    /// An image at its own size at the top-left corner.
    pub fn image(path: impl Into<String>) -> Self {
        Self {
            content: HudContent::Image {
                path: path.into(),
                width: 0.0,
                height: 0.0,
                tint: WHITE,
            },
            x: 0.0,
            y: 0.0,
            anchor: Anchor::TopLeft,
        }
    }

    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;
        self
    }

    pub fn anchored(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Text size (text) or width and height (image), in canvas units.
    pub fn sized(mut self, w: f32, h: f32) -> Self {
        match &mut self.content {
            HudContent::Text { size, .. } => *size = w,
            HudContent::Image { width, height, .. } => {
                *width = w;
                *height = h;
            }
        }
        self
    }

    /// Text colour or image tint.
    pub fn colored(mut self, c: Rgba) -> Self {
        match &mut self.content {
            HudContent::Text { color, .. } => *color = c,
            HudContent::Image { tint, .. } => *tint = c,
        }
        self
    }

    /// Why the element cannot be shown, if anything is wrong with it.
    pub fn problem(&self) -> Option<String> {
        if !self.x.is_finite() || !self.y.is_finite() {
            return Some("the position must be finite".into());
        }
        match &self.content {
            HudContent::Text { text, size, .. } => {
                if text.len() > MAX_TEXT_BYTES {
                    return Some(format!("text is longer than {MAX_TEXT_BYTES} bytes"));
                }
                if !(size.is_finite() && *size > 0.0 && *size <= MAX_TEXT_SIZE) {
                    return Some(format!("text size must be between 0 and {MAX_TEXT_SIZE}"));
                }
            }
            HudContent::Image {
                path,
                width,
                height,
                ..
            } => {
                if path.trim().is_empty() {
                    return Some("the image path is empty".into());
                }
                if !(width.is_finite() && height.is_finite() && *width >= 0.0 && *height >= 0.0) {
                    return Some("image width and height must be 0 or more".into());
                }
            }
        }
        None
    }
}

/// One line of dialogue.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DialogueLine {
    /// Who speaks; empty = no name plate.
    pub speaker: String,
    pub text: String,
}

/// The dialogue box as it should be drawn this tick.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DialogueView {
    pub speaker: String,
    pub text: String,
    /// How many characters of `text` are revealed so far.
    pub shown: usize,
    /// More lines wait after this one.
    pub more: bool,
}

impl DialogueView {
    /// The revealed part of the text.
    pub fn visible(&self) -> &str {
        match self.text.char_indices().nth(self.shown) {
            Some((i, _)) => &self.text[..i],
            None => &self.text,
        }
    }

    pub fn complete(&self) -> bool {
        self.shown >= self.text.chars().count()
    }
}

/// Queued dialogue and the typing progress of the current line.
#[derive(Debug, Clone, Default)]
pub struct Dialogue {
    lines: VecDeque<DialogueLine>,
    /// Characters of the front line revealed (fractional while typing).
    progress: f32,
}

/// What happened to the dialogue in one tick.
#[derive(Debug, Clone, PartialEq)]
pub enum DialogueStep {
    Nothing,
    /// A new line came to the front.
    Line(DialogueLine),
    /// The last line was closed.
    Finished,
}

impl Dialogue {
    pub fn is_active(&self) -> bool {
        !self.lines.is_empty()
    }

    /// Queues a line. Returns it when it is shown at once (nothing else
    /// was waiting).
    pub fn push(&mut self, line: DialogueLine) -> Option<DialogueLine> {
        let first = self.lines.is_empty();
        if first {
            self.progress = 0.0;
        }
        self.lines.push_back(line);
        first.then(|| self.lines[0].clone())
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.progress = 0.0;
    }

    /// Advances typing by `dt` seconds at `chars_per_second` (0 or less =
    /// instant). `advance` (the interact action) first completes a line
    /// that is still typing, then moves to the next line or closes.
    pub fn tick(&mut self, dt: f32, chars_per_second: f32, advance: bool) -> DialogueStep {
        let Some(front) = self.lines.front() else {
            return DialogueStep::Nothing;
        };
        let total = front.text.chars().count() as f32;
        let complete = self.progress >= total;
        if advance {
            if !complete {
                self.progress = total;
                return DialogueStep::Nothing;
            }
            self.lines.pop_front();
            self.progress = 0.0;
            return match self.lines.front() {
                Some(next) => DialogueStep::Line(next.clone()),
                None => DialogueStep::Finished,
            };
        }
        self.progress = if chars_per_second > 0.0 {
            (self.progress + chars_per_second * dt).min(total)
        } else {
            total
        };
        DialogueStep::Nothing
    }

    /// The box to draw, if any.
    pub fn view(&self) -> Option<DialogueView> {
        let front = self.lines.front()?;
        Some(DialogueView {
            speaker: front.speaker.clone(),
            text: front.text.clone(),
            shown: self.progress.floor() as usize,
            more: self.lines.len() > 1,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_parse_in_three_forms() {
        assert_eq!(parse_color("#fff"), Some([255, 255, 255, 255]));
        assert_eq!(parse_color("ff8000"), Some([255, 128, 0, 255]));
        assert_eq!(parse_color("#ff800080"), Some([255, 128, 0, 128]));
        assert_eq!(parse_color("#ff80"), None);
        assert_eq!(parse_color("#gg0000"), None);
        assert_eq!(parse_color("#ééé"), None);
    }

    #[test]
    fn anchors_place_from_their_corner() {
        let canvas = (320.0, 240.0);
        assert_eq!(
            Anchor::TopLeft.place(canvas, (8.0, 8.0), (50.0, 10.0)),
            (8.0, 8.0)
        );
        assert_eq!(
            Anchor::BottomRight.place(canvas, (-8.0, -8.0), (50.0, 10.0)),
            (262.0, 222.0)
        );
        assert_eq!(
            Anchor::Center.place(canvas, (0.0, 0.0), (50.0, 10.0)),
            (135.0, 115.0)
        );
        for a in Anchor::ALL {
            assert_eq!(Anchor::parse(a.name()), Some(a));
        }
        assert_eq!(Anchor::parse("centre"), Some(Anchor::Center));
        assert_eq!(Anchor::parse("middle"), None);
    }

    #[test]
    fn elements_are_checked() {
        assert!(HudElement::text("hi").problem().is_none());
        assert!(HudElement::text("hi").sized(0.0, 0.0).problem().is_some());
        assert!(HudElement::text("hi").at(f32::NAN, 0.0).problem().is_some());
        assert!(HudElement::image(" ").problem().is_some());
        assert!(
            HudElement::image("assets/a.png")
                .sized(-1.0, 4.0)
                .problem()
                .is_some()
        );
    }

    #[test]
    fn dialogue_types_completes_advances_and_finishes() {
        let mut d = Dialogue::default();
        let line = |t: &str| DialogueLine {
            speaker: "Radio".into(),
            text: t.into(),
        };
        assert_eq!(d.push(line("Hello")).map(|l| l.text), Some("Hello".into()));
        assert_eq!(d.push(line("Bye")), None);
        // 10 characters per second, 0.25 s: 2 shown.
        assert_eq!(d.tick(0.25, 10.0, false), DialogueStep::Nothing);
        let v = d.view().unwrap();
        assert_eq!((v.visible(), v.more, v.complete()), ("He", true, false));
        // The first press completes the line, the second moves on.
        assert_eq!(d.tick(0.0, 10.0, true), DialogueStep::Nothing);
        assert!(d.view().unwrap().complete());
        assert_eq!(d.tick(0.0, 10.0, true), DialogueStep::Line(line("Bye")));
        assert_eq!(d.view().unwrap().visible(), "");
        // Instant speed shows the whole line on the next tick.
        d.tick(1.0 / 60.0, 0.0, false);
        assert_eq!(d.view().unwrap().visible(), "Bye");
        assert!(!d.view().unwrap().more);
        assert_eq!(d.tick(0.0, 0.0, true), DialogueStep::Finished);
        assert!(!d.is_active() && d.view().is_none());
    }

    #[test]
    fn visible_text_respects_multibyte_characters() {
        let v = DialogueView {
            speaker: String::new(),
            text: "héllo".into(),
            shown: 2,
            more: false,
        };
        assert_eq!(v.visible(), "hé");
    }
}
