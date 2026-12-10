//! `cargo run --example tabs`: the docs demos of Tabs (the web kit's `src/docs/demos/glass-tabs-*.tsx`)
//! on the site's dark page: basic, icons, and a custom segmented control on the same lens.

use freya::prelude::*;
use liquid_glass::*;

const PAGE: (u8, u8, u8) = (11, 11, 13);
const TILE: (u8, u8, u8) = (23, 23, 26);
const GAP: f32 = 24.;
const WIDTH: f32 = 576.;
const HEIGHT: f32 = 300.;
const MUTED: (u8, u8, u8) = (163, 163, 163);

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size((WIDTH * 2. + GAP * 3.) as f64, (HEIGHT * 2. + GAP * 3.) as f64)
                .with_title("Liquid Glass · Tabs")
                .with_background(PAGE),
        ),
    )
}

fn app() -> impl IntoElement {
    rect()
        .expanded()
        .background(PAGE)
        .color(Color::WHITE)
        .padding(GAP)
        .spacing(GAP)
        .child(rect().horizontal().spacing(GAP).child(stage(BasicDemo)).child(stage(IconsDemo)))
        .child(rect().horizontal().spacing(GAP).child(stage(CustomDemo)))
}

fn stage(demo: impl IntoElement) -> Rect {
    rect().width(Size::px(WIDTH)).height(Size::px(HEIGHT)).corner_radius(16.).background(TILE).center().child(demo)
}

/// A figure over its caption: `text-6xl font-semibold tracking-tight`, then `mt-2 text-sm`.
fn figure(big: String, unit: &'static str, caption: String) -> Rect {
    rect()
        .center()
        .child(
            rect()
                .horizontal()
                .cross_align(Alignment::End)
                .child(rect().font_size(60.).font_weight(FontWeight::SEMI_BOLD).child(big))
                .child(rect().font_size(24.).font_weight(FontWeight::MEDIUM).color((115, 115, 115)).margin((0., 0., 8., 6.)).child(unit)),
        )
        .child(rect().margin((8., 0., 0., 0.)).font_size(14.).color(MUTED).child(caption))
}

/// glass-tabs-basic.tsx: click or drag; the selection slides as a lens that bends the labels it
/// passes. (The web rolls the figure with NumberFlow; here it changes at once.)
#[derive(PartialEq)]
struct BasicDemo;

impl Component for BasicDemo {
    fn render(&self) -> impl IntoElement {
        const RANGES: [(&str, &str, &str); 4] = [("Day", "day", "8.4"), ("Week", "week", "52.1"), ("Month", "month", "214"), ("Year", "year", "2,480")];
        let mut range = use_state(|| 1usize);
        let (_, name, value) = RANGES[range()];
        rect()
            .center()
            .spacing(32.)
            .child(figure(value.into(), "km", format!("Distance this {name}")))
            .child(
                GlassTabs::new(RANGES.map(|r| r.0), move |i| range.set(i))
                    .selected(range())
                    .size(GlassTabsSize::Lg)
                    .dark()
                    .a11y_name("Range"),
            )
    }
}

const LIST: &[&str] = &["M8 6h13", "M8 12h13", "M8 18h13", "M3 6h.01", "M3 12h.01", "M3 18h.01"];
const GRID: &[&str] = &[
    "M5 3h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z",
    "M15 3h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z",
    "M5 13h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2Z",
    "M15 13h4a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2Z",
];
const ROWS: &[&str] = &["M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2Z", "M3 9h18", "M3 15h18"];

/// glass-tabs-icons.tsx: icons next to the labels, at a larger size, over a preview of the layout.
#[derive(PartialEq)]
struct IconsDemo;

impl Component for IconsDemo {
    fn render(&self) -> impl IntoElement {
        // How many blocks, in how many columns, how tall.
        const LAYOUTS: [(usize, usize, f32); 3] = [(4, 1, 24.), (6, 3, 56.), (2, 1, 56.)];
        let mut layout = use_state(|| 1usize);
        let (blocks, columns, block) = LAYOUTS[layout()];
        let w = (288. - 8. * (columns as f32 - 1.)) / columns as f32;
        let preview = rect().width(Size::px(288.)).height(Size::px(120.)).spacing(8.).children(
            (0..blocks.div_ceil(columns))
                .map(|row| {
                    rect()
                        .horizontal()
                        .spacing(8.)
                        .children(
                            (0..columns.min(blocks - row * columns))
                                .map(|_| rect().width(Size::px(w)).height(Size::px(block)).corner_radius(8.).background((255, 255, 255, 26)).into())
                                .collect::<Vec<Element>>(),
                        )
                        .into()
                })
                .collect::<Vec<Element>>(),
        );
        let icon = |paths: &'static [&'static str]| StrokeIcon::new(paths, 16., 1.5).color(Color::WHITE);
        rect().center().spacing(32.).child(preview).child(
            GlassTabs::new(
                [GlassTab::new("List").icon(icon(LIST)), GlassTab::new("Grid").icon(icon(GRID)), GlassTab::new("Rows").icon(icon(ROWS))],
                move |i| layout.set(i),
            )
            .selected(layout())
            .size(GlassTabsSize::Lg)
            .dark()
            .a11y_name("Layout"),
        )
    }
}

/// glass-tabs-custom.tsx: your own segmented control on the same lens: `rounded-2xl bg-neutral-900
/// p-1.5 gap-1`, options `h-11 rounded-xl px-7 text-[15px] font-semibold`, a white highlight,
/// labels `text-neutral-900` selected and `text-white/60` otherwise.
#[derive(PartialEq)]
struct CustomDemo;

impl Component for CustomDemo {
    fn render(&self) -> impl IntoElement {
        const PLANS: [(&str, &str, &str); 2] = [("Monthly", "$12", "per month, cancel any time"), ("Yearly", "$96", "per year, four months free")];
        let mut plan = use_state(|| 1usize);
        let (_, price, note) = PLANS[plan()];
        let look = GlassTabsLook {
            height: 44.,
            padding: 28.,
            font_size: 15.,
            gap: 8.,
            icon: 16.,
            track: Color::from_rgb(23, 23, 23),
            track_radius: 16.,
            track_padding: 6.,
            spacing: 4.,
            highlight: Color::WHITE,
            radius: Some(12.),
            selected: Color::from_rgb(23, 23, 23),
            unselected: Color::from_argb(153, 255, 255, 255),
            hovered: Color::from_argb(153, 255, 255, 255),
            surface: Color::from_rgb(TILE.0, TILE.1, TILE.2),
        };
        rect()
            .center()
            .spacing(32.)
            .child(figure(price.into(), "", note.into()))
            .child(GlassTabs::new(PLANS.map(|p| p.0), move |i| plan.set(i)).selected(plan()).look(look).a11y_name("Billing"))
    }
}
