// `cargo run --example slide`: GlassSlideToConfirm as the docs show it (the default, the compact
// `xl` one, the alarm with a bare track and `mirror`), and a slide that ends in a sweep, as the
// landing page's does: the page leans in as the thumb is pulled, the track draws in while the
// work runs, the check shows, and a ring opens from where the slide ended with the next page behind it.
//
// `SLIDE_LIGHT=1`: the light theme. `SLIDE_ONLY=default|compact|sweep|mirror`: that slide alone
// (the others are left out, for a headless renderer that draws glass slowly).

use std::time::Duration;

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

fn main() {
    let light = std::env::var_os("SLIDE_LIGHT").is_some();
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size(1100., 760.)
                .with_title("Slide to confirm · Freya")
                .with_background(if light { (255, 255, 255) } else { (10, 10, 10) }),
        ),
    )
}

/// The landing page's turn (src/site/landing-turn.ts): a ring from where the slide ended, the kit's
/// palette, edges that go sooner, the slide going in with the page, and a beat for the check.
fn landing() -> Sweep {
    Sweep { from: SweepFrom::Center, colors: None, edge: 30., tones: 0.15, linger: 0.3, sink: 1., beat: 380., ..SWEEP }
}

pub fn app() -> impl IntoElement {
    let light = std::env::var_os("SLIDE_LIGHT").is_some();
    let mut page = use_state(|| 0u32);
    let pull = use_hook(|| pull_page(SweepFrom::Center));
    let (bg, fg, muted) = if light {
        (Color::WHITE, Color::from_rgb(23, 23, 23), Color::from_rgb(82, 82, 82))
    } else {
        (Color::from_rgb(10, 10, 10), Color::WHITE, Color::from_rgb(161, 161, 161))
    };
    let wait = |ms: u64| async move {
        timer(Duration::from_millis(ms)).await;
        Ok::<(), String>(())
    };
    let turn = {
        let pull = pull.clone();
        move || {
            let pull = pull.clone();
            async move {
                // The page is given the time it takes to lean in, however soon the next page is there.
                let gather = Duration::from_secs_f64(SWEEP.gather / 1000.);
                if let Some(at) = pull.sweep_from() {
                    // (`under: None`: the slide is not kept in front of the wave, which crosses it as it crosses the page.)
                    let played = sweep_page(SweepOptions {
                        at: SweepAt { under: None, ..at },
                        colors: None,
                        tune: Some(landing()),
                        work: Work::For(gather),
                        change: Some(Box::new(move || page.set(page() + 1))),
                    });
                    if played {
                        timer(gather).await;
                        return Ok(());
                    }
                }
                // No sweep: the check shows for a beat, and the page turns.
                timer(Duration::from_millis(520)).await;
                page.set(page() + 1);
                Ok(())
            }
        }
    };
    let n = page();
    let page_bg = if n % 2 == 1 { Color::from_rgb(12, 20, 44) } else { bg };
    let snooze = rect()
        .width(Size::fill())
        .height(Size::px(96.))
        .corner_radius(999.)
        .background((255, 105, 0))
        .center()
        .color(Color::WHITE)
        .font_size(20.)
        .font_weight(FontWeight::SEMI_BOLD)
        .child("Snooze");
    let only = std::env::var("SLIDE_ONLY").ok();
    let show = |name: &str| only.as_deref().is_none_or(|o| o == name);
    let alarm_fill = if light { (Color::from_rgb(23, 23, 23), Color::WHITE) } else { (Color::WHITE, Color::from_rgb(23, 23, 23)) };

    SweepLayer::new().child(
        rect()
            .expanded()
            .background(page_bg)
            .color(fg)
            .padding(40.)
            .spacing(28.)
            .child(label().font_size(30.).font_weight(FontWeight::BOLD).text(if n % 2 == 1 { format!("The docs · page {n}") } else { format!("Slide to confirm · page {n}") }))
            .child(
                rect()
                    .horizontal()
                    .spacing(48.)
                    .child(
                        rect()
                            .spacing(36.)
                            .child(label().color(muted).font_size(13.).text("Default"))
                            .maybe_child(show("default").then(|| {
                                GlassSlideToConfirm::new("Slide to send $240", |_| {})
                                    .on_confirm_async(move || wait(1400))
                                    .pending_label("Sending")
                                    .success_label("Sent")
                                    .reset_after(2600)
                                    .width(360.)
                                    .light(light)
                                    .surface(page_bg)
                            }))
                            .child(label().color(muted).font_size(13.).text("Compact (xl)"))
                            .maybe_child(show("compact").then(|| {
                                GlassSlideToConfirm::new("Send", |_| {})
                                    .on_confirm_async(move || wait(1400))
                                    .size(GlassSlideSize::Xl)
                                    .pending_label("Sending")
                                    .success_label("Sent")
                                    .reset_after(2600)
                                    .width(256.)
                                    .light(light)
                                    .surface(page_bg)
                            }))
                            .child(label().color(muted).font_size(13.).text("Ends in a sweep (the landing page)"))
                            .maybe_child(show("sweep").then(|| {
                                GlassSlideToConfirm::new("Slide to open the docs", |_| {})
                                    .on_confirm_async(turn.clone())
                                    .pull(pull.clone())
                                    .size(GlassSlideSize::Lg)
                                    .width(340.)
                                    .light(light)
                                    .surface(page_bg)
                            })),
                    )
                    .child(
                        rect()
                            .width(Size::px(288.))
                            .spacing(12.)
                            .child(label().color(muted).font_size(13.).text("Mirror: time to wake up"))
                            .child(label().font_size(64.).font_weight(FontWeight::BOLD).text("16:59"))
                            .child(snooze)
                            .maybe_child(show("mirror").then(|| {
                                GlassSlideToConfirm::new("Slide to stop", |_| {})
                                    .size(GlassSlideSize::Xl)
                                    .fill(false)
                                    .mirror(true)
                                    .icon_with(|ink| rect().width(Size::px(28.)).height(Size::px(28.)).corner_radius(6.).background(ink).into())
                                    .fill_color(alarm_fill.0)
                                    .fill_text(alarm_fill.1)
                                    .success_label("Stopped")
                                    .reset_after(2600)
                                    .width(288.)
                                    .light(light)
                                    .surface(page_bg)
                            })),
                    ),
            ),
    )
}
