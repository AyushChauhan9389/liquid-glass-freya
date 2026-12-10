//! glass-date-reel-basic.tsx: flick a reel: it glides on and lands on an entry. Drag the year past
//! its end and it stretches back. The buttons set the value through the controller and the reels
//! turn to it, one after another; the orange and the purple are tinted glass, the middle one clear.

use freya::prelude::*;
use liquid_glass::*;

fn iso(d: LocalTime) -> String {
    format!("{:04}-{:02}-{:02}T{:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute)
}

/// `days` from today, at nine.
fn at(days: i64) -> String {
    iso(LocalTime { hour: 9, minute: 0, ..LocalTime::now().plus_days(days) })
}

fn next_monday() -> i64 {
    match (8 - LocalTime::now().weekday() as i64) % 7 {
        0 => 7,
        n => n,
    }
}

/// `toLocaleString('en', { weekday: 'long', month: 'long', day: 'numeric', hour: 'numeric', minute: '2-digit' })`.
fn spoken(value: &str) -> Option<String> {
    const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let (date, time) = value.split_once('T')?;
    let n: Vec<u32> = date.split('-').chain(time.split(':')).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let d = LocalTime { year: n[0] as i32, month: n[1], day: n[2], hour: n[3], minute: n[4] };
    let h = if d.hour % 12 == 0 { 12 } else { d.hour % 12 };
    let period = if d.hour < 12 { "AM" } else { "PM" };
    Some(format!("{}, {} {} at {h}:{:02} {period}", DAYS[d.weekday() as usize], MONTHS[d.month as usize - 1], d.day, d.minute))
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let send = use_hook(DateReelController::new);
        let mut value = use_state(|| None::<String>);
        let (a, b, c) = (send.clone(), send.clone(), send.clone());
        // `flex h-[26rem] w-full max-w-xl flex-col items-center justify-center gap-5`
        rect()
            .width(Size::fill())
            .max_width(Size::px(576.))
            .height(Size::px(416.))
            .center()
            .spacing(20.)
            .color(Color::WHITE)
            .child(
                GlassDateReel::new()
                    .a11y_label("Send at")
                    .controller(send.clone())
                    .default_value(at(1))
                    .minute_step(5)
                    .on_value_change(move |v: Option<String>| value.set(v)),
            )
            // `flex flex-wrap justify-center gap-2`, each `size="sm"`.
            .child(
                rect()
                    .horizontal()
                    .spacing(8.)
                    .child(
                        GlassButton::new()
                            .size(GlassButtonSize::Sm)
                            .tinted((255, 105, 0))
                            .color(Color::WHITE)
                            .on_press(move |_| {
                                let hour = (LocalTime::now().hour + 1).min(23);
                                a.set_value(Some(format!("{}{hour:02}:00", &at(0)[..11])));
                            })
                            .child("In an hour"),
                    )
                    .child(
                        GlassButton::new()
                            .size(GlassButtonSize::Sm)
                            .on_press(move |_| {
                                b.set_value(Some(at(1)));
                            })
                            .child("Tomorrow, 9:00"),
                    )
                    .child(
                        GlassButton::new()
                            .size(GlassButtonSize::Sm)
                            .tinted((152, 16, 250))
                            .color(Color::WHITE)
                            .on_press(move |_| {
                                c.set_value(Some(at(next_monday())));
                            })
                            .child("Monday, 9:00"),
                    ),
            )
            // `h-5 text-sm tabular-nums dark:text-neutral-400`
            .child(
                rect()
                    .height(Size::px(20.))
                    .font_size(14.)
                    .font_feature(FontFeature::TABULAR_NUMBERS)
                    .color((163, 163, 163))
                    .child(value.read().as_deref().and_then(spoken).unwrap_or_default()),
            )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
