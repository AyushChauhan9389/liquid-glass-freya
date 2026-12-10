//! glass-slide-to-confirm-mirror.tsx: an alarm. Your own clock, Snooze and the slide. Snooze is a
//! plain button, no glass: flat orange. The track is bare (`fill(false)`): the thumb pulls no fill
//! behind it and bends the label alone. With `mirror`, the held thumb's rim picks up the orange
//! button above it. (The tile is narrower than the web's `@lg`: the clock is on top.)

use std::time::Duration;

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

use super::icons;

/// `toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' })`
fn clock() -> String {
    let t = LocalTime::now();
    format!("{:02}:{:02}", t.hour, t.minute)
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut time = use_state(clock);
        use_hook(move || {
            spawn(async move {
                loop {
                    timer(Duration::from_secs(1)).await;
                    let now = clock();
                    if *time.peek() != now {
                        time.set(now);
                    }
                }
            });
        });
        // `h-24 w-full rounded-full bg-orange-500 text-xl font-semibold text-white`
        let snooze = rect()
            .width(Size::fill())
            .height(Size::px(96.))
            .corner_radius(999.)
            .background((255, 105, 0))
            .center()
            .color(Color::WHITE)
            .font_size(20.)
            .font_weight(FontWeight::SEMI_BOLD)
            .cursor(CursorIcon::Pointer)
            .child("Snooze");
        // `flex flex-col items-center gap-8`, in the stage's `px-6`.
        rect()
            .width(Size::fill())
            .padding((0., 24.))
            .center()
            .spacing(32.)
            .child(
                rect()
                    .center()
                    // `flex items-center gap-2 text-lg dark:text-neutral-400`, the icon `size-5`.
                    .child(
                        rect()
                            .horizontal()
                            .cross_align(Alignment::center())
                            .spacing(8.)
                            .font_size(18.)
                            .color((163, 163, 163))
                            .child(Element::from(StrokeIcon::new(icons::ALARM_CLOCK, 20., 1.5).color((163, 163, 163))))
                            .child(rect().horizontal().spacing(5.).child(rect().font_weight(FontWeight::LIGHT).child("Time to")).child("wake up")),
                    )
                    // `mt-1 text-7xl font-semibold tracking-tight tabular-nums dark:text-white`
                    .child(
                        rect()
                            .margin((4., 0., 0., 0.))
                            .font_size(72.)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .font_feature(FontFeature::TABULAR_NUMBERS)
                            .color(Color::WHITE)
                            .child(time.read().clone()),
                    ),
            )
            // `flex w-full max-w-72 flex-col gap-3`
            .child(
                rect().width(Size::fill()).max_width(Size::px(288.)).spacing(12.).child(snooze).child(
                    GlassSlideToConfirm::new("Slide to stop", |_| {})
                        .size(GlassSlideSize::Xl)
                        .fill(false)
                        .mirror(true)
                        // `<span className="size-7 rounded-md bg-current" />`
                        .icon_with(|ink| rect().width(Size::px(28.)).height(Size::px(28.)).corner_radius(6.).background(ink).into())
                        // `dark:bg-white dark:text-neutral-900`
                        .fill_color(Color::WHITE)
                        .fill_text((23, 23, 23))
                        .success_label("Stopped")
                        .reset_after(2600)
                        .fill_width()
                        .surface((23, 23, 26)),
                ),
            )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
