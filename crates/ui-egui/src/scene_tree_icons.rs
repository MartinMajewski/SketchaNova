use crate::theme::DARK as T;
use egui::emath::GuiRounding as _;

use egui::{Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use resvg::{tiny_skia, usvg};
use std::collections::BTreeMap;

/// The side of an icon in a panel, a menu and the view bar, in points (spec 017).
pub(super) const SIZE: f32 = 18.0;
pub(super) const RIBBON_SIZE: f32 = 24.0;
pub(super) const WORKSPACE_SIZE: f32 = 32.0;
/// The side of the hit area of an icon button.
pub(super) const TARGET: f32 = 28.0;
pub(super) const CARET_SIZE: f32 = 12.0;
/// The mark of the application (spec 018). The two files have their own colours.
pub(super) const MARK: &str = include_str!("../../../assets/brand/mark.svg");
pub(super) const MARK_SMALL: &str = include_str!("../../../assets/brand/mark-small.svg");
/// The tint that keeps the colours of an image.
pub(super) const NO_TINT: Color32 = Color32::WHITE;
const APP_ICON: &str = include_str!("../../../assets/brand/app-icon.svg");
const APP_ICON_PIXELS: u32 = 512;
const CACHE_ID: &str = "scene tree icons";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Group,
    Sketch,
    Geometry,
    Point,
    Line,
    Circle,
    Arc,
    Polygon,
    Profile,
    /// The controls of the Layers panel, the cards and the project tab bar (spec 013).
    Show,
    Hide,
    ValueLock,
    ValueOpen,
    Lock,
    Info,
    Unlock,
    Add,
    AddSketch,
    AddGroup,
    Delete,
    Rename,
    List,
    Close,
    Grip,
    /// The view bar, the menus and the search (spec 017).
    Remove,
    Fit,
    Grid,
    SnapGrid,
    SnapPoints,
    Caret,
    ScrollBack,
    ScrollForward,
    Current,
    Pin,
    Pinned,
    Search,
}

impl Role {
    pub(super) fn for_kind(kind: &str) -> Self {
        Self::geometry(kind).unwrap_or(Self::Geometry)
    }

    fn geometry(kind: &str) -> Option<Self> {
        Some(match kind {
            "Point" => Self::Point,
            "Line" => Self::Line,
            "Circle" => Self::Circle,
            "Arc" => Self::Arc,
            "Polygon" => Self::Polygon,
            "Profile" => Self::Profile,
            _ => return None,
        })
    }

    fn svg(self) -> &'static str {
        macro_rules! phosphor {
            ($name:literal) => {
                include_str!(concat!("../../../assets/icons/phosphor/", $name, ".svg"))
            };
        }
        match self {
            Self::Group => phosphor!("folder"),
            Self::Sketch => phosphor!("file"),
            Self::Geometry => phosphor!("shapes"),
            Self::Point => phosphor!("dot-outline"),
            Self::Line => phosphor!("line-segment"),
            Self::Circle => phosphor!("circle"),
            Self::Arc => include_str!("../../../assets/icons/scene-tree/arc.svg"),
            Self::Polygon => phosphor!("hexagon"),
            Self::Profile => include_str!("../../../assets/icons/commands/create-profile.svg"),
            Self::Show => phosphor!("eye"),
            Self::Hide => phosphor!("eye-slash"),
            Self::ValueLock => phosphor!("lock-key"),
            Self::ValueOpen => phosphor!("lock-key-open"),
            Self::Lock => phosphor!("lock"),
            Self::Info => phosphor!("info"),
            Self::Unlock => phosphor!("lock-open"),
            Self::Add => phosphor!("plus"),
            Self::AddSketch => phosphor!("file-plus"),
            Self::AddGroup => phosphor!("folder-plus"),
            Self::Delete => phosphor!("trash"),
            Self::Rename => phosphor!("pencil-simple"),
            Self::List => phosphor!("list"),
            Self::Close => phosphor!("x"),
            Self::Grip => phosphor!("dots-six-vertical"),
            Self::Remove => phosphor!("minus"),
            Self::Fit => phosphor!("frame-corners"),
            Self::Grid => phosphor!("grid-four"),
            Self::SnapGrid => include_str!("../../../assets/icons/commands/snap-grid.svg"),
            Self::SnapPoints => include_str!("../../../assets/icons/commands/snap-points.svg"),
            Self::Caret => phosphor!("caret-down"),
            Self::ScrollBack => phosphor!("caret-left"),
            Self::ScrollForward => phosphor!("caret-right"),
            Self::Current => phosphor!("check"),
            Self::Pin => phosphor!("push-pin"),
            Self::Pinned => phosphor!("push-pin-fill"),
            Self::Search => phosphor!("magnifying-glass"),
        }
    }

    pub(super) fn texture(self, ctx: &Context) -> Option<TextureHandle> {
        self.texture_at(ctx, SIZE)
    }

    pub(super) fn texture_at(self, ctx: &Context, size: f32) -> Option<TextureHandle> {
        texture(ctx, self.svg(), size).or_else(|| {
            if self == Self::Geometry {
                None
            } else {
                texture(ctx, Self::Geometry.svg(), size)
            }
        })
    }

    /// The icon of an element row. Construction geometry has gaps (spec 036, FR-001).
    pub(super) fn tree_texture(self, ctx: &Context, construction: bool) -> Option<TextureHandle> {
        let gaps = (construction && self.has_gaps()).then_some(self);
        cached(ctx, self.svg(), SIZE, gaps).or_else(|| self.texture(ctx))
    }

    fn has_gaps(self) -> bool {
        matches!(
            self,
            Self::Geometry
                | Self::Point
                | Self::Line
                | Self::Circle
                | Self::Arc
                | Self::Polygon
                | Self::Profile
        )
    }

    pub(super) fn atom(self, ui: &Ui, tint: Option<Color32>) -> egui::Atom<'static> {
        atom(ui, self.svg(), SIZE, tint)
    }
}

/// A frameless icon button. `name` is the accessible name. The caller adds the tooltip. A
/// disabled `ui` gives a disabled button.
pub(super) fn icon_button(ui: &mut Ui, role: Role, tint: Color32, name: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(TARGET, TARGET), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    crate::theme::decorate(ui, &response, false);
    if let Some(handle) = role.texture(ui.ctx()) {
        let tint = if response.hovered() { T.text } else { tint };
        paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(SIZE, SIZE)),
            &handle,
            tint,
        );
    }
    response
}

/// The icon `svg` as a part of a button. With no tint, it has the text colour of the button.
pub(super) fn atom(
    ui: &Ui,
    svg: &'static str,
    size: f32,
    tint: Option<Color32>,
) -> egui::Atom<'static> {
    let handle = texture(ui.ctx(), svg, size);
    let tint = tint.or(ui.visuals().override_text_color);
    egui::Atom::paint(vec2(size, size), move |ui, args| {
        if let Some(handle) = &handle {
            let tint = tint.unwrap_or(args.fallback_text_color);
            paint(ui.painter(), args.rect, handle, tint);
        }
    })
}

/// The small arrow of a button that opens a menu (spec 017, FR-015).
pub(super) fn caret(ui: &Ui) -> egui::Atom<'static> {
    atom(ui, Role::Caret.svg(), CARET_SIZE, Some(T.text_dim))
}

#[derive(Clone, Default)]
struct IconCache {
    /// The bits of the density of the textures.
    density: u32,
    /// The key is the SVG, its side in pixels and the gap state.
    handles: BTreeMap<(&'static str, u32, bool), Option<TextureHandle>>,
}

pub(super) fn rasterize(svg: &str, pixels: u32) -> Option<ColorImage> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(pixels, pixels)?;
    let scale = tiny_skia::Transform::from_scale(
        pixels as f32 / tree.size().width(),
        pixels as f32 / tree.size().height(),
    );
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    Some(ColorImage::from_rgba_premultiplied(
        [pixels as usize; 2],
        pixmap.data(),
    ))
}

/// Makes transparent gaps in the white mask of an element icon.
fn cut_gaps(image: &mut ColorImage, role: Role) {
    let side = image.size[0];
    for (i, pixel) in image.pixels.iter_mut().enumerate() {
        if in_gap(role, i % side, i / side, side) {
            // All four premultiplied channels become zero together.
            *pixel = Color32::TRANSPARENT;
        }
    }
}

/// True if the pixel (`column`, `row`) of an icon of `side` pixels is in a gap.
fn in_gap(role: Role, column: usize, row: usize, side: usize) -> bool {
    // The position of the pixel centre on the 256 grid of the SVG files.
    let unit = 256.0 / side as f32;
    let (x, y) = ((column as f32 + 0.5) * unit, (row as f32 + 0.5) * unit);
    // Degrees from the centre of the icon, anticlockwise from the right.
    let angle = (128.0 - y).atan2(x - 128.0).to_degrees();
    // True near each multiple of `period` degrees.
    let near = |period: f32, half: f32| {
        let t = angle.rem_euclid(period);
        t < half || t > period - half
    };
    match role {
        // Two cuts along the shaft. The end points stay.
        Role::Line => {
            let along = (x - y) / std::f32::consts::SQRT_2;
            (along.abs() - 30.0).abs() < 14.0
        }
        // One cut at the top and one at the bottom. The centre is empty in the SVG.
        Role::Point => {
            let width = (side / 18).max(1);
            if row < side / 2 {
                (side / 2..side / 2 + width).contains(&column)
            } else {
                (side / 2 - width..side / 2).contains(&column)
            }
        }
        Role::Circle => near(45.0, 8.0),
        // The gaps are at the middle of the edges. The corners stay.
        Role::Polygon => near(60.0, 9.0),
        // The distance keeps the inner loop complete.
        Role::Profile => near(90.0, 9.0) && (x - 116.0).hypot(y - 144.0) > 44.0,
        // The sweep starts at -45 degrees and has five dashes and four gaps.
        Role::Arc => {
            let t = (angle + 45.0).rem_euclid(360.0);
            t < 270.0 && t % 57.6 > 39.6
        }
        // The middle of each edge of the triangle, the circle and the rectangle.
        Role::Geometry => [
            (44.0, 130.0),
            (84.0, 130.0),
            (64.0, 184.0),
            (156.0, 32.0),
            (156.0, 120.0),
            (112.0, 76.0),
            (200.0, 76.0),
            (176.0, 152.0),
            (176.0, 200.0),
            (136.0, 176.0),
            (216.0, 176.0),
        ]
        .iter()
        .any(|&(gx, gy)| (x - gx).hypot(y - gy) < 12.0),
        _ => false,
    }
}

/// The image of the application icon for the window and the Dock. `None` if it cannot be made.
pub fn app_icon() -> Option<egui::IconData> {
    let svg = if cfg!(target_os = "macos") {
        // The macOS Dock icons use approximately 80 % of the area (spec 018, R6).
        let drawing = &APP_ICON[APP_ICON.find("<svg")?..];
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-12 -12 120 120">{drawing}</svg>"#
        )
    } else {
        APP_ICON.to_owned()
    };
    let image = rasterize(&svg, APP_ICON_PIXELS)?;
    Some(egui::IconData {
        // The window system needs straight colours, not premultiplied colours.
        rgba: image
            .pixels
            .iter()
            .flat_map(|p| p.to_srgba_unmultiplied())
            .collect(),
        width: APP_ICON_PIXELS,
        height: APP_ICON_PIXELS,
    })
}

/// The image of `svg`. A white icon gets its colour from the paint operation.
pub(super) fn texture(ctx: &Context, svg: &'static str, size: f32) -> Option<TextureHandle> {
    cached(ctx, svg, size, None)
}

/// As [`texture`]. With `gaps`, the image has the gaps of that role.
fn cached(
    ctx: &Context,
    svg: &'static str,
    size: f32,
    gaps: Option<Role>,
) -> Option<TextureHandle> {
    let density = ctx.pixels_per_point().to_bits();
    let pixels = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = egui::Id::unique(CACHE_ID);
    let entry = ctx.data_mut(|data| {
        let cache = data.get_temp_mut_or_default::<IconCache>(id);
        if cache.density != density {
            cache.density = density;
            cache.handles.clear();
        }
        cache.handles.get(&(svg, pixels, gaps.is_some())).cloned()
    });
    if let Some(handle) = entry {
        return handle;
    }

    let handle = rasterize(svg, pixels).map(|mut image| {
        if let Some(role) = gaps {
            cut_gaps(&mut image, role);
        }
        ctx.load_texture(CACHE_ID, image, TextureOptions::LINEAR)
    });
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<IconCache>(id)
            .handles
            .insert((svg, pixels, gaps.is_some()), handle.clone());
    });
    handle
}

pub(super) fn paint(painter: &egui::Painter, rect: Rect, handle: &TextureHandle, tint: Color32) {
    let rect = Rect::from_min_size(
        rect.min.round_to_pixels(painter.ctx().pixels_per_point()),
        rect.size(),
    );
    painter.image(
        handle.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        tint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::DARK as T;

    const SAMPLE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><path fill="white" d="M3 3H13V13H3Z"/></svg>"#;

    #[test]
    fn geometry_kinds_use_their_images_or_the_generic_image() {
        use sketchanova_sketch::{Id, Shape};

        let p = Id(1);
        let cases = [
            (Shape::Point { p }, Role::Point),
            (Shape::Line { a: p, b: p }, Role::Line),
            (
                Shape::Circle {
                    center: p,
                    radius: 1.0,
                },
                Role::Circle,
            ),
            (
                Shape::Arc {
                    center: p,
                    start: p,
                    end: p,
                },
                Role::Arc,
            ),
            (
                Shape::Polygon {
                    center: p,
                    radius: 1.0,
                    sides: 5,
                    rotation_deg: 0.0,
                },
                Role::Polygon,
            ),
        ];
        for (shape, role) in cases {
            assert_eq!(Role::for_kind(shape.kind()), role);
        }
        assert_eq!(Role::for_kind("Unknown"), Role::Geometry);
    }

    #[test]
    fn original_masks_have_ink_margins_and_distinct_shapes() {
        use std::collections::BTreeSet;

        let roles = [
            Role::Group,
            Role::Sketch,
            Role::Geometry,
            Role::Point,
            Role::Line,
            Role::Circle,
            Role::Arc,
            Role::Polygon,
        ];
        for pixels in [16, 32] {
            let mut masks = BTreeSet::new();
            for role in roles {
                let image = rasterize(role.svg(), pixels).unwrap();
                let side = pixels as usize;
                assert_eq!(image.size, [side; 2]);
                let alpha: Vec<_> = image
                    .pixels
                    .iter()
                    .map(|pixel| {
                        let [r, g, b, a] = pixel.to_array();
                        assert_eq!([r, g, b], [a; 3]);
                        a
                    })
                    .collect();
                assert!(alpha.iter().any(|a| *a > 128), "{role:?} has no ink");
                // The Phosphor files use the full 256 grid. Only the own artwork keeps a margin.
                for i in 0..side {
                    for edge in [i, side * (side - 1) + i, i * side, i * side + side - 1] {
                        if role == Role::Arc {
                            assert_eq!(alpha[edge], 0, "{role:?} has ink on an edge");
                        }
                    }
                }
                assert!(masks.insert(alpha), "{role:?} repeats a mask");
            }
        }
    }

    #[test]
    fn icon_files_rasterize_white() {
        let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons");
        let mut svgs = vec![("arc.svg".to_owned(), Role::Arc.svg().to_owned())];
        let files = ["phosphor", "commands"].map(|dir| std::fs::read_dir(icons.join(dir)).unwrap());
        for entry in files.into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "svg") {
                svgs.push((
                    path.display().to_string(),
                    std::fs::read_to_string(&path).unwrap(),
                ));
            }
        }
        assert_eq!(svgs.len(), 1 + 76 + 51);
        for (name, svg) in svgs {
            let image = rasterize(&svg, 32).unwrap();
            let ink: Vec<_> = image.pixels.iter().filter(|p| p.a() > 0).collect();
            assert!(!ink.is_empty(), "{name} has no ink");
            for p in ink {
                let [r, g, b, a] = p.to_array();
                assert_eq!([r, g, b], [a; 3], "{name} is not white");
            }
        }
    }

    #[test]
    fn app_icon_is_square_with_a_red_centre_and_straight_colours() {
        let icon = app_icon().unwrap();
        assert_eq!((icon.width, icon.height), (512, 512));
        assert_eq!(icon.rgba.len(), 512 * 512 * 4);
        let at = |x: usize, y: usize| &icon.rgba[(y * 512 + x) * 4..][..4];
        assert_eq!(at(256, 256), [255, 42, 42, 255]);
        assert_eq!(at(0, 0)[3], 0);
        // The tile starts at 1.5 units; the macOS margin moves it from pixel 8 to pixel 58.
        assert_eq!(at(30, 256)[3] == 0, cfg!(target_os = "macos"));
        // The tile edge is `#c7eeff66`: premultiplied colours would be much darker.
        let (pixels, _) = icon.rgba.as_chunks::<4>();
        assert!(
            pixels
                .iter()
                .any(|p| p[3] < 128 && p[3] > 64 && p[2] > p[3])
        );
    }

    #[test]
    fn mark_has_the_corporate_colours() {
        let c = T.geometry_icon;
        let line = format!("fill=\"#{:02x}{:02x}{:02x}\"", c.r(), c.g(), c.b());
        for svg in [MARK, MARK_SMALL] {
            assert_eq!(svg.matches("fill=").count(), 2);
            assert!(svg.contains(&line));
            assert!(svg.contains("fill=\"#e50000\""));
        }
    }

    #[test]
    fn rasterization_checks_input_and_size() {
        assert!(rasterize("malformed", 16).is_none());
        assert!(rasterize(SAMPLE, 0).is_none());
        for pixels in [16, 32] {
            let image = rasterize(SAMPLE, pixels).unwrap();
            assert_eq!(image.size, [pixels as usize; 2]);
            assert_eq!(image.pixels[0].a(), 0);
            assert_eq!(
                image.pixels.iter().filter(|pixel| pixel.a() == 255).count(),
                (pixels as usize * 10 / 16).pow(2)
            );
        }
    }

    #[test]
    fn textures_survive_tint_changes_and_follow_density() {
        let ctx = Context::default();
        let mut ids = Vec::new();
        for (density, tint) in [(1.0, T.text), (1.0, T.text_dim), (2.0, T.text)] {
            let mut input = egui::RawInput::default();
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(density);
            let mut output = ctx.run_ui(input, |ui| {
                let command = crate::catalogue::CATALOGUE[0].find("Line").unwrap();
                let handle = texture(&ctx, command.icon, SIZE).unwrap();
                assert_eq!(handle.id(), Role::Line.texture(&ctx).unwrap().id());
                assert_eq!(handle.size(), [(SIZE * density) as usize; 2]);
                ids.push(handle.id());
                paint(
                    ui.painter(),
                    Rect::from_min_size(pos2(0.0, 0.0), vec2(SIZE, SIZE)),
                    &handle,
                    tint,
                );
            });
            let mesh = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id == *ids.last().unwrap() => {
                        Some(mesh)
                    }
                    _ => None,
                })
                .unwrap();
            assert!(mesh.vertices.iter().all(|vertex| vertex.color == tint));
            output.textures_delta.clear();
        }
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        ctx.data(|data| {
            let cache = data
                .get_temp::<IconCache>(egui::Id::unique(CACHE_ID))
                .unwrap();
            assert_eq!(cache.handles.len(), 1);
        });
        // Two sizes in one frame stay in the cache together (spec 017, R3).
        let ribbon = Role::Line.texture_at(&ctx, RIBBON_SIZE).unwrap();
        assert_ne!(ribbon.id(), Role::Line.texture(&ctx).unwrap().id());
        assert_eq!(
            Role::Line.texture_at(&ctx, RIBBON_SIZE).unwrap().id(),
            ribbon.id()
        );
    }
    const ELEMENT_ROLES: [Role; 7] = [
        Role::Geometry,
        Role::Point,
        Role::Line,
        Role::Circle,
        Role::Arc,
        Role::Polygon,
        Role::Profile,
    ];

    #[test]
    fn construction_gaps_are_premultiplied_and_keep_most_ink() {
        // 18 points at the densities 1, 1.5 and 2.
        for side in [18, 27, 36] {
            for role in ELEMENT_ROLES {
                let solid = rasterize(role.svg(), side).unwrap();
                let mut dashed = solid.clone();
                cut_gaps(&mut dashed, role);
                let (mut ink, mut cut) = (0_u32, 0_u32);
                for (a, b) in solid.pixels.iter().zip(&dashed.pixels) {
                    // No pixel keeps colour without alpha.
                    assert!(a == b || *b == Color32::TRANSPARENT);
                    ink += u32::from(a.a());
                    cut += u32::from(a.a() - b.a());
                }
                assert!(cut > 0, "{role:?} {side}: no gap");
                assert!(cut * 2 < ink, "{role:?} {side}: {cut} of {ink} is cut");
            }
        }
    }

    #[test]
    fn construction_gaps_keep_ends_and_the_inner_loop() {
        for side in [18_usize, 27, 36] {
            for row in 0..side {
                for column in 0..side {
                    let unit = 256.0 / side as f32;
                    let (x, y) = ((column as f32 + 0.5) * unit, (row as f32 + 0.5) * unit);
                    let at = |role| in_gap(role, column, row, side);
                    // The two end points of the Line and the inner loop of the Profile.
                    if (x - 54.6).hypot(y - 201.4) < 32.0 || (x - 201.4).hypot(y - 54.6) < 32.0 {
                        assert!(!at(Role::Line));
                    }
                    if (x - 116.0).hypot(y - 144.0) <= 36.0 {
                        assert!(!at(Role::Profile));
                    }
                }
            }
        }
        // The smallest Point has two cuts of one pixel.
        for row in 0..18 {
            assert_eq!(
                (0..18).filter(|&c| in_gap(Role::Point, c, row, 18)).count(),
                1
            );
        }
    }

    #[test]
    fn tree_textures_keep_the_solid_ids() {
        let ctx = Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {
            for role in ELEMENT_ROLES {
                let solid = role.texture(&ctx).unwrap().id();
                assert_eq!(role.tree_texture(&ctx, false).unwrap().id(), solid);
                let dashed = role.tree_texture(&ctx, true).unwrap().id();
                assert_ne!(dashed, solid);
                assert_eq!(role.tree_texture(&ctx, true).unwrap().id(), dashed);
                assert_eq!(role.texture(&ctx).unwrap().id(), solid);
            }
            let group = Role::Group.texture(&ctx).unwrap().id();
            assert_eq!(Role::Group.tree_texture(&ctx, true).unwrap().id(), group);
        });
        output.textures_delta.clear();
    }
}
