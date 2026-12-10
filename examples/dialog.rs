//! `cargo run --example dialog`: the docs demos of Dialog (the web kit's
//! `src/docs/demos/glass-dialog-{basic,alert,inline}.tsx`) on the site's dark page.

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
                .with_size((WIDTH * 2. + GAP * 3.) as f64, (352. + 416. + GAP * 3.) as f64)
                .with_title("Liquid Glass · Dialog")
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
        .child(rect().horizontal().spacing(GAP).child(BasicDemo).child(AlertDemo))
        .child(InlineDemo)
}

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The Press demo's fine grid, centred on the stage: every cell draws its own top and left line.
fn grid(height: f32) -> Rect {
    const COLS: usize = 13;
    const ROWS: usize = 7;
    let (w, h) = (COLS as f32 * 40., ROWS as f32 * 40.);
    let cells = (0..COLS * ROWS).map(|i| {
        let (col, row) = (i % COLS, i / COLS);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, COLS, ROWS))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    rect()
        .position(Position::new_absolute().left((WIDTH - w) / 2.).top((height - h) / 2.))
        .width(Size::px(w))
        .height(Size::px(h))
        .children(cells.collect::<Vec<Element>>())
}

fn stage(height: f32, demo: impl IntoElement) -> Rect {
    rect()
        .width(Size::px(WIDTH))
        .height(Size::px(height))
        .corner_radius(16.)
        .background(TILE)
        .child(grid(height))
        .child(rect().position(Position::new_absolute()).width(Size::px(WIDTH)).height(Size::px(height)).center().layer(8).child(demo))
}

// shortcut: hugeicons' own paths are not in this repo; these are drawn to the same 24 px grid.
const PENCIL: &[&str] = &["M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z", "m15 5 3 3"];
const DELETE: &[&str] = &["M3 6h18", "M8.5 6V4.5A1.5 1.5 0 0 1 10 3h4a1.5 1.5 0 0 1 1.5 1.5V6", "m5.5 6 1 13.5A1.5 1.5 0 0 0 8 21h8a1.5 1.5 0 0 0 1.5-1.5l1-13.5", "M10 11v5M14 11v5"];
const UNDO: &[&str] = &["M3 12a9 9 0 1 0 3-6.7", "M3 4v5h5"];
const LINK: &[&str] = &["M10 14a4 4 0 0 0 5.66 0l3-3a4 4 0 0 0-5.66-5.66l-1 1", "M14 10a4 4 0 0 0-5.66 0l-3 3a4 4 0 0 0 5.66 5.66l1-1"];

fn icon(paths: &'static [&'static str], size: f32) -> StrokeIcon {
    StrokeIcon::new(paths, size, 1.5).color(Color::WHITE)
}

/// glass-dialog-basic.tsx: press it, the page dims and a pane rises in the middle of the screen.
/// Enter saves; Escape, Cancel or a press outside closes it. The field is a capsule, in line with
/// the buttons under it.
#[derive(PartialEq)]
struct BasicDemo;

impl Component for BasicDemo {
    fn render(&self) -> impl IntoElement {
        let mut open = use_state(|| false);
        let mut name = use_state(|| "Spring launch".to_string());
        let draft = use_state(|| "Spring launch".to_string());
        let mut save = move || {
            let next = draft.read().trim().to_string();
            if !next.is_empty() {
                name.set(next);
            }
        };
        stage(
            352.,
            rect()
                .child(
                    GlassButton::new()
                        .size(GlassButtonSize::Lg)
                        .icon(icon(PENCIL, 18.), 0)
                        .icon_start()
                        .label(name.read().clone())
                        .on_press(move |_| open.set(true)),
                )
                .child(
                    GlassDialog::new(open)
                        .child(GlassDialog::title("Rename Board"))
                        .child(GlassDialog::description("Everyone on the team will see the new name."))
                        // `-mx-2 h-12 rounded-full bg-current/8 px-5`.
                        .child(
                            rect()
                                .width(Size::func(|c| Some(c.parent + 16.)))
                                .margin((0., 0., 0., -8.))
                                .height(Size::px(48.))
                                .padding((0., 20.))
                                .corner_radius(999.)
                                .background((255, 255, 255, 20))
                                .cross_align(Alignment::Center)
                                .child(
                                    Input::new(draft)
                                        .flat()
                                        .theme_colors(InputColorsThemePartial {
                                            background: Some(Color::TRANSPARENT.into()),
                                            focus_background: Some(Color::TRANSPARENT.into()),
                                            border_fill: Some(Color::TRANSPARENT.into()),
                                            focus_border_fill: Some(Color::TRANSPARENT.into()),
                                            color: Some(Color::WHITE.into()),
                                            placeholder_color: Some(Color::from_argb(128, 255, 255, 255).into()),
                                        })
                                        .width(Size::fill())
                                        .auto_focus(true)
                                        .on_submit(move |_| {
                                            save();
                                            open.set(false);
                                        }),
                                ),
                        )
                        .child(GlassDialog::footer([
                            GlassDialogClose::new("Cancel"),
                            GlassDialogClose::new("Save").solid().on_press(move |()| save()),
                        ])),
                ),
        )
    }
}

/// glass-dialog-alert.tsx: a question that must be answered before anything is deleted. A press
/// outside does not close it. An alert that comes back every time offers to stop asking.
#[derive(PartialEq)]
struct AlertDemo;

impl Component for AlertDemo {
    fn render(&self) -> impl IntoElement {
        let mut open = use_state(|| false);
        let mut emptied = use_state(|| false);
        let mut suppress = use_state(|| false);
        let mut asking = use_state(|| true);
        let button = if emptied() {
            GlassButton::new().size(GlassButtonSize::Lg).icon(icon(UNDO, 18.), 1).icon_start().label("Put them back").on_press(move |_| emptied.set(false))
        } else {
            GlassButton::new()
                .size(GlassButtonSize::Lg)
                .icon(icon(DELETE, 18.), 2)
                .icon_start()
                .label("Empty Trash")
                .on_press(move |_| if asking() { open.set(true) } else { emptied.set(true) })
        };
        stage(
            352.,
            rect().child(button).child(
                GlassDialog::new(open)
                    .alert()
                    .child(GlassDialog::icon(icon(DELETE, 24.)))
                    .child(GlassDialog::title("Empty the trash?"))
                    .child(GlassDialog::description("Three boards will be deleted for good. You can’t undo this."))
                    .child(liquid_glass::Checkbox::new().label("Don’t ask again").size(CheckboxSize::Sm).checked(suppress()).on_change(move |v| suppress.set(v)))
                    .child(GlassDialog::footer([
                        GlassDialogClose::new("Cancel"),
                        GlassDialogClose::new("Empty Trash").solid().on_press(move |()| {
                            emptied.set(true);
                            if suppress() {
                                asking.set(false);
                            }
                        }),
                    ])),
            ),
        )
    }
}

/// glass-dialog-inline.tsx: an album in a frame of its own, as an app preview would be. `inline`
/// keeps the dialog and its dim inside the frame. The pane's rim bends the photos it covers.
#[derive(PartialEq)]
struct InlineDemo;

impl Component for InlineDemo {
    fn render(&self) -> impl IntoElement {
        const PHOTOS: [(u8, u8, u8); 8] = [
            (0x0a, 0x84, 0xff),
            (0xff, 0x6b, 0x3d),
            (0xff, 0xd6, 0x0a),
            (0x30, 0xd1, 0x58),
            (0xbf, 0x5a, 0xf2),
            (0xff, 0x37, 0x5f),
            (0x64, 0xd2, 0xff),
            (0xff, 0x9f, 0x0a),
        ];
        let mut open = use_state(|| false);
        let mut copied = use_state(|| false);
        let photo_row = |row: usize| -> Element {
            rect()
                .horizontal()
                .spacing(12.)
                .width(Size::fill())
                .height(Size::flex(1.))
                .content(Content::flex())
                .children(
                    PHOTOS[row * 4..row * 4 + 4]
                        .iter()
                        .map(|c| rect().width(Size::flex(1.)).height(Size::fill()).corner_radius(16.).background(*c).into())
                        .collect::<Vec<Element>>(),
                )
                .into()
        };
        // `rounded-[28px] bg-neutral-900 pb-8`, the album behind (`p-5`), the button at the bottom.
        rect()
            .width(Size::px(WIDTH))
            .height(Size::px(416.))
            .corner_radius(28.)
            .background((23, 23, 23))
            .overflow(Overflow::Clip)
            .child(
                rect()
                    .position(Position::new_absolute())
                    .width(Size::fill())
                    .height(Size::fill())
                    .padding(20.)
                    .content(Content::flex())
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .padding((0., 4., 16., 4.))
                            .content(Content::flex())
                            .cross_align(Alignment::End)
                            .child(rect().width(Size::flex(1.)).font_size(18.).font_weight(FontWeight::SEMI_BOLD).child("Lisbon, May"))
                            .child(rect().font_size(14.).opacity(0.6).child("8 photos")),
                    )
                    .child(rect().width(Size::fill()).height(Size::flex(1.)).spacing(12.).content(Content::flex()).child(photo_row(0)).child(photo_row(1))),
            )
            .child(
                rect()
                    .position(Position::new_absolute())
                    .width(Size::fill())
                    .height(Size::fill())
                    .main_align(Alignment::End)
                    .cross_align(Alignment::Center)
                    .padding((0., 0., 32., 0.))
                    .child(
                        GlassButton::new()
                            .size(GlassButtonSize::Lg)
                            .icon(icon(LINK, 18.), 0)
                            .icon_start()
                            .label(if copied() { "Link copied" } else { "Share album" })
                            .on_press(move |_| open.set(true)),
                    ),
            )
            .child(
                rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).child(
                    GlassDialog::new(open)
                        .inline()
                        .child(GlassDialog::title("Share This Album"))
                        .child(GlassDialog::description("Anyone with the link can see all 8 photos. You can turn it off at any time."))
                        .child(GlassDialog::footer([
                            GlassDialogClose::new("Not Now"),
                            GlassDialogClose::new("Copy Link").solid().on_press(move |()| copied.set(true)),
                        ])),
                ),
            )
    }
}
