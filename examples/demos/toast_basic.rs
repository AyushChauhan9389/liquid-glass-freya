//! glass-toast-basic.tsx, the Toast page's hero demo: press Notify. At the top right of the window
//! the page leans in, a toast comes up out of it and a ripple runs out as the page lets go. Press
//! again and the toasts pile up behind the newest. Press the pile and it opens into a list under its
//! header: Show less folds it back, and the cross opens into Clear under the pointer. Swipe a toast
//! up or to the right, close it from its corner, or wait: each leaves by itself after five seconds.
//! The toaster is the demo's own (`Toaster::new()`), so its toasts do not mix with the page's.
use freya::prelude::*;
use liquid_glass::*;

// Hugeicons' Notification01Icon (stroke 1.5), path for path.
const BELL: &[&str] = &[
    "M15.5 18C15.5 19.933 13.933 21.5 12 21.5C10.067 21.5 8.5 19.933 8.5 18",
    "M19.2311 18H4.76887C3.79195 18 3 17.208 3 16.2311C3 15.762 3.18636 15.3121 3.51809 14.9803L4.12132 14.3771C4.68393 13.8145 5 13.0514 5 12.2558V9.5C5 5.63401 8.13401 2.5 12 2.5C15.866 2.5 19 5.634 19 9.5V12.2558C19 13.0514 19.3161 13.8145 19.8787 14.3771L20.4819 14.9803C20.8136 15.3121 21 15.762 21 16.2311C21 17.208 20.208 18 19.2311 18Z",
];

const NEWS: [(&str, &str, &str); 4] = [
    ("Event created", "Friday, June 12 at 10:00", "Undo"),
    ("Message sent", "To the whole design team", "Undo"),
    ("Hollis joined the board", "They can edit the launch plan", "Open"),
    ("Invoice sent", "In\u{e8}s Moreau \u{b7} $240.00", "View"),
];

/// The docs' stage: `relative isolate flex h-[22rem] w-full max-w-xl items-center justify-center`,
/// with the Press demo's fine grid behind it, centred (40 px cells, each drawing its own top and
/// left line, `bg-white/10`).
fn stage(demo: impl IntoElement) -> Rect {
    const COLS: usize = 13;
    const ROWS: usize = 7;
    let grid = super::grid::grid(COLS, ROWS);
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(352.))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().layer(8).child(demo))
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let toaster = use_hook(Toaster::new);
        let mut count = use_state(|| 0usize);
        // The toasts leave with the demo.
        use_drop({
            let toaster = toaster.clone();
            move || toaster.dismiss(None)
        });
        let notify = {
            let toaster = toaster.clone();
            move |_| {
                let (title, description, action) = NEWS[*count.peek() % NEWS.len()];
                *count.write() += 1;
                toaster.show(ToastOptions::new(title).description(description).action_label(action));
            }
        };
        stage(
            rect()
                .child(GlassButton::new().size(GlassButtonSize::Lg).icon(StrokeIcon::new(BELL, 18., 1.5).color(Color::WHITE), 0).icon_start().label("Notify").on_press(notify))
                .child(GlassToaster::new().toaster(toaster).title("Notifications")),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
