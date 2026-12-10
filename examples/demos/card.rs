//! glass-card-basic.tsx: two rows of colour slide behind the card, and its rim bends them as they
//! pass. (The web's second card shows from a 452 px wide stage: the tile is narrower.)
//!
//! Not literal: the rows do not fade out at both sides (the web masks them with an SVG ramp).

use freya::prelude::*;
use liquid_glass::*;

use super::icons;

const COLOURS: [(u8, u8, u8); 6] = [(0x0a, 0x84, 0xff), (0xff, 0x6b, 0x3d), (0x30, 0xd1, 0x58), (0xff, 0x37, 0x5f), (0xff, 0xd6, 0x0a), (0xbf, 0x5a, 0xf2)];
/// A pill and its gap (`h-12 w-24`, `gap-3`); one half of a row is twelve of them.
const PILL: f32 = 96. + 12.;
const HALF_ROW: f32 = PILL * 12.;
/// `py-14` around a `size-44` card.
const HEIGHT: f32 = 56. + 176. + 56.;

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        // Two identical halves slide by exactly one half (40 s and 48 s a lap, the second reversed).
        // Off screen the rows stand still and ask for no frames.
        let laps = use_sim(
            || (0f32, 0f32, false),
            |l: &mut (f32, f32, bool), dt| {
                l.0 = (l.0 + dt / 40.).rem_euclid(1.);
                l.1 = (l.1 + dt / 48.).rem_euclid(1.);
                l.2
            },
        );
        let (a, b, _) = *laps.state.read();
        let (laps_v, laps_h) = (laps.clone(), laps.clone());
        let row = |shift: usize, x: f32, top: f32| {
            rect().position(Position::new_absolute().left(x).top(top)).horizontal().spacing(12.).children(
                (0..24)
                    .map(|i| rect().width(Size::px(96.)).height(Size::px(48.)).corner_radius(999.).background(COLOURS[(i + shift) % 6]).into())
                    .collect::<Vec<Element>>(),
            )
        };
        // `flex flex-col justify-center gap-3`: the two rows about the middle.
        let top = (HEIGHT - (48. + 12. + 48.)) / 2.;
        rect()
            .width(Size::fill())
            .height(Size::px(HEIGHT))
            .center()
            .overflow(Overflow::Clip)
            .on_visible(move |_| {
                let mut st = laps_v.state;
                st.write().2 = true;
                laps_v.wake();
            })
            .on_hidden(move |_| {
                let mut st = laps_h.state;
                st.write().2 = false;
            })
            .child(row(0, -a * HALF_ROW, top))
            .child(row(3, -HALF_ROW + b * HALF_ROW, top + 60.))
            // (The pills are nested deeper than the card: Freya paints by depth, so the card is lifted over them.)
            .child(
                rect().layer(4).child(
                    // `flex size-44 flex-col justify-between p-4`
                    GlassCard::new().width(Size::px(176.)).height(Size::px(176.)).padding(16.).spacing(0.).child(
                        rect()
                            .width(Size::fill())
                            .height(Size::fill())
                            .main_align(Alignment::space_between())
                            .child(
                                rect()
                                    .child(
                                        rect()
                                            .horizontal()
                                            .cross_align(Alignment::center())
                                            .spacing(4.)
                                            .font_size(13.)
                                            .font_weight(FontWeight::SEMI_BOLD)
                                            .child("Istanbul")
                                            .child(Element::from(StrokeIcon::new(icons::NAVIGATION, 10., 1.5))),
                                    )
                                    .child(rect().margin((2., 0., 0., 0.)).font_size(44.).font_weight(FontWeight::LIGHT).child("16\u{b0}")),
                            )
                            .child(
                                rect()
                                    .font_size(12.)
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .child(rect().margin((0., 0., 4., 0.)).child(Element::from(StrokeIcon::new(icons::CLOUD, 16., 1.5))))
                                    .child("Cloudy")
                                    .child(rect().opacity(0.6).child("H:19\u{b0} L:15\u{b0}")),
                            ),
                    ),
                ),
            )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
