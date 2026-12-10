# Controls port: RangeSlider, Switch, Checkbox

Source: `controls/RangeSlider.tsx`, `Switch.tsx`, `Checkbox.tsx`, `Icon.tsx`, `glass/{runtime,physics,draw,tokens}.ts`.
Rust: `src/controls/`.

| Web | Rust |
| --- | --- |
| glass/runtime.ts (FRAGMENT, uniforms, pointer light, cursor light) | controls/runtime.rs |
| glass/physics.ts | controls/physics.rs |
| glass/draw.ts | controls/draw.rs |
| glass/tokens.ts | controls/tokens.rs |
| Icon.tsx | controls/icon.rs (on the engine's `StrokeIcon`) |
| RangeSlider.tsx / Switch.tsx / Checkbox.tsx (+ `useGlassCap`) | controls/range_slider.rs / switch.rs / checkbox.rs |

## API

```rust
use liquid_glass::controls::{RangeSlider, Switch, Checkbox, IconName, CheckboxShape, GlassTheme};

RangeSlider::new().label("Brightness").value(v).on_change(move |v| s.set(v))
    .start_icon(IconName::Moon).end_icon(IconName::Sun)
    // also: min max step theme color size(SliderSize) show_value rest_frost refraction dispersion
    // rim_intensity magnification motion_stretch motion_smoothing press_speed press_bounce surface width
Switch::new().label("Notifications").description("Banners and sounds").checked(on).on_change(..)
    // also: theme color size(SwitchSize) label_side(LabelSide) disabled lens_scale refraction knob_bounce surface
Checkbox::new().label("Remember this device").checked(on).on_change(..)
    // also: description theme color shape(CheckboxShape) size(CheckboxSize) disabled swell surface
```

Defaults are the web's (`label` "Volume" / "Notifications" / "Remember this device", Checkbox `checked` true, and so on). An empty label hides it. `surface(Color)` is the web's `--glass-surface`: what the glass bends where nothing is drawn. Leave it out and the theme's surface is used. The example passes the tile colour.

`GlassSlider::new(f).value(v).width(w)`, `GlassSwitch::new(state)` and `GlassCheckbox::new(state, label).circle()` keep their signatures. They are now thin wrappers over the ports. GlassSlider and GlassSwitch have no label, because the gallery draws its own.

`Switch` and `Checkbox` share names with Freya's prelude. With `use freya::prelude::*`, import them explicitly from `liquid_glass::controls`.

## How it is drawn, and why

The web does not refract the page. Each control paints its own `bg` layer (the track or the box) into a canvas, uploads it with mipmaps, and runs FRAGMENT over the control's canvas. Where nothing is painted, the shader sees `uSurface`. So the port does the same, natively:

- One custom element per control (`GlassCanvas`, a rect wrapped like `engine/glass.rs`). It is placed where the web's absolute `<canvas>` sits, including the margins, and lets pointer events through.
- The layer is painted with Skia into an offscreen surface. Its mip chain is built the way `generateMipmap` builds one (each level halved, a 2 × 2 box filter). Both are made again only when the layer changes.
- FRAGMENT, in SkSL, is drawn into an offscreen picture, and that picture is drawn at the element's place. If a frame is unchanged, only the picture is drawn again, without running the shader. The web's canvas keeps its last picture the same way.

There is no backdrop filter, because the web reads no backdrop. This approach is also the fast one: a control at rest costs one image draw.

## Where the port is not literal

Shader (runtime.rs FRAGMENT):
- `textureLod`: six mip levels are bound as child shaders, and `backLod` mixes the two levels around `lod` (LINEAR_MIPMAP_LINEAR). A `lod` above 5 is clamped to 5. These controls reach about 4.1 at most.
- `fwidth(dist)` becomes `(|sdfDir.x| / uStretch.x + |sdfDir.y| / uStretch.y) / uUnit`. This is the field's change over one device pixel, worked out analytically.
- Two `pow(x, 2.0)` calls whose base can be negative are written as `x * x`. GLSL leaves a negative base undefined, and GPUs fold it to `x * x`. Skia's CPU backend would give NaN.
- `normalize(0)`: on the box's exact diagonal the field has no slope. The web's pixels miss that diagonal because of float rounding; the native ones hit it, which drew two dark dots in each checkbox. It now gives zero there.
- The `Lens` uniform block is plain uniforms. `vUv` is worked out from the pixel's position. `uFront` is a clear shader, because none of the three controls paints a foreground.

Runtime:
- The device pixel ratio is Freya's scale factor. The web caps it at 2.
- Cursor light: aim (in half-degree steps) and fade-in are ported. There is no fade-out when the pointer leaves the window, because Freya has no window-leave event. The fade runs per control; a control mounted after the pointer has moved starts lit.
- Pointer light: only a press that starts on the control can light it. On the web, a press anywhere that is dragged onto the control can light it too.
- There is no reduced-motion path, because Freya exposes no such preference.
- There is no IntersectionObserver or theme MutationObserver. Freya renders what is on screen, and the theme is a prop.

Components:
- UI SDK behaviour, written by hand: slider keys (arrows step, Shift or Page Up/Down a tenth, Home/End), Space/Enter toggle the switch, Space toggles the checkbox, and a press on a label toggles its control. There are no hidden form inputs (`name`) and no `pointercancel` restore, since native has no scroll steal.
- Focus ring: a 2 px `#3291FF` ring drawn on keyboard focus at the web's offset (slider 4, switch and checkbox 2).
- Labels use Freya's default font, not Geist. There is no `tabular-nums`. The checkbox label uses Freya's line height, not `leading-5`. The row is centred when there is no description and top-aligned when there is one, which is what `items-start` + `min-h` + `justify-center` produce. (Freya's `min_height` on that column came out as min + content.)
- Labels and icons are lifted with `.layer(1)`, because the canvas, deeper in the tree, would otherwise paint over them. On the web, the icons are `z-10` and the labels are positioned after the canvas.
- Theme defaults to dark (`GlassTheme::Dark`), because there is no page theme to follow.
- `physics.ts` `HOVER_X`/`HOVER_Y` and `refractionMap.ts` are not ported: none of the three uses them.

## Verified

- `cargo test --lib`: 50 pass. That includes 12 new tests. They cover `stepSpring` against its closed form, the press spring overshooting and settling, `pressedLens` at rest, held and overshooting, the slider lens inset and lead, squash and stretch, the switch swelling as it crosses, release rules (tap, flick, drag past half), the checkbox cap's overhang, radius, rest bend and swell, light aim in half-degree steps, press light placement and fade, the shader compiling with all 32 uniforms and 7 children, and every icon path parsing.
- `cargo build` (lib and all examples): no warnings from these files.
- Headless frames (freya-testing, harness in scratchpad `shot_controls/`), dark page:
  - Slider at rest is a white pill. Pressed, it opens (the frost clears). Held, it is a clear lens that bends the track and fill, with rim light, inner shading and a shadow. Dragged, it lags the value and stretches. Let go, it closes back to a pill. A click on the track jumps the value, and the lens springs over.
  - Switch mid-flip: the knob swells into clear glass while the fill fades, then settles as a pill on the other side. Dragged, it follows the pointer swollen, and a release past half goes to that side.
  - Checkbox pressed: the cap swells. When unticked, the check undraws as the fill fades. When ticked again, it draws back in.

## Unfinished / to know

- `src/components/shared.rs`: `ACCENT`, `lerp` and `mix` are now unused (only the old slider, switch and checkbox used them), so the lib has 3 dead-code warnings. That file is outside my edit list. Delete those three items.
- Keyboard paths (keys, key light, focus ring) are not exercised by the harness, which has no key steps.
- The light theme compiles and uses the web's tokens, but was not shot.
- No side-by-side pixel comparison with the web build (no browser available): frames were judged by eye.
