//! glass-toast-types.tsx: each type brings its own icon. `promise` shows one toast that loads, then
//! turns into the result in place: saved the first time, failed the second, with a way to retry.
//! The stack stands at the bottom of the window, at its end.
use std::{cell::Cell, rc::Rc, time::Duration};

use freya::prelude::*;
use liquid_glass::*;

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The docs' stage: `relative isolate flex h-[22rem] w-full max-w-xl items-center justify-center`,
/// with the Press demo's fine grid behind it, centred (40 px cells, each drawing its own top and
/// left line, `bg-white/10`).
fn stage(demo: impl IntoElement) -> Rect {
    const COLS: usize = 13;
    const ROWS: usize = 7;
    let cells = (0..COLS * ROWS).map(|i| {
        let (col, row) = (i % COLS, i / COLS);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, COLS, ROWS))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    let grid = rect().width(Size::px(COLS as f32 * 40.)).height(Size::px(ROWS as f32 * 40.)).children(cells.collect::<Vec<Element>>());
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(352.))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(demo))
}

thread_local! {
    static UPLOADS: Cell<u32> = const { Cell::new(0) };
}

/// An upload that takes two seconds, and fails every second time.
async fn upload() -> Result<(), &'static str> {
    let n = UPLOADS.with(|u| {
        u.set(u.get() + 1);
        u.get()
    });
    freya_core::io::timer::timer(Duration::from_secs(2)).await;
    if n % 2 == 1 { Ok(()) } else { Err("Network error") }
}

fn send(toaster: Toaster) {
    let again = toaster.clone();
    toaster.promise(
        upload(),
        "Uploading photos\u{2026}",
        Some(ToastOptions::new("Photos uploaded").description("12 photos added to Summer trip")),
        Some(ToastOptions::new("Upload failed").description("Check your connection and try again.").action("Retry", move || send(again.clone()))),
    );
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let toaster = use_hook(Toaster::new);
        use_drop({
            let toaster = toaster.clone();
            move || toaster.dismiss(None)
        });
        let button = |label: &str, f: Rc<dyn Fn()>| GlassButton::new().label(label).on_press(move |_| f());
        let t = toaster.clone();
        let row1 = rect()
            .horizontal()
            .spacing(12.)
            .child(button("Success", Rc::new({ let t = t.clone(); move || { t.success("Changes saved"); } })))
            .child(button("Info", Rc::new({ let t = t.clone(); move || { t.info(ToastOptions::new("A new version is ready").description("Reload the page to use it.")); } })))
            .child(button("Warning", Rc::new({ let t = t.clone(); move || { t.warning("Storage is almost full"); } })));
        let row2 = rect()
            .horizontal()
            .spacing(12.)
            .child(button("Error", Rc::new({ let t = t.clone(); move || { t.error(ToastOptions::new("Changes not saved").description("You are offline. Reconnect, then try again.")); } })))
            .child(button("Promise", Rc::new({ let t = t.clone(); move || send(t.clone()) })));
        // `flex max-w-sm flex-wrap justify-center gap-3`: three buttons, then two.
        stage(
            rect()
                .center()
                .spacing(12.)
                .child(row1)
                .child(row2)
                .child(GlassToaster::new().toaster(toaster).side(ToastSide::Bottom).align(ToastAlign::End)),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
