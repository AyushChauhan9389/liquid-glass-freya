# Handoff: Liquid Glass UI on Freya

A native Rust port of [Liquid Glass UI](https://github.com/bilalgursen/liquid-glass) (React and WebGL2, MIT) to [Freya](https://freyaui.dev) 0.5.4, drawn with Skia. There's no WebView: the glass bends the real UI behind it.

- **Repo:** https://github.com/AyushChauhan9389/liquid-glass-freya (private, branch `main`)
- **Reference:** the live docs at https://liquidglass.onemorethink.dev/docs. A component is done when it looks and moves the same as there.
- **State on 2026-12-10:** the release build of the library and the gallery is clean, with no errors or warnings. The last full test run passed 70 tests. Nothing has been built since the agents were stopped (see [Working rules](#working-rules)).

## Contents

1. [Status by component](#status-by-component)
2. [Build and run](#build-and-run)
3. [How the code is organised](#how-the-code-is-organised)
4. [Open work, in priority order](#open-work-in-priority-order)
5. [How to check work](#how-to-check-work)
6. [Freya and Skia gotchas](#freya-and-skia-gotchas)
7. [Working rules](#working-rules)
8. [Where the details are](#where-the-details-are)

## Status by component

Ported means built from the TypeScript source with its numbers, springs and states. Compared means checked against the live site, either pixel by pixel in headless Chrome or frame by frame. "Gallery demo" says whether the gallery tile runs an exact port of the docs demo or an older stand-in.

| Component | Rust | Ported | Checked | Gallery demo |
| --- | --- | --- | --- | --- |
| Glass shader (engine.ts FRAGMENT) | `engine/glass.sksl`, `engine/glass.rs` | Yes | Compared with the site: mean error 0.1–1.3 out of 255 | n/a |
| Lens, uniforms, runtime (light, flash, pull, cohesion) | `engine/lens.rs`, `engine/runtime.rs` | Yes | Uniform values unit-tested; motion not compared | n/a |
| GlassLayer, GlassSwap, GlassReveal | `engine/layer.rs` (`use_glass_layer`) | Yes | Not compared | n/a |
| Button | `components/button.rs` | Yes, on GlassLayer | Not compared | Stand-in |
| Action Button (with sweep) | `components/action_button.rs` | Yes | Frame by frame: rest, merge, pending, lean, success, ring, start over | Stand-in |
| Tabs (+ glass-lens) | `components/tabs.rs` | Yes | Off-screen frames only | Exact |
| Badge | `components/badge.rs` | **No: interim** | No | Stand-in |
| Slide to Confirm | `components/slide_to_confirm.rs` | Yes, both demos | Off-screen frames only | Stand-in |
| Card | `components/card.rs` | Yes | Not compared | Stand-in |
| Slider, Switch, Checkbox | `src/controls/` (own renderer and shader, kept whole as the kit asks) | Yes | Off-screen frames | Stand-in |
| Select, Dropdown Menu, Popover, Menu | `components/popup.rs` and wrappers | Yes, one lens per canvas | Off-screen frames: neck forms, thins and snaps; card | Exact |
| Button Group | `components/button_group.rs` | Yes, on GlassLayer | Not compared | Stand-in |
| Input | `components/input.rs` | Yes | Not compared | Exact |
| Dialog | `components/dialog.rs` | Yes, with gaps | Off-screen frames | Exact |
| Accordion | `components/accordion.rs` | Yes, with gaps | Off-screen frames | Exact |
| Date Reel | `components/date_reel.rs` | Yes | Off-screen frames | Stand-in (`GlassDateReel::new()`) |
| Page sweep (wave, lean, band fallback) | `src/sweep/` | Yes | Frame by frame | Plays from the Action Button |
| Toast | `wip/toast/` | Yes, **but not in the crate** | Motion matched within a frame in its own harness | None |
| Search | none | **Not started** | n/a | None |

`PORT.md` has the same status per TypeScript source file, with line counts.

## Build and run

You need Rust stable, plus Windows build tools on Windows. Freya's prebuilt Skia is downloaded by Cargo.

```sh
cargo run --release --example gallery    # the docs index, rebuilt natively: every tile
cargo run --example action               # Action Button and its full-screen sweep
cargo run --example popup                # Select, Dropdown Menu, Popover, Menu
cargo run --example controls             # Slider, Switch, Checkbox
cargo run --example date_reel
cargo run --example sweep                # the page sweep on its own
cargo run --example tabs                 # likewise: dialog, accordion, input, slide
cargo test --lib
```

- **Use release for judging smoothness.** Debug builds (`[profile.dev] opt-level = 1`; dependencies at 3) lag noticeably.
- **Debug switches:**

| Variable | Example | Effect |
| --- | --- | --- |
| `GALLERY_FPS=1` + `GALLERY_FPS_FILE=<path>` | gallery | Logs fps and the slowest frame each second, to stderr and/or a file |
| `SWEEP_AUTO=1` | sweep | Presses the button after 2 s |
| `SWEEP_SHOTS=<dir>` + `SWEEP_SHOTS_AT=ms,ms` | sweep | The app writes its own frames as PNGs; this works while the screen is locked |
| `SWEEP_FPS=1` | sweep | Prints frame times |
| `POPUP_AUTO=open_s,shut_s` | popup | Opens and shuts all four popups on a timer |
| `LIQUID_GLASS_SLOWMO=n` | any popup | Slows popup motion down n times |

## How the code is organised

```
src/
  engine/        what everything is drawn and moved with
    glass.sksl     the web's FRAGMENT shader in SkSL; forced changes are marked `native:`
    glass.rs       the element that runs it: reads the page behind it and feeds the shader
    lens.rs        `Lens`: every GlassLens field, its uniforms; ready-made Lens::button/card
    runtime.rs     press light, flash, pointer light, PULL, cohesion (engine.ts runtime)
    layer.rs       GlassLayer as a hook: `use_glass_layer()` → `.wrap(rect())`; GlassSwap, GlassReveal
    constants.rs   GLOW, MIRROR, LIGHT, COHESION, DESIGN_HEIGHT
    spring.rs      stepSpring, rubberBand, use_spring(_v), use_sim (per-frame stepped state)
    ease.rs        CSS cubic-bezier and the kit's easings
    icon.rs        StrokeIcon: SVG paths stroked natively (rotate, self-drawing trim)
  components/    one module per component file of the kit; the web's verb heads each file
  controls/      Slider, Switch, Checkbox with their own renderer, as on the web
  sweep/         page sweep: mod.rs (sweepPage), gather.rs (lean), wave_model.rs and
                 wave_renderer.rs (Distortion Waves, MIT notice kept), band.rs (fallback)
examples/
  gallery.rs     the docs index; `catalog()` lists tiles in the site's order
  demos/         exact ports of the docs hero demos, `pub fn demo() -> Element`
  *.rs           one example per component family
wip/toast/       the Toast port, not yet in the crate
tools/shot/      off-screen screenshot harness (freya-testing)
tools/capture/   Windows window capture and click scripts that don't move the mouse
docs/notes/      the detailed notes for each part (see the last section)
```

**Key ideas:**
- **Glass:** a component builds a `Lens`, the same fields as the web's `GlassLens`, and wraps a `rect()` in it. Buttons go through `use_glass_layer`, which wires hover, press, light, pull and droplets to the rect's events, as GlassLayer does on the web.
- **Motion:** springs step once per rendered frame (`use_spring`, `use_sim`, on Freya's `RenderingTicker`), with the web's constants.
- **Sweep:** `SweepLayer` must wrap the whole app once, at the root. `sweep_page(SweepOptions { .. })` plays it from anywhere.
- **Gallery:** a tile shows `examples/demos/<name>.rs` when one exists. Adding a component means one entry in `catalog()` and one line in `demos/mod.rs`.

## Open work, in priority order

1. **Performance.**
   - **Where it stands:** debug runs at 56–80 fps mid-page with 50–90 ms hitches. Release runs at 100–115 fps but still has 20–50 ms frames while scrolling.
   - **Cause:** `engine/glass.rs` gives every glass, every frame, its own snapshot of the window plus about 20 GPU surfaces (two mip chains and the frost). The gallery also never stops repainting, because the Card's marquee and the Badge's flowing text run forever.
   - **Agreed fix:** do as the web does. One shared picture of the page, with one shared pyramid of blurred levels, read by every glass. Allocate nothing per frame, and skip glass that's off screen.
   - **Constraint:** this must stay pixel-identical. Re-run the site comparison from `docs/notes/shader-port.md` before and after.
2. **Toast:** move `wip/toast/toast.rs` into `src/components/toast.rs`, register it in `components/mod.rs`, move its demos into `examples/demos/`, then build and fix. It was written and checked against the web in its own crate, never in this repo. It still needs `GlassButton::padding_x` and `gap`; both now exist.
3. **Search** (`glass-search.tsx`, 688 lines): not started. It builds on the popup (done) and on GlassLayer's droplet rows (BUD, in `engine/layer.rs`).
4. **Badge:** blocked. The web's badge has its glass bend a picture it paints itself: the blurred page, the badge colour at 0.82, then the flowing text (`refraction.paint`). `Lens` has no equivalent yet; `lens.rs` says so near line 120. Add a paint hook to the engine, then port `glass-badge.tsx`.
5. **Exact demos for the remaining gallery tiles** (`examples/demos/<name>.rs`): Button, Action Button, Badge, Slide to Confirm, Card, Slider, Switch, Checkbox, Button Group, Date Reel, plus Search and Toast once they exist. The source demos are in the kit's `src/docs/demos/`.
6. **Compare against the live site:** everything except the shader still needs it. That covers still frames, and motion captured at the same timestamps after the same input. Method in [How to check work](#how-to-check-work).
7. **Known gaps:**
   - **Dialog:** no focus trap or focus return. Two answers too long to sit side by side don't wrap. Reopening while it closes restarts the rise.
   - **Accordion:** no quick tempo, no several-open mode, no always-one-open mode. Its step buttons are 32 px where the web's are 36; `GlassButton` has no height option yet.
   - **Tabs:** the label colour changes instantly instead of fading over 200 ms.
   - **Slide to Confirm:** it feeds the engine's light and flash by hand. Switch the `// runtime:` markers to `engine/runtime.rs`. The page lean while pulling the slide (`pullPage` / `warmSweep`) isn't wired.
   - **Bug in `page_colour`** (`engine/glass.rs`): the success halo picks up a neighbouring button's colour.
   - **Popups:** the page colour under them is fixed to the dark theme, so light pages aren't supported.
   - **Freya limits:** no blur on text, so the kit's letter blur-ins are opacity only. Freya reports neither reduced motion nor a hidden window.
8. **Commit identity:** the first commit's author is "Priyanshu Mohapatra", this machine's global git config, while the GitHub account is AyushChauhan9389. Confirm which is right before the history grows.

## How to check work

- **Against the live site (the bar):** run the kit's docs site from a checkout of the original repo with `pnpm install` and `pnpm dev`. Render the same scene natively at the same size, then diff pixels. Do the same for motion: apply the same input, capture at the same timestamps, diff. `docs/notes/shader-port.md` describes how the shader was matched this way.
- **Off-screen frames:** `tools/shot/` is a freya-testing harness. Put the scene in `src/demo.rs` as `pub fn app()`, then run:

  ```sh
  cargo run -- <outdir> "600:shot,700:move:270:177,750:down:270:177,820:up:270:177,900:shot"
  ```

  It drives a virtual cursor, renders by CPU, and works while the screen is locked.
- **Real window on Windows:**
  - `tools/capture/cap.ps1 -Out f.png [-Wheel N]` captures the window by PrintWindow and scrolls by posted wheel messages.
  - `tools/capture/press.ps1 -X -Y -Prefix -Delays` posts a click and captures timed frames.
  - `cap.ps1` looks for a process named `gallery`; edit the name for other examples. `press.ps1` takes `-Proc <name>`.
  - Neither moves the real mouse.
- **Locked screen:** while Windows is locked (`LogonUI` running), PrintWindow returns plain white for every window. That isn't a bug in the app. Use the off-screen harness or `SWEEP_SHOTS` instead.

## Freya and Skia gotchas

- **Paint order:** Freya paints by tree depth and `.layer(n)`, not sibling order. Glass bends only what was painted before it, so lift glass above backdrops nested deeper than itself. Glass also can't see siblings painted after it, so it can't reflect them.
- **Absolute positioning:** absolute children are placed from inside the parent's padding.
- **Measuring content:** a sizer inside the box it measures wraps to that box and shrinks it every frame, which is a render loop. Measure in a wide box outside it.
- **Overlays:** `Layer::Overlay` escapes a ScrollView's clip; a relative layer doesn't.
- **Name clash:** a local variable named `label` hides Freya's `label()` function.
- **Prelude clashes:** `Switch` and `Checkbox` clash with Freya's prelude, so import them from `liquid_glass::controls`.
- **Glass outside its shape:** draw nothing there, so the page beyond the rim stays sharp.
- **SkSL limits:**
  - no `textureLod`: use mip levels as extra child shaders, mixed between two levels;
  - no `fwidth`;
  - no sampler function arguments;
  - no dynamic array indexing;
  - no `sk_FragCoord` in runtime shaders;
  - `refract` is reserved;
  - `pow(x, 2.0)` with negative `x` is undefined, so write `x * x`.
- **Restarting agents:** a message to a stopped agent restarts it, and agents can start helper agents of their own.

## Working rules

The owner set these during the project:
- **Exact replica first, optimisation second.** Nothing may look or move differently from the live site. The engine's plumbing is the one exception: it may be made fast now, as long as it stays pixel-identical.
- **No builds without the owner's go-ahead.** On 2026-12-09 they ordered all builds stopped, with code changes only, followed by one merge build. Agents that kept building were stopped. Don't start background builds or agents unasked.
- **Don't move the owner's mouse.** Post input events instead.
- **Keep the original MIT notices.** `LICENSE` carries the kit's notice; `src/sweep/wave_model.rs` and `wave_renderer.rs` keep their own.

## Where the details are

| File | What |
| --- | --- |
| `PORT.md` | Status per TypeScript source file, and what can't be copied literally |
| `docs/notes/shader-port.md` | The shader: every native change, the site comparison, timings |
| `docs/notes/popup-port.md` | Select, Dropdown Menu, Popover, Menu |
| `docs/notes/popup-shader-inputs.md` | The 10 shader inputs the popup needed, with source lines |
| `docs/notes/tabs-dialog-accordion.md` | Tabs, Dialog, Accordion, with gaps |
| `docs/notes/controls-port.md` | Slider, Switch, Checkbox and their renderer |
| `docs/notes/date-reel-port.md` | Date Reel |
| Module headers | Each `src/**/*.rs` starts with what it ports and where it differs from the web |
