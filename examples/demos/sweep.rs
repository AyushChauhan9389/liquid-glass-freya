//! glass-sweep-basic.tsx: press it: the page leans in towards the button while the payment runs;
//! the button lands its success and a wave of colour opens from under it over the whole screen,
//! with the next page behind it. The button is a GlassActionButton with `sweep`: its own action is
//! the work the page waits on (a timer stands in for the request) and `change` turns the page.
//!
//! Not literal: the button keeps its colour on the success (the web turns it green from its
//! `data-state`), and the droplet's arrow is the kit's own (the web's points up).

use std::{rc::Rc, time::Duration};

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

use super::menu::stage;

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut paid = use_state(|| false);
        // Changed to hand the button back: its droplet splits off again and the label morphs back.
        let mut order = use_state(|| 0u64);
        let change = use_hook(|| {
            Rc::new(move || {
                let mut paid = paid;
                paid.set(true);
            }) as Rc<dyn Fn()>
        });
        let is_paid = paid();
        stage(
            352.,
            13,
            7,
            0.,
            // `flex flex-col items-center justify-center gap-6 text-center`
            rect()
                .center()
                .spacing(24.)
                // `flex h-10 items-end text-4xl font-semibold tracking-tight tabular-nums dark:text-white`
                .child(
                    rect()
                        .height(Size::px(40.))
                        .main_align(Alignment::End)
                        .font_size(36.)
                        .font_weight(FontWeight::SEMI_BOLD)
                        .font_feature(FontFeature::TABULAR_NUMBERS)
                        .color(Color::WHITE)
                        .child(if is_paid { "Paid" } else { "$48.00" }),
                )
                // `dark:bg-white dark:text-neutral-900`; GREEN: deep, vivid, light, pale.
                .child(
                    GlassActionButton::new("Pay now", || async {
                        timer(Duration::from_millis(600)).await;
                        Ok(())
                    })
                    .reset_key(order())
                    .size(ActionSize::Lg)
                    .tinted(Color::WHITE)
                    .color((23, 23, 23))
                    .pending_label("Paying")
                    .success_label("Paid")
                    .sweep(ActionSweep {
                        from: Some(SweepFrom::Center),
                        colors: Some([Color::from_rgb(0x00, 0x96, 0x46), Color::from_rgb(0x35, 0xba, 0x00), Color::from_rgb(0x8c, 0xeb, 0x5a), Color::from_rgb(0xc4, 0xff, 0x78)]),
                        change: Some(change),
                        ..ActionSweep::new()
                    }),
                )
                // `h-10 text-sm dark:text-neutral-400`
                .child(rect().height(Size::px(40.)).font_size(14.).color((163, 163, 163)).child(if is_paid {
                    rect()
                        .cursor(CursorIcon::Pointer)
                        .on_press(move |_| {
                            paid.set(false);
                            *order.write() += 1;
                        })
                        .child("Back to the order")
                } else {
                    rect().child("Two tickets, Friday at 20:00")
                })),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
