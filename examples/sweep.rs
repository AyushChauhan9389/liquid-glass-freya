//! `cargo run --example sweep`: a page that turns behind the Distortion Waves ring. Press
//! "Upgrade": the page leans in towards the button while the work runs (1400 ms), then a ring of
//! blue opens from it and the next page is there behind it.
//!
//! `SWEEP_AUTO=1` presses it by itself 2 s after the window opens (and again every 9 s).
//! `SWEEP_SHOTS=<dir>` also writes the window's own frames there as PNGs at set times (ms from
//! the start), to look at the sweep frame by frame without a screen recorder.

use std::time::{
    Duration,
    Instant,
};

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

const BLUE: [&str; 4] = ["#0b3fb8", "#0a6cff", "#5aa9ff", "#d6e9ff"];

fn main() {
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size(1100., 720.)
                .with_title("Sweep · Freya")
                .with_background((245, 245, 247)),
        ),
    )
}

fn app() -> impl IntoElement {
    let mut page = use_state(|| 0u32);
    let area = use_state(Area::default);
    let go = move || {
        sweep_page(SweepOptions {
            at: sweep_from(area(), SweepFrom::Center),
            colors: Some(BLUE.map(|h| Color::from_hex(h).expect("hex"))),
            tune: None,
            work: Work::For(Duration::from_millis(1400)),
            change: Some(Box::new(move || page.set(page() + 1))),
        })
    };
    use_hook(move || {
        if std::env::var_os("SWEEP_AUTO").is_some() {
            spawn(async move {
                timer(Duration::from_secs(2)).await;
                loop {
                    go();
                    timer(Duration::from_secs(9)).await;
                }
            });
        }
        // `SWEEP_FPS=1`: prints the slowest frame of every 250 ms, to see what a sweep costs.
        if std::env::var_os("SWEEP_FPS").is_some() {
            let ticker = RenderingTicker::get();
            spawn(async move {
                let start = Instant::now();
                let (mut last, mut worst, mut frames, mut window) = (Instant::now(), 0f64, 0, Instant::now());
                loop {
                    ticker.tick().await;
                    let now = Instant::now();
                    worst = worst.max((now - last).as_secs_f64() * 1000.);
                    last = now;
                    frames += 1;
                    if (now - window).as_millis() >= 250 {
                        println!("{:>6} ms: {frames} frames, slowest {worst:.1} ms", start.elapsed().as_millis());
                        (worst, frames, window) = (0., 0, now);
                    }
                    Platform::get().current_window().send(UserEvent::RequestRedraw);
                }
            });
        }
        if let Some(dir) = std::env::var_os("SWEEP_SHOTS") {
            spawn(async move {
                let start = Instant::now();
                // `SWEEP_SHOTS_AT=ms,ms,…` picks the times.
                let times: Vec<u64> = std::env::var("SWEEP_SHOTS_AT")
                    .ok()
                    .map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())
                    .unwrap_or_else(|| vec![1500, 2600, 3300, 3800, 4150, 4400, 4700, 5000, 5400, 5900, 6600, 7600, 9000]);
                for ms in times {
                    let left = Duration::from_millis(ms).saturating_sub(start.elapsed());
                    timer(left).await;
                    let at = start.elapsed().as_millis();
                    let png = Platform::get()
                        .current_window()
                        .post_render_callback(|surface| {
                            let image = surface.image_snapshot();
                            skia_safe::png_encoder::encode_image(surface.direct_context().as_mut(), &image, &Default::default())
                                .map(|d| d.as_bytes().to_vec())
                        })
                        .await;
                    if let Ok(Some(png)) = png {
                        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("f_{ms}_{at}.png")), png);
                    }
                }
            });
        }
    });

    let n = page();
    let dark = n % 2 == 1;
    let (bg, fg, card) = if dark {
        (Color::from_rgb(14, 18, 32), Color::from_rgb(236, 240, 255), Color::from_rgb(30, 38, 64))
    } else {
        (Color::from_rgb(245, 245, 247), Color::from_rgb(20, 20, 24), Color::WHITE)
    };
    let title = if dark { format!("Welcome to Pro · page {n}") } else { format!("Choose a plan · page {n}") };
    let swatches = [(255, 92, 92), (255, 196, 61), (72, 199, 116), (64, 156, 255), (166, 99, 255)];

    SweepLayer::new().child(
        rect()
            .expanded()
            .background(bg)
            .color(fg)
            .padding(48.)
            .spacing(28.)
            .child(label().font_size(40.).font_weight(FontWeight::BOLD).text(title))
            .child(
                label()
                    .font_size(17.)
                    .text("The page leans in while the work runs, then turns behind a ring of colour."),
            )
            .child(
                rect().horizontal().spacing(16.).children(swatches.iter().enumerate().map(|(i, &(r, g, b))| {
                    let (r, g, b) = if dark { (b, r, g) } else { (r, g, b) };
                    rect()
                        .width(Size::px(170.))
                        .height(Size::px(150.))
                        .corner_radius(18.)
                        .background(card)
                        .padding(14.)
                        .spacing(10.)
                        .child(rect().width(Size::fill()).height(Size::px(70.)).corner_radius(12.).background((r, g, b)))
                        .child(label().font_size(15.).text(format!("Card {}", i + 1)))
                })),
            )
            .child(
                rect().width(Size::fill()).center().padding((40., 0.)).child(
                    rect()
                        .on_sized(move |e: Event<SizedEventData>| {
                            let mut area = area;
                            area.set(e.area);
                            follow_keep(e.area);
                        })
                        .on_press(move |_| {
                            if !sweep_playing() {
                                go();
                            }
                        })
                        .padding((14., 34.))
                        .corner_radius(999.)
                        .background((10, 108, 255))
                        .color(Color::WHITE)
                        .child(label().font_size(17.).font_weight(FontWeight::SEMI_BOLD).text("Upgrade")),
                ),
            )
            .child(
                label()
                    .font_size(14.)
                    .text("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Integer posuere erat a ante venenatis dapibus posuere velit aliquet. Cras mattis consectetur purus sit amet fermentum."),
            ),
    )
}
