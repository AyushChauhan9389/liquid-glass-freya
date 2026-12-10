# Handoff: Liquid Glass UI on Freya

A native Rust port of [Liquid Glass UI](https://github.com/bilalgursen/liquid-glass) (React and WebGL2, MIT) to [Freya](https://freyaui.dev) 0.5.4, drawn with Skia. There's no WebView: the glass bends the real UI behind it.

- **Repo:** https://github.com/AyushChauhan9389/liquid-glass-freya (private, branch `main`)
- **Reference:** the live docs at https://liquidglass.onemorethink.dev/docs. A component is done when it looks and moves the same as there.
- **State on 2026-12-10 (finish run):** every component of the kit is ported and in the crate, and every gallery tile runs the port of its docs hero demo. The release gallery builds with no errors or warnings; `cargo test --lib` passes 80 tests. Upstream was re-read at `bd3f621` (3.2.12): vertical Tabs and the Slider's `lensScale` are ported.
- **Checked on the real window in this run:** Tabs lens held and dragged, Slide to Confirm thumb held, Button Group reveal on hover, Card, Badge, Search (droplets, typing, the late layer), the Menu's centred dots. Not checked: Toast and Sweep in the gallery, vertical Tabs, `lensScale`, and anything pixel by pixel against the site.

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
| Button | `components/button.rs` | Yes, on GlassLayer | Not compared | Exact |
| Action Button (with sweep) | `components/action_button.rs` | Yes | Frame by frame: rest, merge, pending, lean, success, ring, start over | Exact |
| Tabs (+ glass-lens) | `components/tabs.rs` | Yes, with `vertical()` | Held lens compared by eye with the site; vertical unchecked | Exact |
| Badge | `components/badge.rs` | Yes: the lens's picture is laid under the glass as elements | Seen on the real window | Exact |
| Slide to Confirm | `components/slide_to_confirm.rs` | Yes, both demos | Held thumb compared by eye with the site | Exact (the alarm) |
| Card | `components/card.rs` | Yes | Seen on the real window | Exact (first card; no side fade) |
| Slider, Switch, Checkbox | `src/controls/` (own renderer and shader, kept whole as the kit asks) | Yes, with `lens_scale` | Off-screen frames | Exact |
| Select, Dropdown Menu, Popover, Menu | `components/popup.rs` and wrappers | Yes, one lens per canvas | Off-screen frames: neck forms, thins and snaps; card | Exact |
| Button Group | `components/button_group.rs` | Yes, on GlassLayer | Reveal on hover seen on the real window | Exact (its Menu button is clear glass, not white) |
| Input | `components/input.rs` | Yes | Not compared | Exact |
| Dialog | `components/dialog.rs` | Yes, with gaps | Off-screen frames | Exact |
| Accordion | `components/accordion.rs` | Yes, with gaps | Off-screen frames | Exact |
| Date Reel | `components/date_reel.rs` | Yes | Off-screen frames | Exact |
| Page sweep (wave, lean, band fallback) | `src/sweep/` | Yes | Frame by frame | Exact (button keeps its colour on success) |
| Toast | `components/toast.rs` | Yes | Motion matched within a frame in its own harness; not yet seen in the gallery | Exact |
| Search | `components/search.rs` | Yes, with gaps | Seen on the real window | Exact |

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
cargo run --example tabs                 # likewise: dialog, accordion, input, slide, toast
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
| `GLASS_PROF=<file>` | any | A line a second: glass drawn, and the CPU ms spent copying the page, making its levels and drawing |
| `GALLERY_ONLY=a..b` | gallery | Only the tiles from index a up to b, to find what one tile costs |
| `GALLERY_STAGES=<file>` | gallery | A line a second: the mean time of each of Freya's stages, frames over 9 ms, and the slowest frame's stages |
| `GLASS_OFF=1` | any | Draws no glass, to measure the rest of a frame |
| `GLASS_SYNC=1` or `2` | any, with `GLASS_PROF` | Waits for the GPU around each glass (`2`: at each step too), so the times include the GPU's work |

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

1. **Performance.** Measured on the release gallery (1400 × 820, 116 Hz display) by scrolling the whole page down and back with posted wheel messages.

   | | Before | After (2026-12-10) |
   | --- | --- | --- |
   | CPU at rest | 0.78 cores, redrawing 116 times a second | 0.001 cores, no frames at all while nothing moves |
   | CPU while scrolling | 1.06 cores | 0.55–0.71 cores |
   | Lowest frame rate over a scrolling second | 75–79 fps | about 110 fps |
   | Slowest frame while scrolling | 25–42 ms | 20–26 ms |

   - **What it was (none of it the shader):** `GLASS_PROF` shows the glass costs under 3 % of a core on the CPU. Freya clears and repaints the whole window on every frame, so the cost was frames that should not have been drawn, and nodes:
     - a glass button with no neighbour asked for a frame on every frame (`cohere_drawn` in `engine/runtime.rs` took "no bridge before, none now" for a change);
     - Badge, the Card demo's rows, and Slide to Confirm's shimmer and its nudge every 4.2 s ran while scrolled off screen; they stop on `on_hidden` and start on `on_visible`;
     - every demo grid was some 270 nodes and 90 opacity layers; it is one painted element now (`examples/demos/grid.rs`).
   - **Where a frame's time goes now** (`GALLERY_STAGES`, scrolling): updating the tree 0.7 ms, layout about 1 ms, painting 0.6–1.8 ms; the rest of the 8.6 ms is the present, waiting for the display. About 2.8 % of frames run over 9 ms, and every one of them overruns in the present, not on the CPU. With the glass switched off (`GLASS_OFF=1`) 1.7 % still do, so the glass's GPU work accounts for about one frame in a hundred. The page sweep holds 115–116 fps; its first second has some 16 late frames.
   - **The glass on the GPU** (`GLASS_PROF` with `GLASS_SYNC`, which waits for the GPU): about 0.4 ms for a small clear glass (Badge) and 0.8 ms for a frosted card, of which the copy of the page and the wait itself are about 0.3, the frost's blur 0.15, the levels 0.1–0.2 and the shader 0.1–0.25. Six glasses on screen are some 3 ms of the 8.6 ms frame.
   - **Tried and reverted:** making the levels from GPU mipmaps (`texture_from_image` with mips, read into the atlas) instead of the chain shader. It measured slower, 0.37–0.40 ms a glass for the levels against 0.23–0.24: a new mipmapped texture every frame costs more than the filtering it replaces.
   - **First use:** the sweep's, the lean's and the band's shaders and the frost's blur are now drawn once in the engine's warm-up (`warm_up` in `engine/glass.rs`), so the GPU compiles them at the start. A toast's first frame went from 55 ms to about 13, a dialog's from 40 to 17–29, and the sweep's first second from 16 late frames to 3. The first frame of the app is some 15 ms longer for it.
   - **While a component animates** (each alone in the gallery, opened by a posted click): Popover, Menu, Dialog, Toast and the sweep all run with about 1 % of frames late, which is what the page has with no glass at all.
   - **Left:** one shared picture of the page per frame would save a copy per glass, but glass would stop seeing what is painted between two glasses (Tabs' label copy, a button on a card); `.opacity()` on a container costs a layer for every node under it, and several components use it; Select, Dropdown Menu, Accordion, Date Reel, Slider, Switch, Checkbox, Search and Input were not timed while animating.
2. **Compare against the live site:** everything except the shader still needs it. That covers still frames, and motion captured at the same timestamps after the same input. Method in [How to check work](#how-to-check-work).
3. **Known gaps:**
   - **Dialog:** no focus trap or focus return. Two answers too long to sit side by side don't wrap. Reopening while it closes restarts the rise.
   - **Accordion:** no quick tempo, no several-open mode, no always-one-open mode. Its step buttons are 32 px where the web's are 36; `GlassButton` has no height option yet.
   - **Search:** → takes the completion wherever the caret is; a long placeholder is cut, not flowing; no `arrive`, no `quick` tempo; results past 320 px are cut, not scrolled; the completion text over the field was not confirmed on screen.
   - **Gallery demos:** the Card's rows have no side fade; the Sweep button keeps its colour on success; the Button Group's Menu button is clear glass; the Accordion's pills are wider than a half tile.
   - **Badge:** the page behind its colour is sharp (the web blurs it), and hover is told by the parent (`hovered`).
   - **Slide to Confirm:** it feeds the engine's light and flash by hand. Switch the `// runtime:` markers to `engine/runtime.rs`. The page lean while pulling the slide (`pullPage` / `warmSweep`) isn't wired.
   - **Bug in `page_colour`** (`engine/glass.rs`): the success halo picks up a neighbouring button's colour.
   - **Popups:** the page colour under them is fixed to the dark theme, so light pages aren't supported.
   - **Freya limits:** no blur on text, so the kit's letter blur-ins are opacity only. Freya reports neither reduced motion nor a hidden window.
4. **Commit identity:** the first commit's author is "Priyanshu Mohapatra", this machine's global git config, while the GitHub account is AyushChauhan9389. Confirm which is right before the history grows.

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

- **Paint order:** Freya paints by tree depth and `.layer(n)`, not sibling order: a node's layer is its parent's + its own + 1. Tabs' lens was painted under its own label copy this way, and every demo's grid was painted over its glass; both are lifted now (`layer(12)`, `layer(8)`). Glass bends only what was painted before it, so lift glass above backdrops nested deeper than itself. Glass also can't see siblings painted after it, so it can't reflect them.
- **Absolute positioning:** absolute children are placed from inside the parent's padding.
- **Hidden sizers take the pointer:** an invisible measuring box laid over its neighbours swallows their hover (the Button Group's Report never opened). Sizers are placed far above the page (`top(-20000)`).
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
