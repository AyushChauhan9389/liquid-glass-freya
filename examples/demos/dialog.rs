//! glass-dialog-basic.tsx: press it and the page dims and a pane of glass rises in the middle of the
//! screen, a little past its size, then settled. Enter saves, and Escape, Cancel or a press outside
//! closes it. The field is a capsule, in line with the buttons under it.

use freya::prelude::*;
use liquid_glass::*;

// shortcut: hugeicons' own paths are not in this repo; drawn to the same 24 px grid and 1.5 px stroke.
const PENCIL: &[&str] = &["M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z", "m15 5 3 3"];

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The docs' stage: `relative isolate flex h-… w-full max-w-xl items-center justify-center`, with
/// the fine grid behind (40 px cells, each drawing its own top and left line, `bg-white/10`),
/// centred, `dy` px below the middle.
fn stage(height: f32, cols: usize, rows: usize, dy: f32, demo: impl IntoElement) -> Rect {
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
    let grid = rect().width(Size::px(cols as f32 * 40.)).height(Size::px(rows as f32 * 40.)).children(cells.collect::<Vec<Element>>());
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(height))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().offset_y(dy).child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(demo))
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut open = use_state(|| false);
        let mut name = use_state(|| "Spring launch".to_string());
        let draft = use_state(|| "Spring launch".to_string());
        // `onSubmit`: the name, trimmed (the field is `required`: an empty one saves nothing).
        let mut save = move || {
            let next = draft.read().trim().to_string();
            if !next.is_empty() {
                name.set(next);
            }
        };
        stage(
            352.,
            13,
            7,
            0.,
            rect()
                .child(
                    GlassButton::new()
                        .size(GlassButtonSize::Lg)
                        .icon(StrokeIcon::new(PENCIL, 18., 1.5), 0)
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

pub fn demo() -> Element {
    Demo.into_element()
}
