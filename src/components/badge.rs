//! Flow.

use freya::{
    animation::*,
    prelude::*,
};

use crate::engine::{Glass};
use super::shared::key_of;

/// One-word badge: its text flows through a pill of colour, under glass whose rim bends each letter.
#[derive(Clone, PartialEq)]
pub struct GlassBadge {
    text: String,
    color: Color,
    width: f32,
    key: DiffKey,
}

impl GlassBadge {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), color: Color::from_rgb(255, 69, 58), width: 76., key: DiffKey::None }
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = color.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl KeyExt for GlassBadge {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for GlassBadge {
    fn render(&self) -> impl IntoElement {
        const H: f32 = 24.;
        // shortcut: one word is taken as 9 px a letter, measure the text when a font other than the default is used.
        let word = self.text.chars().count() as f32 * 9. + 18.;
        let flow = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);
            conf.on_finish(OnFinish::restart());
            AnimNum::new(0., 1.).time(6000).function(Function::Linear).ease(Ease::InOut)
        })
        .get()
        .value();

        let words = (0..6).map(|_| rect().width(Size::px(word)).child(self.text.clone()).into());
        let cap = Glass { radius: 999., bevel: 8., refract: 9., frost: 0., tint_amount: 0.04, shadow: 0.2, ..Glass::default() };

        rect()
            .width(Size::px(self.width))
            .height(Size::px(H))
            .corner_radius(999.)
            .background(self.color)
            .overflow(Overflow::Clip)
            .child(
                rect()
                    .position(Position::new_absolute().left(-flow * word).top(3.))
                    .horizontal()
                    .color(Color::WHITE)
                    .font_size(12.)
                    .font_weight(FontWeight::BOLD)
                    .children(words.collect::<Vec<Element>>()),
            )
            // Above the words (they are a level deeper), so the rim bends them.
            .child(cap.wrap(rect().layer(3).position(Position::new_absolute()).width(Size::px(self.width)).height(Size::px(H))))
    }

    fn render_key(&self) -> DiffKey {
        key_of(&self.key, self)
    }
}
