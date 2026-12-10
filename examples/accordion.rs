//! `cargo run --example accordion`: the docs demos of Accordion (the web kit's
//! `src/docs/demos/glass-accordion-{basic,tiles}.tsx`) on the site's dark page.

use freya::prelude::*;
use liquid_glass::*;

const PAGE: (u8, u8, u8) = (11, 11, 13);
const TILE: (u8, u8, u8) = (23, 23, 26);
const GAP: f32 = 24.;
const WIDTH: f32 = 576.;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size((WIDTH * 2. + GAP * 3.) as f64, (544. + GAP * 2.) as f64)
                .with_title("Liquid Glass · Accordion")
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
        .horizontal()
        .spacing(GAP)
        .child(stage(544., 15, 13, pills()))
        .child(stage(480., 13, 11, tiles()))
}

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The Press demo's fine grid, centred: every cell draws its own top and left line, fainter towards the edge.
fn stage(height: f32, cols: usize, rows: usize, demo: impl IntoElement) -> Rect {
    let (w, h) = (cols as f32 * 40., rows as f32 * 40.);
    let cells = (0..cols * rows).map(|i| {
        let (col, row) = (i % cols, i / cols);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, cols, rows))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    rect()
        .width(Size::px(WIDTH))
        .height(Size::px(height))
        .corner_radius(16.)
        .background(TILE)
        .child(rect().position(Position::new_absolute().left((WIDTH - w) / 2.).top((height - h) / 2.)).width(Size::px(w)).height(Size::px(h)).children(cells.collect::<Vec<Element>>()))
        .child(rect().position(Position::new_absolute()).width(Size::px(WIDTH)).height(Size::px(height)).main_align(Alignment::Center).layer(8).child(demo))
}

/// glass-accordion-basic.tsx: press a pill and it grows into a card with its text while the others
/// make room. The arrows step from card to card; the cross, or Escape, hands the card back.
fn pills() -> GlassAccordion {
    GlassAccordion::new([
        ("Shahada", "The testimony that there is no god but Allah, and that Muhammad is His messenger."),
        ("Salah", "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba."),
        ("Zakat", "One fortieth of the savings held for a year, given to those in need."),
        ("Sawm", "The fast of Ramadan: no food or drink from dawn until sunset, for a month."),
        ("Hajj", "The pilgrimage to Mecca, once in a lifetime for those who are able to make it."),
    ])
    .width(WIDTH)
}

/// glass-accordion-tiles.tsx: press a question; its tile steps away from the block, its corners
/// round, and its height springs open a little past its size while the answer clears.
fn tiles() -> Rect {
    rect().width(Size::fill()).center().child(
        GlassAccordion::new([
            ("When does the fast begin and end?", "It begins at dawn, with the call to the fajr prayer, and ends at sunset, with the call to maghrib."),
            (
                "Who may leave the fast?",
                "The sick and the traveller may leave it and make up the days later. Those who cannot fast at all feed a person in need for each day.",
            ),
            ("What is zakat al-fitr?", "A small charity given for every member of the household before the Eid prayer, so that no one goes without on the day of Eid."),
            ("How is zakat worked out?", "One fortieth of the savings above the nisab that have been held for a lunar year."),
        ])
        .tiles()
        .open(0)
        .width(448.),
    )
}
