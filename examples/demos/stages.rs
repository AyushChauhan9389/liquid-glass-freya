//! `GALLERY_STAGES=<file>`: where a frame's time goes, a line a second: the mean of each of
//! Freya's stages, how many frames ran over 9 ms, and the stages of the slowest frame.

use std::{io::Write, time::Instant};

use freya_winit::plugins::{FreyaPlugin, PluginEvent, PluginHandle};

const NAMES: [&str; 7] = ["tasks", "tree", "layout", "events", "a11y", "render", "present"];

#[derive(Default)]
pub struct Stages {
    started: [Option<Instant>; 7],
    frame: [f64; 7],
    sum: [f64; 7],
    worst: [f64; 7],
    frames: u32,
    late: u32,
    since: Option<Instant>,
}

impl Stages {
    fn begin(&mut self, i: usize) {
        self.started[i] = Some(Instant::now());
    }

    fn end(&mut self, i: usize) {
        if let Some(t) = self.started[i].take() {
            self.frame[i] += t.elapsed().as_secs_f64() * 1000.;
        }
    }

    /// A frame is on screen: its stages are counted, and the second's line written.
    fn frame_done(&mut self) {
        let total: f64 = self.frame.iter().sum();
        self.frames += 1;
        self.late += (total > 9.) as u32;
        if total > self.worst.iter().sum() {
            self.worst = self.frame;
        }
        for (s, f) in self.sum.iter_mut().zip(self.frame) {
            *s += f;
        }
        self.frame = [0.; 7];
        let now = Instant::now();
        let since = *self.since.get_or_insert(now);
        if (now - since).as_secs_f64() < 1. {
            return;
        }
        let n = self.frames.max(1) as f64;
        let line = |v: &[f64; 7], k: f64| NAMES.iter().zip(v).map(|(name, ms)| format!("{name} {:.1}", ms / k)).collect::<Vec<_>>().join(" ");
        let text = format!("{} frames, {} over 9 ms | mean: {} | slowest ({:.1} ms): {}
", self.frames, self.late, line(&self.sum, n), self.worst.iter().sum::<f64>(), line(&self.worst, 1.));
        if let Some(path) = std::env::var_os("GALLERY_STAGES")
            && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path)
        {
            let _ = f.write_all(text.as_bytes());
        }
        *self = Self { since: Some(now), ..Self::default() };
    }
}

impl FreyaPlugin for Stages {
    fn plugin_id(&self) -> &'static str {
        "gallery-stages"
    }

    fn on_event(&mut self, event: &mut PluginEvent, _handle: PluginHandle) {
        match event {
            PluginEvent::StartedPollingTasks { .. } => self.begin(0),
            PluginEvent::FinishedPollingTasks { .. } => self.end(0),
            PluginEvent::StartedUpdatingTree { .. } => self.begin(1),
            PluginEvent::FinishedUpdatingTree { .. } => self.end(1),
            PluginEvent::StartedMeasuringLayout { .. } => self.begin(2),
            PluginEvent::FinishedMeasuringLayout { .. } => self.end(2),
            PluginEvent::StartedMeasuringEvents { .. } => self.begin(3),
            PluginEvent::FinishedMeasuringEvents { .. } => self.end(3),
            PluginEvent::BeforeAccessibility { .. } => self.begin(4),
            PluginEvent::AfterAccessibility { .. } => self.end(4),
            PluginEvent::BeforeRender { .. } => self.begin(5),
            PluginEvent::AfterRender { .. } => self.end(5),
            PluginEvent::BeforePresenting { .. } => self.begin(6),
            PluginEvent::AfterPresenting { .. } => {
                self.end(6);
                self.frame_done();
            }
            _ => {}
        }
    }
}
