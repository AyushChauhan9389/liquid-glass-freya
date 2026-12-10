//! glass-toast-custom.tsx: a toast of your own. The toaster renders each toast, and whatever else it
//! needs comes in `data`: here every message carries its sender, drawn as a disc of flat colour
//! before the text, and the stack stands at the bottom of the window, in the middle. Swipe a
//! message down to dismiss it.
use freya::prelude::*;
use liquid_glass::*;

// Hugeicons' Mail01Icon (stroke 1.5), path for path.
const MAIL: &[&str] = &[
    "M2 6L8.91302 9.91697C11.4616 11.361 12.5384 11.361 15.087 9.91697L22 6",
    "M2.01577 13.4756C2.08114 16.5412 2.11383 18.0739 3.24496 19.2094C4.37608 20.3448 5.95033 20.3843 9.09883 20.4634C11.0393 20.5122 12.9607 20.5122 14.9012 20.4634C18.0497 20.3843 19.6239 20.3448 20.7551 19.2094C21.8862 18.0739 21.9189 16.5412 21.9842 13.4756C22.0053 12.4899 22.0053 11.5101 21.9842 10.5244C21.9189 7.45886 21.8862 5.92609 20.7551 4.79066C19.6239 3.65523 18.0497 3.61568 14.9012 3.53657C12.9607 3.48781 11.0393 3.48781 9.09882 3.53656C5.95033 3.61566 4.37608 3.65521 3.24495 4.79065C2.11382 5.92608 2.08114 7.45885 2.01576 10.5244C1.99474 11.5101 1.99475 12.4899 2.01577 13.4756Z",
];

/// Who sent a message: initials on a disc of colour.
struct Sender {
    initials: &'static str,
    color: (u8, u8, u8),
}

const MESSAGES: [(&str, &str, Sender); 3] = [
    ("Hollis Grant", "Can you review the draft before noon?", Sender { initials: "HG", color: (0x25, 0x63, 0xeb) }),
    ("In\u{e8}s Moreau", "The invoice went out this morning.", Sender { initials: "IM", color: (0xdb, 0x27, 0x77) }),
    ("Tom\u{e1}s Rey", "Lunch at one? The usual place.", Sender { initials: "TR", color: (0x05, 0x96, 0x69) }),
];

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The docs' stage: `relative isolate flex h-[22rem] w-full max-w-xl items-center justify-center`,
/// with the Press demo's fine grid behind it, centred (40 px cells, each drawing its own top and
/// left line, `bg-white/10`).
fn stage(demo: impl IntoElement) -> Rect {
    const COLS: usize = 13;
    const ROWS: usize = 7;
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
    let grid = rect().width(Size::px(COLS as f32 * 40.)).height(Size::px(ROWS as f32 * 40.)).children(cells.collect::<Vec<Element>>());
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(352.))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(demo))
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let toaster = use_hook(|| Toaster::with_duration(8000.));
        let mut count = use_state(|| 0usize);
        let replied = use_state(String::new);
        use_drop({
            let toaster = toaster.clone();
            move || toaster.dismiss(None)
        });
        let receive = {
            let toaster = toaster.clone();
            move |_| {
                let i = *count.peek() % MESSAGES.len();
                *count.write() += 1;
                let (title, description, _) = &MESSAGES[i];
                let who = title.to_string();
                toaster.show(ToastOptions::new(*title).description(*description).data(i).action("Reply", move || *replied.write_unchecked() = who.clone()));
            }
        };
        stage(
            rect()
                .center()
                .spacing(16.)
                .child(GlassButton::new().size(GlassButtonSize::Lg).icon(StrokeIcon::new(MAIL, 18., 1.5).color(Color::WHITE), 0).icon_start().label("New message").on_press(receive))
                // `h-5 text-sm text-neutral-400`
                .child(rect().height(Size::px(20.)).font_size(14.).color((161, 161, 161)).child(if replied.read().is_empty() { String::new() } else { format!("Replying to {}", replied.read()) }))
                .child(GlassToaster::new().toaster(toaster).side(ToastSide::Bottom).align(ToastAlign::Center).render(|t: &ToastData| {
                    let sender = &MESSAGES[t.data.as_ref().and_then(|d| d.downcast_ref::<usize>()).copied().unwrap_or(0)].2;
                    GlassToast::new()
                        .icon(Some(
                            rect()
                                .width(Size::px(36.))
                                .height(Size::px(36.))
                                .corner_radius(18.)
                                .center()
                                .background(sender.color)
                                .font_size(12.)
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(Color::WHITE)
                                .child(sender.initials)
                                .into(),
                        ))
                        .child(rect().width(Size::flex(1.)).spacing(2.).child(GlassToastTitle::new(t)).child(GlassToastDescription::new(t)))
                        .child(GlassToastAction::new(t))
                })),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
