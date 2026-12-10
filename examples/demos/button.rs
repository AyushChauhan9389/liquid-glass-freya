//! glass-button-clear.tsx: clear glass bends whatever sits behind it: here, only a fine grid centred
//! on the glass, on the page's own colour. Watch its lines bend at the rim.

use freya::prelude::*;
use liquid_glass::*;

use super::{icons, menu::stage};

pub fn demo() -> Element {
    // `<GlassButton size="xl" tint={0} icon={<PlayIcon />} iconPosition="start">Play</GlassButton>`
    stage(
        288.,
        13,
        7,
        0.,
        GlassButton::new().size(GlassButtonSize::Xl).tint(0.).icon(StrokeIcon::new(icons::PLAY, 20., 1.5), 0).icon_start().label("Play"),
    )
    .into()
}
