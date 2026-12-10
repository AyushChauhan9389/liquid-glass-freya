# The glass shader port (engine.ts FRAGMENT, GlassLens, the uniform code)

## API

- `src/engine/glass.sksl`: FRAGMENT in SkSL, statement for statement. Every native change is
  marked `native:` in place and listed in its header.
- `src/engine/lens.rs`:
  - `Lens`: every `GlassLens` field, same meanings, units and defaults (optional fields are
    `Option`s that take the kit's default where they are read). Sub-types: `Droplet`, `Drop`,
    `Blob` (with `Neck`, `Fade`, `BlobMaterial`), `Outline`, `Refraction`, `Bezel`, `Reflection`,
    `Tune`, `LensGlow` (with `Halo`). Native additions: `lit: Option<Lit>` (the light of a press,
    which the web keeps in the engine), `near: Vec<Near>` (COHESION's neighbours), `cut` (a box cut
    out of the canvas: GlassPopup's `clip-path` while the surface is joined to its control).
  - `uniforms(&Lens, &Frame, set)`: `createEngine`'s `draw` uniform code, line by line.
    `Frame { dpr, viewport, pointer }`.
  - `aim_of`, `shine_of`, `mirror_of`, `mirror_shape_of`, `measure`, `near_values`, `cohere`:
    `aimOf`, `shineOf`, `mirrorOf`, `mirrorShapeOf`, COHESION's `measure`, `nearValues`, `cohere`.
  - GlassLayer's lenses: `Lens::button(w, h, ButtonPose, tint, tint_color, surface)` (clear),
    `Lens::tinted_button(..)`, `Lens::card(w, h, radius, tint, blur, surface)` (GlassCard's
    CARD_OPTICS, light and dark), `Lens::tint_for(surface)`. `ButtonPose { press, hover, scale }`
    is where GlassLayer's springs have the button; `scale` is the host's own, which the component
    applies with Freya's `.scale()` as the web writes CSS `scale` (`ButtonPose::held(w)`: all at rest pressed).
- `src/engine/constants.rs`: GLOW, GLOW_SMALL, GLOW_BRIEF, MORPH_GLOW, MORPH_GLOW_SMALL, MIRROR,
  LIGHT, COHESION, `cohesion_softness`, DESIGN_HEIGHT, exact; `Glow::tune(small, brief)` is
  `flashTune`. Also in lens.rs: PRESS_SCALE, HOVER_GROW, MAX_GROW_PX, AROUND_SCALE.
- `src/engine/glass.rs`:
  - `Lens::wrap(rect())`: a rect drawn as this lens. The canvas (`left`, `top`) is placed against
    the rect's top left, logical px.
  - `Glass` and `Glass::wrap` keep every field and compile unchanged. `Glass::to_lens(w, h, sx, sy)`
    maps it onto a clear button's lens: px lengths become design units (h / 120), `light / 0.55`
    is `strength`, `tint_amount` is the cover, `frost` the blur, `glow` × GLOW.amount at
    GLOW.reach × h, drop/blob/neck/fade/shift/stretch/inflate as before. Two defaults moved to the
    kit's button: `shadow` 0.18 → 0.066 (it is now GlassLens's `shadow`, which the old shader did
    not have), `frost` 0.6 → 0 (a clear button has no blur; with one, the frost branch would
    replace the bend and the colour split).
  - `set_pointer(Pointer)`: the cursor light's input (nothing sets it yet, see Unfinished).

## Where the port is not literal, and why

1. The pictures. The web paints the page into textures itself (drawDom). Natively the glass copies
   the region it reads out of the window's surface (one GPU copy: its canvas, and its surroundings
   when it mirrors) and makes the web's two pictures from it: the page under the canvas at device
   px (uBack), and the surroundings at AROUND_SCALE (0.5) texels per CSS px (uAround), reaching as
   far past the canvas as the web's. Past the window they are empty, so the shader reads the
   surface colour there, as the web does past what it painted.
   - Reading the surface, not the current layer, glass under an opacity layer still sees the page.
   - Freya paints in tree order: glass sees only what was painted before it. A later sibling is
     not in its backdrop, so it is not mirrored either (the web's Clear button mirrors the blue
     Save beside it; natively it does not). The glass's own children are drawn after it, which
     the web gets by leaving the host out of its picture.
2. `textureLod`. No mips in SkSL: each picture's mip chain is made as GL makes it (each level half
   the size, a 2 × 2 box, anchored at the picture's origin), one child shader per level, read
   bilinearly and mixed between the two levels either side (trilinear). Only the levels a frame
   reads are made (`top_levels`). Gaussian levels (what the wave port uses) were tried first: they
   are ~29% blurrier than mips and visibly weakened the mirror (red off by up to 46 levels on the
   rim); with real mip chains the rim matches the web to the level.
3. `frosted()`: the web gathers 32 taps of a mip; natively one reading of a Gaussian of the same
   deviation made beforehand (uFrostPic), or of the levels for another deviation (a blob's own
   frost, `frostEdge` ≠ 1). `frostedRadial` (the card's frost) is literal: 32 taps, each bent and
   masked.
4. `fwidth(dist)`: worked out from the next pixel across and down (a forward difference), only
   within 4 px of the edge, where it is read; one device px elsewhere. A constant left the
   rounded corners up to 19 levels off the web; this brings them to 1–3.
5. Web-only savings gone: uFrostPass / uFrostPic second pass, uBackSkip, `refraction.part`,
   `shownOf` scissoring, the 120/400 ms picture caches. Natively the pictures are made every frame.
6. `uFront` (labels painted into a lens's front layer): the element's children are drawn over the
   glass by Freya, so the front layer is empty and left out.
7. SkSL itself: no array initialisers (nearT, nearD are vec4s); a uniform array is indexed only by
   a loop's index (`nearBox(i, p)` written out in place); `refract` is a built-in (the local is
   `refraction`); `gl_FragCoord` is `xy` (the shader is drawn in canvas px, top row first, so no flip).
8. The engine's state that fills uniforms comes in on the lens: `glow` (the web's `m.glow ??
   flashOf(v)`), `lit` (for `shineOf`), `near` (from `cohere`), the pointer (`set_pointer`).
9. `dpr` is the window's own (the web caps it at 2).

## Verified

- `cargo build --all-targets`: no warnings. `cargo test --lib`: 50 pass. New tests:
  `shader_compiles`; `uniforms_fill_the_shader` (every uniform the shader has is set, every one set
  exists and fits); `button_at_rest_matches_the_ts`, `press_light_matches_the_ts`,
  `card_matches_the_ts` (uniform values worked out by hand from engine.ts and glass-layer.tsx);
  `two_buttons_side_by_side_melt` (cohere/nearValues); `levels_follow_what_is_read`;
  `glass_maps_onto_a_lens`.
- Against the web itself: the docs site (scratchpad `lg/`, `vite dev`) rendered in headless Chrome
  (SwiftShader WebGL2, 1 device px per CSS px, dark theme), and the same scenes rebuilt natively
  at the same sizes and places (headless `freya-testing`). Error per pixel, max over RGB, of 255:
  - Button props demo, Clear (tint 0.6) button's end: mean 0.13, max 2.
  - Tinted Save / Delete: mean 0.4 / 0.3 (Tailwind 4 colours: #155dfc, #ec003f).
  - Tint row over orange discs (0, 0.25, 0.5, 0.75, 1): mean 0.5–1.2 over each button, labels
    masked; the rim column matches to the level.
  - Card demo (reduced motion, so the pills stand still), two dark cards, text-free regions:
    top rim mean 0.12 (max 2), corners max 1–3, frosted interior mean 0.6–1.3.
  - Held press on the Play button (CDP: mouse held 1.5 s; native: `ButtonPose::held`, GLOW at the
    small-control reach, LIGHT full): same brightening across the glass, within ~7 levels inside
    (visual and per-pixel along a row; the web's host is CSS-scaled, so not a strict diff).
  - Light-page scene (grid + clear button, frosted card over pills, tinted, pressed) and the
    existing components through `Glass` (Button, large, tinted, Card, Tabs, Badge): look right.
- GPU path: an offscreen GL surface (see Performance) draws the same as raster.

## Performance

The locked session presents no frames (a window got one frame in 10 s), so frame times were taken
offscreen: a hidden window's GL context, a 960 × 640 Skia GPU surface, the backdrop and the glass
elements rendered through `ElementExt::render`, flushed and waited for (`SyncCpu::Yes`) every frame.
Medians over 130 frames, this machine's GPU:

| Frame | median | p95 |
| --- | ---: | ---: |
| backdrop only | 0.09 ms | 0.24 ms |
| + 12 clear buttons (100 × 44, mirroring) | 2.2 ms | 4.6 ms |
| + 24 clear buttons | 2.6 ms | 3.1 ms |
| + 24 tinted buttons | 0.36 ms | 0.60 ms |
| + 2 frosted cards (1280 × 1000 window) | 0.72 ms | 0.87 ms |

Per glass per frame: one surface copy, the pictures and their levels (small surfaces), one
shader draw. Tinted glass copies nothing. CPU raster (freya-testing) is far slower (≈140 ms for
the 11-glass scene: Skia interprets SkSL per pixel on the CPU) and is not the target.
To time it in a real window once the screen is unlocked: scratchpad `shot_glass`, `cargo run --bin perf`
(`SCENE=dark`, `GLASS=n`, `NOGLASS=1`).

## Unfinished

- The engine's runtime: the springs of a press and of LIGHT (`stepFlash`, `stepLight`), `flashOf`,
  the pointer and its mix (`set_pointer` exists, nothing feeds it: no rim leans to the cursor yet),
  and a registry of buttons on screen that runs `cohere` each frame and fills `Lens::near`.
- Components still use `Glass` (mapped onto a lens); they can move to `Lens::button`,
  `Lens::card` … one at a time. GlassPopup's notes (docs/notes/popup-shader-inputs.md) items 1–9
  are all on `Lens`; item 10 is `Lens::cut`.
- A later sibling is not in a glass's backdrop (Freya's paint order), so it is not mirrored.
- Not checked: dpr 2 against the web (dpr 1 only), the bezel bend, droplet rows and cohesion
  against web frames (their uniforms are tested, the shader code is the web's).

## Harness (scratchpad, not in the crate)

`<scratchpad>/`: `shot_glass/` (headless
scenes `SCENE=dark|card|components|`(light), `bin/perf.rs`, `bin/gpubench.rs`), `web/` (the web's
frames), `press.mjs` (held press over CDP), `cmp*.py` (diffs).
