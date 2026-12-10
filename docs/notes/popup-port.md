# GlassPopup port (glass-popup.tsx and Select, Dropdown Menu, Popover, Menu)

Code: `src/components/popup.rs` (the motion, `createMorph`, and the component), `select.rs`,
`dropdown_menu.rs`, `popover.rs`, `menu.rs`. Demo: `examples/popup.rs` (the four docs demos).

## The glass: one `Lens` per canvas, as the web

The web draws one shape on two canvases, and `popup.rs` does the same with `Lens::wrap`:

| Web | Native |
| --- | --- |
| Trigger canvas: `lensFor(box, s, 0)` + `reflection` + `blob` (unless parted), `clip-path: inset(seam ± 1)` while joined | Lens on the control's rect, canvas `trigger_box`. The inset clip is a 1 px-larger `Overflow::Clip` wrapper (`SEAM_OVERLAP`) |
| Popup canvas: `lensFor(box, s, parted ? 1 : morph ? card : 0)` + `alone` once parted, `clip-path: path(evenodd, box − seam)` while joined | Lens on the content box's rect, canvas `panel_box`, `Lens::cut` = the control's box (a Difference clip) |
| `blob.material = surfaceGlass()` | `BlobMaterial` (frost 0.6, blur 10.25, bend 12 / 0.7, hairline 0.3 px at 79% white, colour black, saturation 1.5) |
| `strength: 1 − card`, `tune.fresnel: 1 − card`, card border | same fields |
| `glow: s.lit` with `halo: { around: 'blob', amount: out × spill }` while joined; seen from the card's centre with `around: 'body'` once parted; no halo on a growing surface | `LensGlow` with `Halo` |
| `data-glass-card-shadow` (`0 22px 55px oklch(0 0 0 / .34)`, opacity `out`) | a rect with Freya's shadow at the blob's box, after the glass (Freya clips a shadow to outside its box, as CSS does, and the glass does not see it) |
| `SURFACE_CARD` (submenu) | `surface_card`: `Lens::card` with the same overrides |

Not literal:
- `Grow`: the web draws the growing shape on both canvases, each on its side of the control's box,
  with the same lens; here the control's canvas (sized like the popup's) draws it whole. Same shape,
  same material, same place beneath the label.
- `readColours`: the page under the popup is the docs' dark tile, a constant (`SURFACE`). A light
  page and `data-glass-fill` (a control in its own colour) are not ported.
- LIGHT (the engine's white light under a held press, `Lens::lit`, `lightOf`) is the engine's
  runtime and is not stepped yet; GLOW (the button's light, carried by the popup) is.
- No blur on labels and content (Freya has no CSS `filter` on text): `MENU.labelBlur`,
  `MENU.contentBlur`, `MORPH.contentBlur` are not ported; nor the light's brightening of the
  content on a morphing surface (`CONTENT_GLOW`, `--glass-lit`).
- Keyboard: Escape closes; the instant open/close of a key press (`byKey`), the `quick` tempo and
  the pull of a held press (PULL) are not ported.
- While shut, the content stays laid out (to be measured) on a layer under the control; on the
  web it is not on the page.

## Verified

`cargo build` (lib and all examples): no warnings. `cargo test --lib`: 50 pass, 5 of them the
popup's maths (the neck thins then snaps and the card takes over; options arrive in a queue;
closing plays the opening back; a morph lands on its box; a menu grows out and back; `fit_in`).

Frames: the session is locked, so PrintWindow returns blank windows. The real `examples/popup.rs`
was rendered headless with `freya-testing` and a virtual cursor (scratchpad `shot/`, stepped by
frame: each CPU-raster frame advances the motion 1/30 s), with the new shader:
- Select: a press lights the control; released, one glass swells out with a neck that flares,
  thins and snaps (frames 4–7), the press light covering the surface; parted, the card is frosted
  with its white hairline and the control keeps its lit rim. The page just outside the frosted
  card is sharp (the frost-edge fix).
- Popover: a press light, the round surface lit as it grows, settling into the card; closing,
  content first, the surface back into the button, the label back letter by letter.
- Menu: pours down from the round button and lands as a card with its hairline; the submenu card
  has the same glass.
- Earlier (before the switch, same motion): hover, press, pick, outside press, submenu hover.

Not checked: a real (GPU) window; frame times; an upward stretch; a light page.
