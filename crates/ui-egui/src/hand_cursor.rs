//! The painted hand cursors and the pointer colours (spec 013, FR-029 to FR-032).
//! A hand has two layers: the `fill` weight in the pointer fill colour and the `regular`
//! weight in the pointer outline colour.

use egui::{Color32, Context, CursorIcon, Painter, Pos2, Rect, TextureHandle, TextureOptions};

/// The size of a hand in points.
const HAND_SIZE: f32 = 20.0;
/// The size of the icon grid.
const GRID: f32 = 256.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PointerColours {
    pub fill: Color32,
    pub outline: Color32,
}

impl Default for PointerColours {
    fn default() -> Self {
        Self {
            fill: Color32::BLACK,
            outline: Color32::WHITE,
        }
    }
}

impl PointerColours {
    /// Reads the pointer colours of the system one time. Only macOS has them.
    pub(super) fn read() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self::read_with("/usr/bin/defaults")
        }
        #[cfg(not(target_os = "macos"))]
        {
            Self::default()
        }
    }

    /// Each colour that cannot be read keeps its default (FR-030).
    #[cfg(any(target_os = "macos", test))]
    fn read_with(program: &str) -> Self {
        use std::process::Command;
        // A fixed argument list and no shell.
        let read = |key: &str| {
            let output = Command::new(program)
                .args(["read", "com.apple.universalaccess", key])
                .output()
                .ok()
                .filter(|output| output.status.success())?;
            parse_defaults_colour(&String::from_utf8(output.stdout).ok()?)
        };
        let default = Self::default();
        Self {
            fill: read("cursorFill").unwrap_or(default.fill),
            outline: read("cursorOutline").unwrap_or(default.outline),
        }
    }
}

/// Parses the output of `defaults read` for a colour: the lines `key = value;` for `red`,
/// `green`, `blue` and `alpha`. A value can have quotes and is a number from 0 to 1.
#[cfg(any(target_os = "macos", test))]
fn parse_defaults_colour(text: &str) -> Option<Color32> {
    let mut found = [None; 4];
    for line in text.lines() {
        let Some((key, value)) = line.trim().trim_end_matches(';').split_once('=') else {
            continue;
        };
        let Some(slot) = ["red", "green", "blue", "alpha"]
            .iter()
            .position(|name| *name == key.trim())
        else {
            continue;
        };
        let value: f32 = value.trim().trim_matches('"').parse().ok()?;
        if !(0.0..=1.0).contains(&value) {
            return None;
        }
        found[slot] = Some((value * 255.0).round() as u8);
    }
    let [Some(r), Some(g), Some(b), Some(a)] = found else {
        return None;
    };
    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hand {
    Point,
    Open,
    Closed,
}

impl Hand {
    /// The hand for a cursor that the app paints itself (FR-032).
    pub(super) fn from_cursor(cursor: CursorIcon) -> Option<Self> {
        match cursor {
            CursorIcon::PointingHand => Some(Self::Point),
            CursorIcon::Grab => Some(Self::Open),
            CursorIcon::Grabbing => Some(Self::Closed),
            _ => None,
        }
    }

    /// The hot spot on the 256 grid.
    fn hot_spot(self) -> egui::Vec2 {
        match self {
            Self::Point => egui::vec2(116.0, 16.0),
            Self::Open | Self::Closed => egui::vec2(128.0, 128.0),
        }
    }

    /// The `fill` weight and the `regular` weight.
    fn svgs(self) -> [&'static str; 2] {
        macro_rules! phosphor {
            ($name:literal) => {
                include_str!(concat!("../../../assets/icons/phosphor/", $name, ".svg"))
            };
        }
        match self {
            Self::Point => [phosphor!("hand-pointing-fill"), phosphor!("hand-pointing")],
            Self::Open => [phosphor!("hand-fill"), phosphor!("hand")],
            Self::Closed => [phosphor!("hand-grabbing-fill"), phosphor!("hand-grabbing")],
        }
    }
}

/// The rectangle of a hand with its hot spot on `pointer`.
fn hand_rect(pointer: Pos2, hand: Hand) -> Rect {
    let scale = HAND_SIZE / GRID;
    Rect::from_min_size(
        pointer - hand.hot_spot() * scale,
        egui::Vec2::splat(HAND_SIZE),
    )
}

/// The two textures of a hand at the density of `ctx`. The `ctx` keeps them.
fn textures(ctx: &Context, hand: Hand) -> Option<[TextureHandle; 2]> {
    let pixels = (HAND_SIZE * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = egui::Id::unique(("hand cursor textures", hand as u8, pixels));
    if let Some(found) = ctx.data(|data| data.get_temp::<[TextureHandle; 2]>(id)) {
        return Some(found);
    }
    let [fill, regular] = hand.svgs();
    let load = |svg| {
        let image = crate::scene_tree_icons::rasterize(svg, pixels)?;
        Some(ctx.load_texture("hand cursor", image, TextureOptions::LINEAR))
    };
    let both = [load(fill)?, load(regular)?];
    ctx.data_mut(|data| data.insert_temp(id, both.clone()));
    Some(both)
}

/// Paints a hand with its hot spot on `pointer`.
// shortcut: the size of the Accessibility pointer setting is not used, add it when users ask.
// shortcut: the pointer position is from the frame start, so the hand can lag one frame.
/// Gives `false` and paints nothing if a texture is not available.
pub(super) fn paint_hand(
    painter: &Painter,
    pointer: Pos2,
    hand: Hand,
    colours: PointerColours,
) -> bool {
    let Some(layers) = textures(painter.ctx(), hand) else {
        return false;
    };
    let rect = hand_rect(pointer, hand);
    let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    for (texture, tint) in layers.iter().zip([colours.fill, colours.outline]) {
        painter.image(texture.id(), rect, uv, tint);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_defaults_colour_cases() {
        let green =
            "{\n    alpha = 1;\n    blue = 0;\n    green = \"0.9768045545\";\n    red = 0;\n}";
        assert_eq!(
            parse_defaults_colour(green),
            Some(Color32::from_rgba_unmultiplied(0, 249, 0, 255))
        );
        assert_eq!(
            parse_defaults_colour("alpha = 1;\nblue = 1;\ngreen = 0.5;\nred = 0;"),
            Some(Color32::from_rgba_unmultiplied(0, 128, 255, 255))
        );
        assert_eq!(
            parse_defaults_colour("blue = 0;\ngreen = 0;\nred = 0;"),
            None
        );
        assert_eq!(
            parse_defaults_colour("alpha = 1;\nblue = 0;\ngreen = 1.5;\nred = 0;"),
            None
        );
        assert_eq!(parse_defaults_colour(""), None);
    }

    #[test]
    fn pointer_colours_fall_back() {
        assert_eq!(
            PointerColours::read_with("sketchcraft-program-that-does-not-exist"),
            PointerColours {
                fill: Color32::BLACK,
                outline: Color32::WHITE,
            }
        );
    }

    #[test]
    fn only_hand_cursors_are_painted() {
        assert_eq!(Hand::from_cursor(CursorIcon::Grab), Some(Hand::Open));
        assert_eq!(Hand::from_cursor(CursorIcon::Grabbing), Some(Hand::Closed));
        assert_eq!(
            Hand::from_cursor(CursorIcon::PointingHand),
            Some(Hand::Point)
        );
        for cursor in [
            CursorIcon::Default,
            CursorIcon::Text,
            CursorIcon::None,
            CursorIcon::ResizeHorizontal,
            CursorIcon::ResizeNwSe,
        ] {
            assert_eq!(Hand::from_cursor(cursor), None);
        }
    }

    #[test]
    fn hand_hot_spots_put_the_tip_on_the_pointer() {
        let pointer = egui::pos2(100.0, 50.0);
        for (hand, spot) in [
            (Hand::Point, egui::vec2(116.0, 16.0)),
            (Hand::Open, egui::vec2(128.0, 128.0)),
            (Hand::Closed, egui::vec2(128.0, 128.0)),
        ] {
            let rect = hand_rect(pointer, hand);
            let offset = pointer - rect.min;
            assert!((offset - spot * (20.0 / 256.0)).length() < 1e-4);
            assert_eq!(rect.size(), egui::Vec2::splat(HAND_SIZE));
        }
    }
}
