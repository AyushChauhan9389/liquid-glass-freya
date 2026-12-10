//! `cargo run --example gallery`: the docs index of the web kit (liquidglass.onemorethink.dev/docs),
//! rebuilt natively: header, component list, live tiles with each component's hero demo, and an
//! "On this page" column. Only the components ported so far have tiles.

use freya::{
    animation::*,
    prelude::*,
};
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
    launch(
        LaunchConfig::new().with_window(
            WindowConfig::new(app)
                .with_size(1400., 820.)
                .with_title("Liquid Glass · Freya")
                .with_background(PAGE),
        ),
    )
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
                "Checkbox", "Select", "Button Group", "Dropdown Menu", "Popover", "Menu", "Input", "Dialog",
                "Accordion", "Date Reel",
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
/// A demo from `demos/` is the exact port of the docs' hero demo; the rest are stand-ins until
/// their component lands.
fn catalog() -> Vec<(&'static str, &'static str, f32, Demo)> {
    // (An array with its type written out, so the plain functions and the closures coerce alike.)
    let list: [(&'static str, &'static str, f32, Demo); 18] = [
        ("Button", "Swells under the pointer, bends the page behind it.", 460., button_demo),
        ("Action Button", "The arrow is a droplet: press it and it melts in for good.", 420., || ActionDemo.into_element()),
        ("Tabs", "The selection travels as a lens that magnifies what it passes.", 420., demos::tabs::demo),
        ("Badge", "Text flows through the glass; the rim bends each letter.", 420., badge_demo),
        ("Slide to Confirm", "Drag the glass thumb to the end to confirm.", 420., || SlideDemo.into_element()),
        ("Card", "Holds your content; its rim bends what slides behind.", 420., || CardDemo.into_element()),
        ("Slider", "The thumb opens into a wide lens that bends the track and stretches as it moves.", 420., || SliderDemo.into_element()),
        ("Switch", "The knob swells into clear glass as it crosses, then settles white.", 420., || SwitchDemo.into_element()),
        ("Checkbox", "Always glass: the mark draws itself beneath a clear cap that swells when pressed.", 420., || CheckboxDemo.into_element()),
        ("Select", "The list and its button are one liquid: a neck stretches between them, thins and snaps.", 420., demos::select::demo),
        ("Button Group", "Several buttons, one body of glass.", 420., || GroupDemo.into_element()),
        ("Dropdown Menu", "Actions pour out of the control that opens them, a whole button group included.", 420., demos::dropdown_menu::demo),
        ("Popover", "The button unfolds into a small surface, right where it is.", 420., demos::popover::demo),
        ("Menu", "The button's glass grows into a full menu, on whichever side the menu lies.", 420., demos::menu::demo),
        ("Input", "A field whose clear button is a droplet of it: out while there is text, melted in when there is none.", 420., demos::input::demo),
        ("Dialog", "A pane of glass rises over the whole page, which dims and waits behind it.", 420., demos::dialog::demo),
        ("Accordion", "A glass pill expands into a card while the others make room.", 620., demos::accordion::demo),
        ("Date Reel", "Flick a wheel of dates: it glides on and lands on an entry.", 460., || GlassDateReel::new().into_element()),
    ];
    list.to_vec()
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

// ---------------------------------------------------------------- Demos

/// Press: clear glass over a fine grid that fades out from the middle; watch its lines bend.
fn button_demo() -> Element {
    const COLS: usize = 13;
    const ROWS: usize = 7;
    let cells = (0..COLS * ROWS).map(|i| {
        let (c, r) = ((i % COLS) as f32, (i / COLS) as f32);
        let d = (((c - 6.) / 6.5).powi(2) + ((r - 3.) / 3.5).powi(2)).sqrt();
        let a = (((1. - d) / 0.45).clamp(0., 1.) * 26.) as u8;
        rect()
            .position(Position::new_absolute().left(c * 40.).top(r * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .child(rect().width(Size::fill()).height(Size::px(1.)).background((255, 255, 255, a)))
            .child(
                rect()
                    .position(Position::new_absolute())
                    .width(Size::px(1.))
                    .height(Size::px(40.))
                    .background((255, 255, 255, a)),
            )
            .into()
    });
    rect()
        .width(Size::px(COLUMN))
        .height(Size::px(288.))
        .center()
        .child(
            rect()
                .position(Position::new_absolute().left((COLUMN - 520.) / 2.).top((288. - 280.) / 2.))
                .children(cells.collect::<Vec<Element>>()),
        )
        .child(
            GlassButton::new()
                .large()
                .child(rect().color(FG).font_size(15.).child("▷"))
                .child(rect().color(FG).child("Play")),
        )
        .into()
}

#[derive(PartialEq)]
struct CardDemo;

impl Component for CardDemo {
    fn render(&self) -> impl IntoElement {
        const COLOURS: [(u8, u8, u8); 6] =
            [(10, 132, 255), (255, 107, 61), (48, 209, 88), (255, 55, 95), (255, 214, 10), (191, 90, 242)];
        const PILL: f32 = 96. + 12.;
        const HALF_ROW: f32 = PILL * 12.;
        // Two rows of colour slide behind the card, one each way (40 s and 48 s per lap, as on the site).
        let lap = |secs: u64| {
            use_animation(move |conf| {
                conf.on_creation(OnCreation::Run);
                conf.on_finish(OnFinish::restart());
                AnimNum::new(0., 1.).time(secs * 1000).function(Function::Linear).ease(Ease::InOut)
            })
            .get()
            .value()
        };
        let (a, b) = (lap(40), lap(48));

        let row = |shift: usize, x: f32, top: f32| {
            rect()
                .position(Position::new_absolute().left(x).top(top))
                .horizontal()
                .spacing(12.)
                .children(
                    (0..24)
                        .map(|i| {
                            rect()
                                .width(Size::px(96.))
                                .height(Size::px(48.))
                                .corner_radius(999.)
                                .background(COLOURS[(i + shift) % 6])
                                .into()
                        })
                        .collect::<Vec<Element>>(),
                )
        };

        let card = Glass {
            radius: 26.,
            frost: 12.,
            tint: Color::from_rgb(30, 30, 34),
            tint_amount: 0.30,
            saturation: 1.3,
            ..Glass::frosted()
        };

        rect()
            .width(Size::px(HALF))
            .height(Size::px(300.))
            .center()
            .child(row(0, -a * HALF_ROW, 150. - 54.))
            .child(row(3, -HALF_ROW + b * HALF_ROW, 150. + 6.))
            .child(
                card.wrap(
                    rect()
                        // Freya paints by tree depth: the pills are a level deeper than this
                        // rect, so without a lift they would be drawn over the glass.
                        .layer(2)
                        .width(Size::px(176.))
                        .height(Size::px(176.))
                        .padding(16.)
                        .corner_radius(26.)
                        .main_align(Alignment::space_between())
                        .child(
                            rect()
                                .child(rect().font_size(13.).font_weight(FontWeight::SEMI_BOLD).child("Istanbul ➤"))
                                .child(rect().font_size(44.).font_weight(FontWeight::LIGHT).child("16°")),
                        )
                        .child(
                            rect()
                                .font_size(12.)
                                .font_weight(FontWeight::SEMI_BOLD)
                                .child("☁")
                                .child("Cloudy")
                                .child("H:19° L:15°"),
                        ),
                ),
            )
    }
}

#[derive(PartialEq)]
struct SliderDemo;

impl Component for SliderDemo {
    fn render(&self) -> impl IntoElement {
        let mut brightness = use_state(|| 40f64);
        rect()
            .width(Size::px(270.))
            .spacing(4.)
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .content(Content::flex())
                    .child(rect().width(Size::flex(1.)).font_size(13.).font_weight(FontWeight::SEMI_BOLD).child("Brightness"))
                    .child(rect().color(MUTED).font_size(13.).child(format!("{:.0}", brightness()))),
            )
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::center())
                    .spacing(10.)
                    .child(rect().color(MUTED).child("☾"))
                    .child(GlassSlider::new(move |v| brightness.set(v)).value(brightness()).width(220.))
                    .child(rect().color(MUTED).child("☀")),
            )
    }
}

#[derive(PartialEq)]
struct SwitchDemo;

impl Component for SwitchDemo {
    fn render(&self) -> impl IntoElement {
        let on = use_state(|| true);
        rect()
            .horizontal()
            .cross_align(Alignment::center())
            .spacing(12.)
            .child(GlassSwitch::new(on))
            .child(
                rect()
                    .spacing(2.)
                    .child(rect().font_weight(FontWeight::SEMI_BOLD).child("Notifications"))
                    .child(rect().color(MUTED).font_size(12.).child("Banners and sounds")),
            )
    }
}

/// The faint grid the site puts behind clear glass, so there is something to bend.
fn grid(width: f32, height: f32) -> Rect {
    let lines = (0..=(width / 40.) as usize)
        .map(|i| rect().position(Position::new_absolute().left(i as f32 * 40.)).width(Size::px(1.)).height(Size::px(height)).background((255, 255, 255, 14)).into())
        .chain((0..=(height / 40.) as usize).map(|i| {
            rect().position(Position::new_absolute().top(i as f32 * 40.)).width(Size::px(width)).height(Size::px(1.)).background((255, 255, 255, 14)).into()
        }));
    rect().position(Position::new_absolute()).width(Size::px(width)).height(Size::px(height)).children(lines.collect::<Vec<Element>>())
}

/// A demo centred over the grid.
fn on_grid(demo: impl IntoElement) -> Rect {
    rect().width(Size::px(HALF)).height(Size::px(200.)).child(grid(HALF, 200.)).child(rect().layer(2).expanded().center().child(demo))
}

#[derive(PartialEq)]
struct ActionDemo;

impl Component for ActionDemo {
    fn render(&self) -> impl IntoElement {
        // "Start over" puts a fresh button up.
        let mut round = use_state(|| 0u32);
        rect()
            .center()
            .spacing(18.)
            .spacing(24.)
            .child(
                GlassActionButton::new("Deploy to production", || async {
                    freya_core::io::timer::timer(std::time::Duration::from_millis(1400)).await;
                    Ok(())
                })
                .reset_key(round() as u64)
                .size(ActionSize::Lg)
                .tinted((10, 108, 255))
                .color(Color::WHITE)
                .pending_label("Deploying")
                .success_label("Deployed")
                .sweep(ActionSweep {
                    // The wave in blue: deep, vivid, light and pale.
                    from: Some(SweepFrom::Center),
                    colors: Some([
                        Color::from_rgb(11, 63, 184),
                        Color::from_rgb(10, 108, 255),
                        Color::from_rgb(90, 169, 255),
                        Color::from_rgb(214, 233, 255),
                    ]),
                    ..ActionSweep::new()
                }),
            )
            .child(
                rect()
                    .horizontal()
                    .spacing(6.)
                    .cross_align(Alignment::center())
                    .color(MUTED)
                    .font_size(14.)
                    .cursor(CursorIcon::Pointer)
                    .on_press(move |_| *round.write() += 1)
                    .child("↻")
                    .child("Start over"),
            )
    }
}

fn badge_demo() -> Element {
    rect()
        .center()
        .spacing(16.)
        .child(
            rect()
                .horizontal()
                .spacing(10.)
                .child(GlassBadge::new("New"))
                .child(GlassBadge::new("Beta").color((10, 132, 255)))
                .child(GlassBadge::new("Live").color((48, 209, 88))),
        )
        .child(rect().color(MUTED).font_size(13.).child("Sliders, switches and checkboxes, now in liquid glass."))
        .into()
}

#[derive(PartialEq)]
struct SlideDemo;

impl Component for SlideDemo {
    fn render(&self) -> impl IntoElement {
        let mut round = use_state(|| 0u32);
        rect()
            .center()
            .spacing(14.)
            .child(rect().color(MUTED).child("Time to wake up"))
            .child(rect().font_size(56.).font_weight(FontWeight::BOLD).child("16:59"))
            .child(GlassSlideToConfirm::new("Slide to stop", |_| {}).done_label("Stopped ✓").key(round()))
            .child(rect().color(MUTED).font_size(13.).on_press(move |_| *round.write() += 1).child("↻ Reset"))
    }
}

#[derive(PartialEq)]
struct CheckboxDemo;

impl Component for CheckboxDemo {
    fn render(&self) -> impl IntoElement {
        let remember = use_state(|| true);
        let circle = use_state(|| false);
        rect()
            .spacing(16.)
            .child(GlassCheckbox::new(remember, "Remember this device"))
            .child(GlassCheckbox::new(circle, "Circle").circle())
    }
}

#[derive(PartialEq)]
struct GroupDemo;

impl Component for GroupDemo {
    fn render(&self) -> impl IntoElement {
        let mut last = use_state(|| "Nothing pressed".to_string());
        const ITEMS: [&str; 4] = ["Back", "Archive", "Flag", "More"];
        on_grid(
            rect()
                .center()
                .spacing(16.)
                .child(GlassButtonGroup::new(ITEMS, move |i: usize| last.set(format!("{} pressed", ITEMS[i]))))
                .child(rect().color(MUTED).font_size(13.).child(last.read().clone())),
        )
    }
}

