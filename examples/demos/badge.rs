//! glass-badge-basic.tsx: a plain card with one orange badge on its corner. Hover the card: the
//! text flows faster. (The month we are in, in Turkish, as on the site.)

use freya::prelude::*;
use liquid_glass::*;

const MONTHS: [&str; 12] = ["Ocak", "\u{15e}ubat", "Mart", "Nisan", "May\u{131}s", "Haziran", "Temmuz", "A\u{11f}ustos", "Eyl\u{fc}l", "Ekim", "Kas\u{131}m", "Aral\u{131}k"];

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut over = use_state(|| false);
        let month = MONTHS[(LocalTime::now().month as usize).clamp(1, 12) - 1];
        // `relative w-full max-w-xs rounded-[28px] border dark:border-white/20 p-6`, in the stage's `px-6`.
        rect().width(Size::fill()).padding((0., 24.)).center().child(
            rect()
                .width(Size::fill())
                .max_width(Size::px(320.))
                .corner_radius(28.)
                .padding(24.)
                .border(Border::new().width(1.).fill((255, 255, 255, 51)).alignment(BorderAlignment::Inner))
                .on_pointer_enter(move |_| over.set(true))
                .on_pointer_leave(move |_| over.set(false))
                .child(rect().font_size(24.).color(Color::WHITE).child(month))
                .child(rect().margin((8., 0., 0., 0.)).font_size(14.).color((163, 163, 163)).child("Sliders, switches and checkboxes, now in liquid glass."))
                // `absolute -top-2.5 -right-2.5 bg-orange-600` (an absolute child is placed from inside the padding).
                .child(rect().position(Position::new_absolute().top(-34.).right(-34.)).layer(2).child(GlassBadge::new("New").color((0xf5, 0x49, 0x00)).hovered(over()))),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
