//! glass-input-basic.tsx, the Input page's hero demo: an email field and a Subscribe button over
//! the Press demo's fine grid. Subscribe (or Enter) with the field empty, or with "hollis": the
//! Field shakes and the message rises in under it, then goes up and out two seconds later.
//!
//! Not literal: the phone layout (the button under the field, moving down out of the message's
//! way: `onShownChange`, `followGlass`) is left out; this is the desktop row.
use freya::prelude::*;
use liquid_glass::*;

const COLS: usize = 13;
const ROWS: usize = 7;

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize) -> f32 {
    let (c, r) = (col as f32, row as f32);
    let distance = ((c - (COLS as f32 - 1.) / 2.) / (COLS as f32 / 2.)).hypot((r - (ROWS as f32 - 1.) / 2.) / (ROWS as f32 / 2.));
    ((1. - distance) / 0.45).clamp(0., 1.)
}

/// The Press demo's grid, centred on the field: every 40 px cell draws its own top and left line.
fn grid(field_w: f32, field_h: f32) -> Rect {
    let (w, h) = (COLS as f32 * 40., ROWS as f32 * 40.);
    let line = Color::from_af32rgb(0.1, 255, 255, 255);
    rect()
        .position(Position::new_absolute().left((field_w - w) / 2.).top((field_h - h) / 2.))
        .width(Size::px(w))
        .height(Size::px(h))
        .children((0..ROWS).map(|row| {
            rect()
                .horizontal()
                .children((0..COLS).map(|col| {
                    rect()
                        .width(Size::px(40.))
                        .height(Size::px(40.))
                        .opacity(fade(col, row))
                        .child(rect().position(Position::new_absolute().left(0.).top(0.)).width(Size::px(40.)).height(Size::px(1.)).background(line))
                        .child(rect().position(Position::new_absolute().left(0.).top(0.)).width(Size::px(1.)).height(Size::px(40.)).background(line))
                        .into_element()
                }))
                .into_element()
        }))
}

/// Hugeicons Mail01Icon.
const MAIL: &[&str] = &[
    "M2 6L8.91302 9.91697C11.4616 11.361 12.5384 11.361 15.087 9.91697L22 6",
    "M2.01577 13.4756C2.08114 16.5412 2.11383 18.0739 3.24496 19.2094C4.37608 20.3448 5.95033 20.3843 9.09883 20.4634C11.0393 20.5122 12.9607 20.5122 14.9012 20.4634C18.0497 20.3843 19.6239 20.3448 20.7551 19.2094C21.8862 18.0739 21.9189 16.5412 21.9842 13.4756C22.0053 12.4899 22.0053 11.5101 21.9842 10.5244C21.9189 7.45886 21.8862 5.92609 20.7551 4.79066C19.6239 3.65523 18.0497 3.61568 14.9012 3.53657C12.9607 3.48781 11.0393 3.48781 9.09882 3.53656C5.95033 3.61566 4.37608 3.65521 3.24495 4.79065C2.11382 5.92608 2.08114 7.45885 2.01576 10.5244C1.99474 11.5101 1.99475 12.4899 2.01577 13.4756Z",
];

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let email = use_state(String::new);
        let mut subscribed = use_state(String::new);
        let mut submitted = use_state(|| 0u64);
        let mut field_w = use_state(|| 0f32);
        // `onValueChange={() => setSubscribed('')}`.
        let seen = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(String::new())));
        if *seen.borrow() != *email.read() {
            *seen.borrow_mut() = email.read().clone();
            if !subscribed.peek().is_empty() {
                subscribed.set(String::new());
            }
        }
        let check = validity(&email.read(), true, InputKind::Email);
        let mut submit = move || match validity(&email.peek(), true, InputKind::Email) {
            None => subscribed.set(email.peek().clone()),
            Some(_) => *submitted.write() += 1,
        };
        let n = submitted();

        // `relative isolate flex h-[24rem] w-full max-w-xl items-center justify-center`.
        rect().width(Size::fill()).max_width(Size::px(576.)).height(Size::px(384.)).center().child(
            // The form: `flex w-full max-w-md sm:flex-row sm:items-center gap-2`.
            rect()
                .width(Size::fill())
                .max_width(Size::px(448.))
                .horizontal()
                .content(Content::flex())
                .cross_align(Alignment::center())
                .spacing(8.)
                .child(
                    rect()
                        .width(Size::flex(1.))
                        .on_sized(move |e: Event<SizedEventData>| field_w.set_if_modified(e.area.width()))
                        .child(grid(field_w(), 48.))
                        // (`-z-10` on the grid: natively the field is lifted over it instead. Freya paints
                        // by depth plus layer, and the grid's lines are three levels deeper than this: the
                        // glass must come after them to bend them.)
                        .child(rect().width(Size::fill()).layer(4).child(
                            GlassField::new(n, check.is_some())
                                .width(Size::fill())
                                .child(
                                    // `absolute bottom-full mb-2 px-4 text-sm font-medium`.
                                    rect()
                                        .position(Position::new_absolute().left(0.).top(-28.))
                                        .padding((0., 16.))
                                        .font_size(14.)
                                        .font_weight(FontWeight::MEDIUM)
                                        .color(Color::WHITE)
                                        .child(label().text("Email").line_height(20. / 14.)),
                                )
                                .child(
                                    GlassInput::new(email)
                                        .size(GlassInputSize::Lg)
                                        .kind(InputKind::Email)
                                        .required(true)
                                        .placeholder("you@example.com")
                                        .clearable(false)
                                        .shake(false)
                                        .start(StrokeIcon::new(MAIL, 18., 1.5).color(Color::WHITE))
                                        .on_submit(move |_| submit())
                                        .full_width(),
                                )
                                .child(
                                    // `absolute inset-x-0 top-full mt-2`.
                                    rect()
                                        .position(Position::new_absolute().left(0.).top(48. + 8.))
                                        .width(Size::fill())
                                        .child(GlassInputError::new("Enter your email address.", check, n).matches(Validity::ValueMissing))
                                        .child(GlassInputError::new("Enter a valid email address.", check, n).matches(Validity::TypeMismatch)),
                                ),
                        )),
                )
                .child(
                    GlassButton::new()
                        .size(GlassButtonSize::Lg)
                        .tinted(Color::from_rgb(0x0a, 0x84, 0xff))
                        .color(Color::WHITE)
                        .label(if subscribed.read().is_empty() { "Subscribe" } else { "Subscribed" })
                        .on_press(move |_| submit()),
                ),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
