# Porting Liquid Glass UI to Freya

Source: [bilalgursen/liquid-glass](https://github.com/bilalgursen/liquid-glass) (MIT), `src/components/liquid-glass/`, 20,448 lines.
Goal, in two phases (the user's call, 2026-12-08):
1. **Exact replica first.** Nothing may look or move differently from the live site
   (liquidglass.onemorethink.dev/docs): every prop, variant, state and motion the web has. Checked by
   comparing against the site in headless Chrome, still frames and motion at the same timestamps.
2. **Then optimisation** of the components (vsync, no frame over ~16 ms), without changing what phase 1 matched.

The engine is the exception: it is built fast from the start, because everything stands on it, and
its speed is plumbing, not looks. The shader maths stays exactly the web's; only how it gets the page
changes, to the web's own scheme (one shared picture of the page, not one per glass per frame),
proven pixel-identical against the site before and after.

## What cannot be copied literally

| Web | Why it cannot be copied | Native equivalent |
| --- | --- | --- |
| `dom-snapshot.ts`, texture uploads in `engine.ts` | A browser cannot give WebGL the pixels behind an element, so the kit paints the page into a picture itself. | The glass copies the region it reads out of the window's surface (the real backdrop) and makes the web's two pictures from it: the page under its canvas, and the surroundings at half size. Not ported: replaced. |
| `textureLod` (frost and blur read lower mip levels) | SkSL has no mip sampling. | Each picture's mip chain made as GL makes it (2 × 2 boxes), one child shader per level, read bilinearly and mixed between two levels (glass). The wave port uses Gaussian copies instead. |
| `fwidth` (edge antialiasing) | SkSL has no derivatives. | Glass: the change of the distance to the next pixel across and down, near the edge. Elsewhere one device pixel in design units. |
| UI SDK (keyboard, focus, ARIA) | React library. | Freya's accessibility and focus APIs. |

Everything else is translated line by line.

## Layout

```
src/
  engine/        engine.ts: shader (SkSL), GlassLens, constants, springs, press/hover/pull/light
  components/    one module per component file of the kit
  sweep/         glass-sweep.ts, glass-gather.ts, glass-wave-model.ts, glass-wave-renderer.ts
examples/gallery.rs   the docs index (liquidglass.onemorethink.dev/docs), natively
```

## Status

Last updated 2026-12-10. See HANDOFF.md for the whole picture.

| Source | Lines | Rust | Status |
| --- | ---: | --- | --- |
| engine.ts: FRAGMENT shader | 700 | engine/glass.sksl, engine/glass.rs | ported statement for statement (engine/glass.sksl); matched against the live site in headless Chrome, mean error 0.1–1.3 / 255; notes in docs/notes/shader-port.md |
| engine.ts: GlassLens, uniforms, runtime | 1,600 | engine/lens.rs, engine/runtime.rs | ported: Lens and uniforms (engine/lens.rs), runtime: press light, flash, pointer, PULL, cohesion (engine/runtime.rs); not yet compared against the site |
| engine.ts: constants (GLOW, MIRROR, LIGHT, SPRINGS, PULL, COHESION, BUD, GOOEY, MORPH, MENU, QUICK) | 500 | engine/constants.rs | GLOW, MIRROR, LIGHT, COHESION, DESIGN_HEIGHT exact (engine/constants.rs); SPRINGS, PULL in spring.rs; GOOEY/MORPH/MENU in popup.rs |
| engine.ts: stepSpring, rubberBand | 30 | engine/spring.rs | exact |
| CSS transitions and keyframes the kit uses (cubic-bezier, glass-in, glass-draw, glass-spin) | | engine/ease.rs, engine/icon.rs | exact timings; no CSS blur on text |
| glass-layer.tsx (GlassLayer, GlassSwap, GlassReveal) | 1,312 | engine/layer.rs | ported (engine/layer.rs, `use_glass_layer`); not yet compared against the site |
| glass-lens.tsx | 664 | components/tabs.rs | ported with Tabs; checked headless; gaps in docs/notes/tabs-dialog-accordion.md; no site diff yet |
| glass-button.tsx | 108 | components/button.rs | ported on GlassLayer; not yet compared against the site |
| glass-action-button.tsx (+ GlassLayer droplet, hover, press, nod, pulse) | 354 | components/action_button.rs | ported; checked frame by frame (rest, merge, pending, lean, success swell, ring, start over) |
| glass-tabs.tsx | 108 | components/tabs.rs | ported, with `orientation="vertical"` (3.2.6); no site diff yet |
| glass-badge.tsx | 279 | components/badge.rs | ported: the picture the web paints (colour at `tint`, the flow) is laid under the glass as elements, cut to the pill |
| glass-slide-to-confirm.tsx | 1,091 | components/slide_to_confirm.rs | ported, both demos; engine light hand-fed at `// runtime:` markers; pullPage not wired; not yet compared against the site |
| glass-card.tsx | 119 | components/card.rs | ported (CARD_OPTICS); not yet compared against the site |
| controls/RangeSlider.tsx + controls/glass/* | 1,555 | components/slider.rs | ported, own renderer and shader kept whole (src/controls/); checked headless; notes in docs/notes/controls-port.md |
| controls/Switch.tsx | 206 | components/switch.rs | ported (src/controls/switch.rs) |
| controls/Checkbox.tsx | 192 | components/checkbox.rs | ported (src/controls/checkbox.rs) |
| glass-popup.tsx | 1,724 | components/popup.rs | ported on one Lens per canvas (blob material, hairlines, light, cut); checked headless (neck flares, thins, snaps; frosted card; reverse on close); notes in docs/notes/popup-port.md |
| glass-select.tsx | 87 | components/select.rs | ported |
| glass-dropdown-menu.tsx | 139 | components/dropdown_menu.rs | ported (components/dropdown_menu.rs) |
| glass-button-group.tsx | 291 | components/button_group.rs | ported on GlassLayer; not yet compared against the site |
| glass-popover.tsx | 148 | components/popover.rs | ported |
| glass-menu.tsx | 234 | components/menu.rs | ported (with submenus) |
| glass-search.tsx | 688 | components/search.rs | ported on GlassLayer's droplet row; gaps listed in its header |
| glass-input.tsx | 451 | components/input.rs | ported on GlassLayer (droplet clear button, shake, error pill); not yet compared against the site |
| glass-dialog.tsx | 279 | components/dialog.rs | ported; checked headless; gaps: focus trap, wrapping answers; no site diff yet |
| glass-accordion.tsx | 869 | components/accordion.rs | ported; checked headless; gaps: quick tempo, several open, 40 vs 36 px step buttons; no site diff yet |
| glass-toast.tsx | 776 | components/toast.rs | ported and in the crate; demos in examples/demos/toast_*.rs |
| glass-date-reel.tsx | 846 | components/date_reel.rs | ported; checked headless (rest, way in, drag, glide, landing, stretch, keys); notes in docs/notes/date-reel-port.md |
| glass-sweep.ts | 1,626 | sweep/mod.rs | ported, including the band fallback (sweep/band.rs); pullPage/warmSweep not yet |
| glass-gather.ts | 601 | sweep/gather.rs | ported |
| glass-wave-model.ts | 652 | sweep/wave_model.rs | ported whole (MIT notice kept) |
| glass-wave-renderer.ts | 952 | sweep/wave_renderer.rs | ported whole (MIT notice kept) |

## Checking frames while the screen is locked

PrintWindow returns white while Windows is locked. Two ways that still work:
- `SWEEP_SHOTS=<dir>` on `examples/sweep.rs`: the app writes its own frames (`post_render_callback`).
- A headless `freya-testing` harness (scratchpad `shot/`, `shot_action/`): timed steps `ms:move:x:y`, `ms:down:x:y`, `ms:up:x:y`, `ms:shot`.

## Gallery

Each component's agent writes its docs hero demo as `examples/demos/<name>.rs` (`pub fn demo() -> Element`, an exact port of the demo file); the gallery's tiles use those.

## Order

1. Engine: the FRAGMENT shader to SkSL line by line, `GlassLens` with every field and default, the per-view uniform code, all constants, press/hover/pull/light.
2. `glass-layer.tsx`, the base every button stands on.
3. Components in the docs order, each replacing its `approx` module.
4. The sweep: wave model and renderer first (kept whole, as the kit asks), then gather, then `sweepPage`.
