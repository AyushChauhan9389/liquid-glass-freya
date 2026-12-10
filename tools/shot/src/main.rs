//! Headless frames of examples/action.rs: the window session is locked, so PrintWindow sees nothing.
mod demo {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/demo.rs"));
}
use std::time::Duration;
use freya_testing::prelude::*;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    // steps: "ms:shot" | "ms:move:x:y" | "ms:down:x:y" | "ms:up:x:y"
    let steps: Vec<String> = std::env::args().nth(2).unwrap().split(',').map(String::from).collect();
    let (mut t, _) = TestingRunner::new(demo::app, freya::prelude::Size2D::new(600., 400.), |_| {}, 1.0);
    t.sync_and_update();
    let start = std::time::Instant::now();
    for step in steps {
        let parts: Vec<&str> = step.split(':').collect();
        let ms: u64 = parts[0].parse().unwrap();
        while start.elapsed() < Duration::from_millis(ms) {
            t.poll_n(Duration::from_millis(4), 1);
        }
        let at = || (parts[2].parse::<f64>().unwrap(), parts[3].parse::<f64>().unwrap());
        match parts[1] {
            "shot" => { t.sync_and_update(); t.render_to_file(format!("{out}/f{ms:05}.png")); }
            "move" => t.move_cursor(at()),
            "down" => t.press_cursor(at()),
            "up" => t.release_cursor(at()),
            _ => panic!("{step}"),
        }
        t.sync_and_update();
    }
}
