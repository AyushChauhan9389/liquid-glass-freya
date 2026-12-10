//! `cargo run --example popup`: the docs demos of Select, Dropdown Menu, Popover and Menu (the
//! web kit's `src/docs/demos/glass-*-basic.tsx`), on the site's dark page.
//!
//! `POPUP_AUTO=1.5,8` opens every popup 1.5 s after start and shuts it at 8 s, without a pointer;
//! `LIQUID_GLASS_SLOWMO=4` plays the motion four times slower.

use std::time::Duration;

use freya::prelude::*;
use liquid_glass::*;

const PAGE: (u8, u8, u8) = (11, 11, 13);
const TILE: (u8, u8, u8) = (23, 23, 26);
const GAP: f32 = 24.;
/// `max-w-xl`.
const WIDTH: f32 = 576.;

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size((WIDTH * 2. + GAP * 3.) as f64, (384. + 480. + GAP * 3.) as f64)
                .with_title("Liquid Glass · Popups")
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
        .child(rect().horizontal().spacing(GAP).child(SelectDemo).child(DropdownDemo))
        .child(rect().horizontal().spacing(GAP).child(PopoverDemo).child(MenuDemo))
}

// ---------------------------------------------------------------- the docs' stage

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The fine grid behind the glass: 13 columns of 40 px cells, each drawing its own top and left
/// line (`bg-white/10`), fainter towards the edge; centred, `dy` px below the middle.
fn grid(height: f32, rows: usize, dy: f32) -> Rect {
    const COLS: usize = 13;
    let (w, h) = (COLS as f32 * 40., rows as f32 * 40.);
    let cells = (0..COLS * rows).map(|i| {
        let (col, row) = (i % COLS, i / COLS);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, COLS, rows))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    rect()
        .position(Position::new_absolute().left((WIDTH - w) / 2.).top((height - h) / 2. + dy))
        .width(Size::px(w))
        .height(Size::px(h))
        .children(cells.collect::<Vec<Element>>())
}

/// A demo's stage: `relative isolate flex h-… w-full max-w-xl items-center justify-center`.
fn stage(height: f32, rows: usize, dy: f32, demo: impl IntoElement) -> Rect {
    rect()
        .width(Size::px(WIDTH))
        .height(Size::px(height))
        .corner_radius(16.)
        .background(TILE)
        .child(grid(height, rows, dy))
        .child(rect().position(Position::new_absolute()).width(Size::px(WIDTH)).height(Size::px(height)).center().layer(8).child(demo))
}

/// Opens and shuts `open` on the `POPUP_AUTO=<open s>,<shut s>` timer, if there is one.
fn use_auto(open: State<bool>) {
    use_hook(|| {
        let Some((at, until)) = std::env::var("POPUP_AUTO").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))
        }) else {
            return;
        };
        let mut open = open;
        spawn(async move {
            timer(Duration::from_secs_f32(at)).await;
            open.set(true);
            timer(Duration::from_secs_f32((until - at).max(0.))).await;
            open.set(false);
        });
    })
}

// ---------------------------------------------------------------- icons
// shortcut: hugeicons' own paths are not in this repo; these are drawn to the same 24 px grid and
// 1.5 px stroke. Swap in the real ones if the icon set is vendored.

fn icon(paths: &'static [&'static str]) -> Element {
    StrokeIcon::new(paths, 16., 1.5).into()
}

const RED: (u8, u8, u8) = (255, 100, 103);
const CHEVRON_DOWN: &[&str] = &["m6 9 6 6 6-6"];
const PENCIL: &[&str] = &["M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z", "m15 5 3 3"];
const COPY: &[&str] = &["M11.5 9h7a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 9 18.5v-7A2.5 2.5 0 0 1 11.5 9Z", "M15 9V5.5A2.5 2.5 0 0 0 12.5 3h-7A2.5 2.5 0 0 0 3 5.5v7A2.5 2.5 0 0 0 5.5 15H9"];
const SHARE: &[&str] = &["M12 3v12", "m7.5 7.5 4.5-4.5 4.5 4.5", "M5 13v5a3 3 0 0 0 3 3h8a3 3 0 0 0 3-3v-5"];
const DELETE: &[&str] = &["M3 6h18", "M8.5 6V4.5A1.5 1.5 0 0 1 10 3h4a1.5 1.5 0 0 1 1.5 1.5V6", "m5.5 6 1 13.5A1.5 1.5 0 0 0 8 21h8a1.5 1.5 0 0 0 1.5-1.5l1-13.5", "M10 11v5M14 11v5"];
const ALARM: &[&str] = &["M20 13a8 8 0 1 1-16 0a8 8 0 1 1 16 0Z", "M12 9v4l2 2", "M5 3 2 6", "m22 6-3-3"];
const MOON: &[&str] = &["M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"];
const SUNRISE: &[&str] = &["M17 18a5 5 0 0 0-10 0", "M12 2v7", "m4.2 10.2 1.4 1.4M2 18h2M20 18h2M18.4 11.6l1.4-1.4M22 22H2", "m8 6 4-4 4 4"];
const ELLIPSIS: &[&str] = &["M5 12h.01M12 12h.01M19 12h.01"];
const HEART: &[&str] = &["M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7Z"];
const DOWNLOAD: &[&str] = &["M12 3v12", "m7 10 5 5 5-5", "M5 21h14"];
const FOLDER_INPUT: &[&str] = &["M2 9V5a2 2 0 0 1 2-2h4l2 3h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1", "M2 13h10", "m9 10 3 3-3 3"];

// ---------------------------------------------------------------- the demos

/// glass-select-basic.tsx: the list swells out of the whole button, a neck stretches between them
/// and snaps, and the options arrive one by one. The button sits 14 px below the middle.
#[derive(PartialEq)]
struct SelectDemo;

impl Component for SelectDemo {
    fn render(&self) -> impl IntoElement {
        const OPTIONS: [&str; 4] = ["Standard", "Express", "Same day", "Pickup (closed today)"];
        let mut value = use_state(|| None::<usize>);
        let open = use_state(|| false);
        use_auto(open);
        stage(
            384.,
            7,
            14.,
            GlassSelect::new("Choose a speed", OPTIONS, move |i| value.set(Some(i)))
                .label("Delivery")
                .disabled(3)
                .selected(value())
                .open(open),
        )
    }
}

/// glass-dropdown-menu-basic.tsx: the button itself unfolds into the menu, which settles around it.
#[derive(PartialEq)]
struct DropdownDemo;

impl Component for DropdownDemo {
    fn render(&self) -> impl IntoElement {
        let open = use_state(|| false);
        use_auto(open);
        stage(
            384.,
            7,
            0.,
            GlassDropdownMenu::new("Options")
                .over(GlassDropdownOver::Center)
                .trailing(rect().opacity(0.6).child(icon(CHEVRON_DOWN)))
                .item(GlassMenuItem::new("Rename").icon(icon(PENCIL)))
                .item(GlassMenuItem::new("Duplicate").icon(icon(COPY)))
                .item(GlassMenuItem::new("Share").icon(icon(SHARE)))
                .separator()
                .item(GlassMenuItem::new("Delete").icon(StrokeIcon::new(DELETE, 16., 1.5).color(RED)).destructive())
                .open(open),
        )
    }
}

/// glass-popover-basic.tsx: the button lets go of its label and unfolds, right where it is, into
/// the popover. Pick a time and it folds back into the button.
#[derive(PartialEq)]
struct PopoverDemo;

impl Component for PopoverDemo {
    fn render(&self) -> impl IntoElement {
        const TIMES: [(&str, &[&str]); 3] = [("In an hour", ALARM), ("Tonight at 8", MOON), ("Tomorrow morning", SUNRISE)];
        let mut picked = use_state(|| None::<usize>);
        let open = use_state(|| false);
        use_auto(open);
        let mut popover = GlassPopover::new(picked().map_or("Remind me", |i| TIMES[i].0))
            .leading(icon(ALARM))
            .title("Remind me")
            .description("We will send one notification, then leave you alone.")
            .open(open);
        for (i, (label, svg)) in TIMES.into_iter().enumerate() {
            popover = popover.close(GlassPopoverClose::new(label).icon(icon(svg)).on_press(move |()| picked.set(Some(i))));
        }
        stage(480., 7, 0., popover)
    }
}

/// glass-menu-basic.tsx: the round button's own glass pours down into the menu and the dots go.
#[derive(PartialEq)]
struct MenuDemo;

impl Component for MenuDemo {
    fn render(&self) -> impl IntoElement {
        let open = use_state(|| false);
        use_auto(open);
        stage(
            416.,
            9,
            0.,
            GlassMenu::new("More")
                .icon(StrokeIcon::new(ELLIPSIS, 16., 2.5))
                .item(GlassMenuItem::new("Save to library").icon(icon(HEART)))
                .item(GlassMenuItem::new("Share").icon(icon(SHARE)))
                .item(GlassMenuItem::new("Download").icon(icon(DOWNLOAD)))
                .item(GlassMenuItem::new("Move to").icon(icon(FOLDER_INPUT)).sub([
                    GlassMenuItem::new("Favourites"),
                    GlassMenuItem::new("Archive"),
                    GlassMenuItem::new("New folder…"),
                ]))
                .separator()
                .item(GlassMenuItem::new("Delete").icon(StrokeIcon::new(DELETE, 16., 1.5).color(RED)).destructive())
                .open(open),
        )
    }
}
