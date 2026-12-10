//! glass-tabs-basic.tsx: click or drag; the selection slides as a lens that bends the labels it
//! passes. (The web rolls the figure to its new value with NumberFlow; here it changes at once.
//! The web takes the small size under a 360 px wide screen; the gallery is wider.)

use freya::prelude::*;
use liquid_glass::*;

const RANGES: [(&str, &str, &str); 4] = [("Day", "day", "8.4"), ("Week", "week", "52.1"), ("Month", "month", "214"), ("Year", "year", "2,480")];

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut range = use_state(|| 1usize);
        let (_, name, value) = RANGES[range()];
        // `flex flex-col items-center gap-8`: the figure (`text-6xl font-semibold tracking-tight`,
        // its unit `ml-1.5 text-2xl font-medium text-neutral-500`), its caption (`mt-2 text-sm`), the tabs.
        rect()
            .center()
            .spacing(32.)
            .color(Color::WHITE)
            .child(
                rect()
                    .center()
                    .child(
                        rect()
                            .horizontal()
                            .cross_align(Alignment::End)
                            .child(rect().font_size(60.).font_weight(FontWeight::SEMI_BOLD).child(value))
                            .child(rect().font_size(24.).font_weight(FontWeight::MEDIUM).color((115, 115, 115)).margin((0., 0., 8., 6.)).child("km")),
                    )
                    .child(rect().margin((8., 0., 0., 0.)).font_size(14.).color((163, 163, 163)).child(format!("Distance this {name}"))),
            )
            .child(
                GlassTabs::new(RANGES.map(|r| r.0), move |i| range.set(i))
                    .selected(range())
                    .size(GlassTabsSize::Lg)
                    .dark()
                    .a11y_name("Range"),
            )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
