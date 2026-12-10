//! `cargo run --example controls`: the docs demos of Range Slider, Switch and Checkbox
//! (src/docs/demos/range-slider*.tsx, switch*.tsx, checkbox*.tsx), on a dark page.
use freya::prelude::*;
use liquid_glass::controls::{
    Checkbox,
    CheckboxShape,
    IconName,
    RangeSlider,
    Switch,
};

const PAGE: (u8, u8, u8) = (11, 11, 13);
const TILE: (u8, u8, u8) = (23, 23, 26);

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(1000., 600.).with_background(PAGE)))
}

fn tile(width: f32, height: f32, content: impl IntoElement) -> Rect {
    rect()
        .width(Size::px(width))
        .height(Size::px(height))
        .corner_radius(16.)
        .background(TILE)
        .center()
        .padding(24.)
        .child(content)
}

pub fn app() -> impl IntoElement {
    let mut brightness = use_state(|| 40f64);
    let mut on = use_state(|| true);
    let mut remember = use_state(|| true);
    let surface = Color::from_rgb(TILE.0, TILE.1, TILE.2);

    // range-slider.tsx
    let slider = rect().width(Size::px(384.)).child(
        RangeSlider::new()
            .label("Brightness")
            .value(brightness())
            .on_change(move |v| brightness.set(v))
            .start_icon(IconName::Moon)
            .end_icon(IconName::Sun)
            .surface(surface),
    );
    // range-slider-colors.tsx
    let slider_colors = rect()
        .width(Size::px(384.))
        .spacing(32.)
        .child(RangeSlider::new().label("Blue").value(30.).surface(surface))
        .child(RangeSlider::new().label("Green").color((0x34, 0xc7, 0x59)).value(45.).surface(surface))
        .child(RangeSlider::new().label("Orange").color((0xff, 0x95, 0x00)).value(60.).surface(surface))
        .child(RangeSlider::new().label("Pink").color((0xff, 0x2d, 0x55)).value(75.).surface(surface));
    // switch.tsx
    let switch = Switch::new()
        .label("Notifications")
        .description("Banners and sounds")
        .checked(on())
        .on_change(move |v| on.set(v))
        .surface(surface);
    // switch-colors.tsx
    let switch_colors = rect()
        .spacing(20.)
        .child(Switch::new().label("Blue").checked(true).surface(surface))
        .child(Switch::new().label("Green").color((0x34, 0xc7, 0x59)).checked(true).surface(surface))
        .child(Switch::new().label("Orange").color((0xff, 0x95, 0x00)).checked(true).surface(surface))
        .child(Switch::new().label("Pink").color((0xff, 0x2d, 0x55)).checked(true).surface(surface));
    // checkbox.tsx
    let checkbox = rect()
        .spacing(16.)
        .child(
            Checkbox::new()
                .label("Remember this device")
                .checked(remember())
                .on_change(move |v| remember.set(v))
                .surface(surface),
        )
        .child(Checkbox::new().label("Circle").shape(CheckboxShape::Circle).checked(false).surface(surface));
    // checkbox-colors.tsx
    let checkbox_colors = rect()
        .spacing(20.)
        .child(Checkbox::new().label("Blue").surface(surface))
        .child(Checkbox::new().label("Green").color((0x34, 0xc7, 0x59)).surface(surface))
        .child(Checkbox::new().label("Orange").color((0xff, 0x95, 0x00)).surface(surface))
        .child(Checkbox::new().label("Pink").color((0xff, 0x2d, 0x55)).surface(surface));

    rect()
        .expanded()
        .background(PAGE)
        .padding(20.)
        .spacing(20.)
        .child(
            rect()
                .horizontal()
                .spacing(20.)
                .child(tile(440., 150., slider))
                .child(tile(250., 150., switch))
                .child(tile(230., 150., checkbox)),
        )
        .child(
            rect()
                .horizontal()
                .spacing(20.)
                .child(tile(440., 370., slider_colors))
                .child(tile(250., 370., switch_colors))
                .child(tile(230., 370., checkbox_colors)),
        )
}
