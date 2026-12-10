//! `cargo run --example gallery`: the docs index of the web kit (liquidglass.onemorethink.dev/docs),
//! rebuilt natively: header, component list, live tiles with each component's hero demo, and an
//! "On this page" column. Only the components ported so far have tiles.

use freya::prelude::*;
use liquid_glass::*;

mod demos;

// The site's dark theme.
const PAGE: (u8, u8, u8) = (11, 11, 13);
const STAGE: (u8, u8, u8) = (23, 23, 26);
const FG: (u8, u8, u8) = (237, 237, 240);
const MUTED: (u8, u8, u8) = (148, 148, 156);
const LINE: (u8, u8, u8, u8) = (255, 255, 255, 16);

const COLUMN: f32 = 640.;
const GAP: f32 = 12.;
const HALF: f32 = (COLUMN - GAP) / 2.;

fn main() {
    let mut config = LaunchConfig::new().with_window(
        WindowConfig::new(app)
            .with_size(1400., 820.)
            .with_title("Liquid Glass · Freya")
            .with_background(PAGE),
    );
    // `GALLERY_STAGES=<file>`: where each frame's time goes (demos/stages.rs).
    if std::env::var_os("GALLERY_STAGES").is_some() {
        config = config.with_plugin(demos::stages::Stages::default());
    }
    launch(config)
}

fn app() -> impl IntoElement {
    // `GALLERY_FPS=1`: prints frames and the slowest frame of every second, to see what the page costs.
    use_hook(|| {
        if std::env::var_os("GALLERY_FPS").is_some() {
            let ticker = RenderingTicker::get();
            spawn(async move {
                let (mut last, mut worst, mut frames, mut window) =
                    (std::time::Instant::now(), 0f64, 0, std::time::Instant::now());
                loop {
                    ticker.tick().await;
                    let now = std::time::Instant::now();
                    worst = worst.max((now - last).as_secs_f64() * 1000.);
                    last = now;
                    frames += 1;
                    if (now - window).as_millis() >= 1000 {
                        let line = format!("{frames} fps, slowest frame {worst:.1} ms
");
                        eprint!("{line}");
                        if let Some(path) = std::env::var_os("GALLERY_FPS_FILE") {
                            use std::io::Write;
                            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                                let _ = f.write_all(line.as_bytes());
                            }
                        }
                        (worst, frames, window) = (0., 0, now);
                    }
                }
            });
        }
    });
    // The sweep's layer: once, at the root, over everything it may turn.
    SweepLayer::new().child(page())
}

fn page() -> Rect {
    rect()
        .expanded()
        .background(PAGE)
        .color(FG)
        .font_size(14.)
        .child(header())
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .height(Size::fill())
                .content(Content::flex())
                .child(sidebar())
                .child(
                    ScrollView::new()
                        .width(Size::flex(1.))
                        .height(Size::fill())
                        .child(rect().width(Size::fill()).center().padding((48., 0., 80., 0.)).child(intro())),
                )
                .child(toc()),
        )
}

// ---------------------------------------------------------------- Chrome

fn header() -> Rect {
    let nav = ["Docs", "Components", "Changelog", "For AI"].into_iter().enumerate().map(|(i, name)| {
        rect()
            .padding((6., 12.))
            .color(if i == 0 { FG } else { MUTED })
            .font_weight(if i == 0 { FontWeight::SEMI_BOLD } else { FontWeight::NORMAL })
            .font_size(13.)
            .child(name)
            .into()
    });
    rect()
        .horizontal()
        .width(Size::fill())
        .height(Size::px(56.))
        .padding((0., 168.))
        .cross_align(Alignment::center())
        .content(Content::flex())
        .border(Border::new().width(1.).fill(LINE).alignment(BorderAlignment::Inner))
        .child(
            rect()
                .horizontal()
                .width(Size::flex(1.))
                .font_size(19.)
                .child(rect().font_weight(FontWeight::LIGHT).child("Liquid"))
                .child(rect().font_weight(FontWeight::BOLD).child("Glass")),
        )
        .child(
            rect()
                .horizontal()
                .padding(4.)
                .corner_radius(999.)
                .border(Border::new().width(1.).fill(LINE).alignment(BorderAlignment::Inner))
                .children(nav.collect::<Vec<Element>>()),
        )
        .child(
            rect()
                .width(Size::flex(1.))
                .cross_align(Alignment::end())
                .color(MUTED)
                .child("Freya · native"),
        )
}

fn sidebar() -> Rect {
    let heading = |t: &'static str| rect().padding((18., 10., 8., 10.)).color(MUTED).font_size(12.).child(t);
    let item = |t: &'static str, on: bool| {
        rect()
            .width(Size::fill())
            .padding((7., 10.))
            .corner_radius(8.)
            .font_size(13.)
            .maybe(on, |r| r.background((255, 255, 255, 14)).font_weight(FontWeight::SEMI_BOLD))
            .color(if on { FG } else { MUTED })
            .child(t)
    };
    rect()
        .width(Size::px(240.))
        .height(Size::fill())
        .padding((20., 24., 20., 168. - 160.))
        .margin((0., 0., 0., 160.))
        .child(heading("Get started"))
        .child(item("Introduction", true))
        .child(item("Installation", false))
        .child(heading("Components"))
        .children(
            [
                "Button", "Action Button", "Tabs", "Badge", "Slide to Confirm", "Card", "Slider", "Switch",
                "Checkbox", "Select", "Button Group", "Dropdown Menu", "Popover", "Menu", "Search", "Input", "Dialog",
                "Accordion", "Toast", "Date Reel", "Sweep",
            ]
                .into_iter()
                .map(|t| item(t, false).into())
                .collect::<Vec<Element>>(),
        )
}

fn toc() -> Rect {
    let row = |t: &'static str, on: bool| {
        rect()
            .padding((5., 12.))
            .font_size(12.)
            .color(if on { FG } else { MUTED })
            .border(
                Border::new()
                    .width(BorderWidth { left: 1., top: 0., right: 0., bottom: 0. })
                    .fill(if on { (200, 200, 210, 255) } else { LINE }),
            )
            .child(t)
    };
    rect()
        .width(Size::px(330.))
        .padding((48., 160., 0., 0.))
        .child(rect().padding((0., 0., 10., 0.)).color(MUTED).font_size(12.).child("On this page"))
        .child(row("How it works", true))
        .child(row("The components", false))
        .child(row("What is native", false))
}

fn intro() -> Rect {
    rect()
        .width(Size::px(COLUMN))
        .spacing(GAP)
        .child(rect().color(MUTED).font_size(12.).child("Get started"))
        .child(
            rect()
                .font_size(34.)
                .font_weight(FontWeight::BOLD)
                .child("Introduction"),
        )
        .child(
            rect()
                .color(MUTED)
                .font_size(16.)
                .child("Glass components for Freya. Native Skia, no WebView: the glass bends real UI."),
        )
        .child(
            rect()
                .padding((8., 0., 20., 0.))
                .color((200, 200, 206))
                .font_size(15.)
                .child(
                    "Each one is drawn by an SkSL backdrop shader over what Freya has already painted, \
                     and moved by the same springs as the web kit.",
                ),
        )
        .children(tiles())
}

/// The docs' component list, in the site's order (`CATALOG`): name, signature, stage height, demo.
/// Each demo is the port of the docs' hero demo (`demos/`).
fn catalog() -> Vec<(&'static str, &'static str, f32, Demo)> {
    let list: [(&'static str, &'static str, f32, Demo); 21] = [
        ("Button", "Swells under the pointer, bends the page behind it.", 460., demos::button::demo),
        ("Action Button", "The arrow is a droplet: press it and it melts in for good.", 420., demos::action_button::demo),
        ("Tabs", "The selection travels as a lens that magnifies what it passes.", 420., demos::tabs::demo),
        ("Badge", "Text flows through the glass; the rim bends each letter.", 420., demos::badge::demo),
        ("Slide to Confirm", "Drag the glass thumb to the end to confirm.", 420., demos::slide::demo),
        ("Card", "Holds your content; its rim bends what slides behind.", 420., demos::card::demo),
        ("Slider", "The thumb opens into a wide lens that bends the track and stretches as it moves.", 420., demos::controls::slider),
        ("Switch", "The knob swells into clear glass as it crosses, then settles white.", 420., demos::controls::switch),
        ("Checkbox", "Always glass: the mark draws itself beneath a clear cap that swells when pressed.", 420., demos::controls::checkbox),
        ("Select", "The list and its button are one liquid: a neck stretches between them, thins and snaps.", 420., demos::select::demo),
        ("Button Group", "Several buttons, one body of glass.", 420., demos::button_group::demo),
        ("Dropdown Menu", "Actions pour out of the control that opens them, a whole button group included.", 420., demos::dropdown_menu::demo),
        ("Popover", "The button unfolds into a small surface, right where it is.", 420., demos::popover::demo),
        ("Menu", "The button's glass grows into a full menu, on whichever side the menu lies.", 420., demos::menu::demo),
        ("Search", "Looks in several layers at once; they bud off the field as droplets.", 520., demos::search::demo),
        ("Input", "A field whose clear button is a droplet of it: out while there is text, melted in when there is none.", 420., demos::input::demo),
        ("Dialog", "A pane of glass rises over the whole page, which dims and waits behind it.", 420., demos::dialog::demo),
        ("Accordion", "A glass pill expands into a card while the others make room.", 620., demos::accordion::demo),
        ("Toast", "News arrives out of the page: it leans in, and the toast comes up.", 420., demos::toast_basic::demo),
        ("Date Reel", "Flick a wheel of dates: it glides on and lands on an entry.", 460., demos::date_reel::demo),
        ("Sweep", "A wave of colour turns the whole page.", 460., demos::sweep::demo),
    ];
    // `GALLERY_ONLY=a..b`: only those tiles (to find what a tile costs).
    let only = std::env::var("GALLERY_ONLY").ok().and_then(|v| {
        let (a, b) = v.split_once("..")?;
        Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?))
    });
    match only {
        Some((a, b)) => list[a.min(list.len())..b.clamp(a, list.len())].to_vec(),
        None => list.to_vec(),
    }
}

type Demo = fn() -> Element;

/// Press first and full width, the rest two by two; an odd one out at the end runs full width too.
fn tiles() -> Vec<Element> {
    let mut items = catalog().into_iter();
    let mut rows: Vec<Element> = vec![];
    if let Some((title, line, stage, demo)) = items.next() {
        rows.push(tile(COLUMN, stage, title, line, demo()).into());
    }
    let rest: Vec<_> = items.collect();
    let mut i = 0;
    while i < rest.len() {
        if i + 1 < rest.len() {
            let (a, b) = (rest[i], rest[i + 1]);
            // Two side by side share the taller stage, so their names line up.
            let stage = a.2.max(b.2);
            rows.push(pair(tile(HALF, stage, a.0, a.1, (a.3)()), tile(HALF, stage, b.0, b.1, (b.3)())).into());
            i += 2;
        } else {
            let (title, line, stage, demo) = rest[i];
            rows.push(tile(COLUMN, stage, title, line, demo()).into());
            i += 1;
        }
    }
    rows
}

fn pair(a: Rect, b: Rect) -> Rect {
    rect().horizontal().spacing(GAP).child(a).child(b)
}

/// A live tile: the demo on a quiet stage, then its name, its one line and an arrow.
fn tile(width: f32, stage: f32, title: &'static str, line: &'static str, demo: Element) -> Rect {
    rect()
        .width(Size::px(width))
        .corner_radius(28.)
        .background(STAGE)
        .overflow(Overflow::Clip)
        .child(
            rect()
                .width(Size::fill())
                .height(Size::px(stage))
                .padding((40., 0., 0., 0.))
                .center()
                .child(demo),
        )
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                // One height for every tile, however many lines its description takes.
                .height(Size::px(112.))
                .padding((16., 24., 24., 24.))
                .cross_align(Alignment::end())
                .content(Content::flex())
                .child(
                    rect()
                        .width(Size::flex(1.))
                        .spacing(4.)
                        .child(rect().font_size(19.).font_weight(FontWeight::SEMI_BOLD).child(title))
                        .child(rect().color(MUTED).font_size(14.).child(line)),
                )
                .child(
                    rect()
                        .width(Size::px(36.))
                        .height(Size::px(36.))
                        .corner_radius(999.)
                        .center()
                        .background((255, 255, 255, 16))
                        .child("→"),
                ),
        )
}
