# Date Reel port (glass-date-reel.tsx → src/components/date_reel.rs)

Files: `src/components/date_reel.rs`, `examples/date_reel.rs`, two lines in `src/components/mod.rs`.

## API

```rust
GlassDateReel::new()
    .mode(DateReelMode::DateTime | Date | Time)   // default DateTime
    .value(Option<String>)                        // controlled
    .default_value("2026-12-10T09:00")           // uncontrolled start; left out: now, on the minute step
    .on_value_change(|v: Option<String>| ..)      // once a reel rests on a new entry, every key change, every controller set
    .min("2026-01-01").max("2027-12-31")          // year reel range + invalid colour
    .hour_cycle(12 | 24)                          // default: the locale's
    .locale("tr")                                 // "en" (default) or "tr"
    .minute_step(1 | 5 | 10 | 15 | 30)
    .intro(true) .disabled(false) .read_only(false)
    .controller(DateReelController)               // let c = use_hook(DateReelController::new); c.set_value(Some(..)) -> bool; c.get_value()
    .a11y_label("Send at")
    .light(false)                                 // dark colours by default (the docs are dark)
```

Also exported: `DATE_REEL` (`DateReelNumbers`, the web's numbers, same values), `LocalTime` (local clock: `now()`, `plus_days`, `weekday`; the demo needs it).

## Literal

`DATE_REEL`; `Reels.step` (wait, glide, wheel, spring), `rest`, `settle`, `land`; `draw` (per row: y = R·sinθ, scale(p, p·cosθ), opacity cos^1.5, hidden past 90° − 1e-3, SIDE = 5); `specOf`, `index`, `valueAt`, `compose`, `nowValue`; the intro (from rows, stagger, reveal turn, fade 0.36 s `cubic-bezier(.22,1,.36,1)` after order × 0.07 s); the pointer down/move/up (drag 42 px a row, rubber band 3/0.5 past an end, tap off the band via asin, velocity over the last 60 ms of 8 samples, glide when 1 < rate < 8, else spring with v); the wheel (60 px a row, wheel spring, 0.15 s idle); the ReelRow effect (shorter way round, stagger, key within 250 ms → `spring`, else `set`); the reel's own keys (year arrows ±1, Page ±5, Home/End, clamped; minute step arrows ±1 entry, Page ±3); the minute snap on blur; the band (36 px, top H/2 − 18, radius 12, white 10% dark / black 5% light); colours neutral-400/500, white/neutral-900, invalid #FF453A/#FF3B30; text 18 px tabular, lens medium; px-2; ring 2 px #3291FF only when focused by a key. JavaScript `Math.round` (halves up, also below zero) and `%` are reproduced (`js_round`, `rem_euclid`).

## Not literal, and why

1. **UI SDK Date Input / Time Input** (React, unavailable natively; its source is not in the scratchpad). Re-implemented: editable segments in locale order (en: month/day/year, tr: day/month/year), ranges (day 1..days in month, year 1..9999, hour 1..12 or 0..23, minute 0..59, AM/PM 0..1), keys: Up/Down ±1 round the range, PageUp/Down by year 5 / month 2 / day 7 / hour 2 / minute 15 (React Aria's amounts: an assumption about UI SDK), Home/End, Left/Right move between reels, digits gather until no further digit fits then focus moves on, `a`/`p` set AM/PM. Not done: Backspace clearing a segment, the hidden literal segments, form submission (`name`, `form`, `required`), `unavailable` matchers, `className`.
2. **Locale**: no `Intl` and no `<html lang>` observer. English and Turkish tables only (month short names, AM/PM / ÖÖ/ÖS, order, default hour cycle).
3. **The way in** starts on Freya's `on_visible` (any part visible) instead of an IntersectionObserver at threshold 0.5.
4. **prefers-reduced-motion**: no native query, so the `reduced` branches are left out (always animated).
5. **The ReelRow layout effect** runs when the segments change, not on every React render: Freya re-renders this component every animation frame, and running it each frame would cancel a glide before it commits.
6. **Drawing**: each row is a Freya rect (absolute top = band top + R·sinθ, `.scale((p, p·cosθ))` about its centre) instead of CSS transforms on spans; a row's opacity and the intro fade are folded into the text colour's alpha (identical for one-colour text that does not overlap) instead of element opacity layers; no `toFixed` rounding (< 0.005 px). Disabled uses real group opacity 0.5.
7. **Widths**: the column is as wide as its widest entry via a clipped, transparent label of all entries (the web's invisible grid). The band and the rows take the measured widths (`on_sized`), one frame after the first layout: Torin sizes a parent before an absolute child that fills it.
8. **Frame dt**: the web clamps dt to 0.05 s; `engine::use_sim` already caps it at 1/30 s, so a stalled frame advances 33 ms, not 50 ms.
9. **Wheel**: Freya's delta is up-positive, ×53 per line, ×2 per touchpad px. Mapped to a browser's deltaY: line → −Δ/53 × 100 (Chrome's 100 px a notch), pixel → −Δ/2, custom → −Δ.
10. **Pointer capture** → `on_capture_global_pointer_move` / `on_global_pointer_up`; one pointer (no pointerId), no pointercancel.
11. **The CSS fade transition** is computed from the time since the way in began; the loop runs until the last reel has faded in.
12. **`data-pressed`** (press focuses without ring; a key other than Shift brings the ring) is a list of pressed reels; the ring is a 2 px outer border on the column. Blur (the minute snap) is detected from Freya's focused id and its `set_value` deferred with `spawn`.
13. **Controller**: `DateReelController` stands for UI SDK's controller. `set_value` returns false on a value it cannot read and fires `on_value_change` when the value changes (whether from a reel, a key or outside), which is how the web's reels commit through `ctl.setValue`.
14. **Invalid** (`data-invalid`): the value compared with `min`/`max` as strings cut to the bound's length. UI SDK's own rule is not known.
15. **Numbers in f32** (the engine's `step` and `rubber_band` are f32); the web uses f64.
16. **Font**: Freya's default font, not Geist.
17. **Now**: `LocalTime::now()` reads `GetLocalTime` on Windows; elsewhere UTC (`shortcut:` comment in the code), as std has no time zone.
18. **Accessibility**: the picker is a Group named by `a11y_label`; each reel a SpinButton with its entry as alt text (no value-now/min/max).
19. **Demo** (`examples/date_reel.rs`): English text only (no TR `Say`), `GlassButton` has no `size="sm"`, tints are Tailwind 4's orange-500 (255,105,0) and purple-600 (152,16,250); page rgb(11,11,13), tile 576×416 rgb(23,23,26), radius 16.

## Verified

- `cargo build --lib --examples`: no warnings from these files (the three warnings are in `components/shared.rs`, from other work).
- `cargo test --lib`: the 8 date reel tests pass, against hand-computed values: drum rows at 0, ±1, 4, 4.5 rows (y 41.3708, p 0.985143, p·cos 0.925732, opacity 0.910916; 80°: y 119.12, opacity 0.0724; 90°: hidden); a 6 entries/s flick from 10.2 lands on 12 at rate 3.333 and the glide's first step; slow release, rate-out-of-range fallbacks; rubber band −2 → −0.75 and past the last year; a drag of 84 px = 2 rows; a tap on the row above the band → one entry back; the way in's start rows and waits; compose/parse (February shortens the day, PM, 12 AM, Turkish order, now on the step across midnight); keys (wrap, Page, typed "1","2" → 12 and move on); JS rounding of −2.5. One failing test in the suite is `controls::checkbox` (another agent's).
- Headless frames (freya-testing, scratchpad `shot_reel/`, frames in `scratchpad/reel/`): way in (50 ms: month fading in from Jun; 500 ms: reels turning one after another, AM/PM from PM; 3.5 s at rest), mid-drag, mid-glide (80 ms and 330 ms after a flick of the minute reel), landing (00 → 55, 11 entries), AM/PM pulled 141 px past its end (≈1.08 rows, rubber band) and springing back, keyboard (Up on month with focus ring, Right, typed "2" "5" → day 25 and focus on to the year), wheel (2 rows → 2028, committed), the "Monday, 9:00" button (reels turn to Dec 14 one after another on the softer spring; the line under the buttons follows `on_value_change`).

## Behaviour worth knowing (same as the web)

A flick's glide takes about 3 s to fall below 0.002 rows and commit. A key or a controller set during that tail recomposes from the old value and turns the gliding reel back.

## Unfinished

Backspace clearing, `unavailable`, forms, reduced motion, locales other than en/tr, a light-theme check on screen (only dark was rendered).
