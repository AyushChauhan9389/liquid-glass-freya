//! glass-button-group-basic.tsx: the actions of a message. Some share a body of glass, some stand
//! apart. The glass is white unless a group brings its own colour, as the back button does. Back and
//! Snooze are icons until the pointer is on them: then their word comes in beside the icon
//! (`reveal`) and the bodies beside them make room. Archive and Report do the same here (the web
//! keeps their words open from a 440 px wide stage: the tile is narrower). Snooze stands apart in
//! clear glass: it bends the grid. The three dots stand apart and are a Menu.
//!
//! Not literal: the Menu's button is the menu's own clear glass (the web's is a white group body).

use freya::prelude::*;
use liquid_glass::*;

use super::{icons, menu::stage};

const INK: (u8, u8, u8) = (23, 23, 23);

fn icon(paths: &'static [&'static str], color: impl Into<Color>) -> Element {
    StrokeIcon::new(paths, 16., 1.5).color(color).into()
}

pub fn demo() -> Element {
    stage(
        288.,
        13,
        7,
        0.,
        // The outer group only spaces the bodies.
        rect()
            .horizontal()
            .cross_align(Alignment::center())
            .spacing(8.)
            // `className="bg-neutral-900 text-white"`
            .child(GlassButtonGroup::new([GroupItem::reveal(icon(icons::ARROW_LEFT_02, Color::WHITE), "Back")], |_: usize| {}).tinted(INK, Color::WHITE))
            .child(GlassButtonGroup::new(
                [GroupItem::reveal(icon(icons::ARCHIVE, INK), "Archive"), GroupItem::reveal(icon(icons::FLAG_02, INK), "Report")],
                |_: usize| {},
            ))
            .child(GlassButtonGroup::new([GroupItem::reveal(icon(icons::CLOCK_01, Color::WHITE), "Snooze")], |_: usize| {}).clear())
            .child(
                GlassMenu::new("More")
                    .icon(StrokeIcon::new(icons::ELLIPSIS, 16., 2.5))
                    .item(GlassMenuItem::new("Mark as read").icon(icon(icons::MAIL_OPEN, Color::WHITE)))
                    .item(GlassMenuItem::new("Add label").icon(icon(icons::TAG_01, Color::WHITE)))
                    .item(GlassMenuItem::new("Mute thread").icon(icon(icons::BELL_OFF, Color::WHITE)))
                    .separator()
                    // `text-red-400` on dark glass.
                    .item(GlassMenuItem::new("Delete").icon(icon(icons::DELETE_02, (255, 100, 103))).destructive()),
            ),
    )
    .into()
}
