//! range-slider.tsx, switch.tsx, checkbox.tsx: the three controls' hero demos.
//! (`Switch` and `Checkbox` clash with Freya's prelude: taken from `liquid_glass::controls` by name.)

use freya::prelude::*;
use liquid_glass::controls::{Checkbox, CheckboxShape, IconName, RangeSlider, Switch};

/// The tile's stage, the controls' `surface`.
const STAGE: (u8, u8, u8) = (23, 23, 26);

#[derive(PartialEq)]
struct Slider;

impl Component for Slider {
    fn render(&self) -> impl IntoElement {
        let mut brightness = use_state(|| 40f64);
        // `w-full max-w-sm`, in the stage's `px-6`.
        rect().width(Size::fill()).padding((0., 24.)).center().child(
            rect().width(Size::fill()).max_width(Size::px(384.)).child(
                RangeSlider::new()
                    .label("Brightness")
                    .value(brightness())
                    .on_change(move |v| brightness.set(v))
                    .start_icon(IconName::Moon)
                    .end_icon(IconName::Sun)
                    .surface(Color::from_rgb(STAGE.0, STAGE.1, STAGE.2)),
            ),
        )
    }
}

#[derive(PartialEq)]
struct Toggle;

impl Component for Toggle {
    fn render(&self) -> impl IntoElement {
        let mut on = use_state(|| true);
        Switch::new()
            .label("Notifications")
            .description("Banners and sounds")
            .checked(on())
            .on_change(move |v| on.set(v))
            .surface(Color::from_rgb(STAGE.0, STAGE.1, STAGE.2))
    }
}

#[derive(PartialEq)]
struct Checks;

impl Component for Checks {
    fn render(&self) -> impl IntoElement {
        let mut remember = use_state(|| true);
        let surface = Color::from_rgb(STAGE.0, STAGE.1, STAGE.2);
        // `flex flex-col gap-4`
        rect()
            .spacing(16.)
            .cross_align(Alignment::Start)
            .child(Checkbox::new().label("Remember this device").checked(remember()).on_change(move |v| remember.set(v)).surface(surface))
            .child(Checkbox::new().label("Circle").shape(CheckboxShape::Circle).checked(false).surface(surface))
    }
}

pub fn slider() -> Element {
    Slider.into_element()
}

pub fn switch() -> Element {
    Toggle.into_element()
}

pub fn checkbox() -> Element {
    Checks.into_element()
}
