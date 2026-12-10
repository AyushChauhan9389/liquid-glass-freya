# Tabs, Dialog, Accordion

Files: `src/components/tabs.rs`, `dialog.rs`, `accordion.rs`; examples `tabs.rs`, `dialog.rs`,
`accordion.rs` (the docs demos). Written first line by line, then under the "reference, not
code" rule: same look and timings, the simplest native way, nothing runs while nothing moves.

## Tabs (glass-tabs.tsx, glass-lens.tsx)

API: `GlassTabs::new(items, on_select)` (items: `&str` or `GlassTab::new(label).icon(..).disabled()`),
`.selected(i)`, `.none_selected()`, `.item_width(px)` (fixed width; left out each option is as
wide as its label, as on the web), `.size(GlassTabsSize::{Sm, Md, Lg})`, `.dark()`,
`.look(GlassTabsLook { .. })` (your own control: glass-tabs-custom), `.a11y_name(..)`.

- The lens's motion (`Travel`) is glass-lens.tsx's: slide (SPRINGS.slide), drag (SPRINGS.drag),
  clear while travelling (6 % rule), swell 12 % / 35 %, the bud when glass appears apart from the
  selection (HOLD 100 ms, GRACE 80 ms, the highlight's 140 ms fade), the soft light as it lands
  (runtime `Flash`, brief) and the press light (runtime `PressLight`).
- The web paints the labels into the lens's two pictures. Natively: two copies of the labels cut
  to the lens's box, one under the glass in the colour each shows through the clear lens (the
  contrast rule, `through`), one over it in the selected colour at `frost` opacity (uFront × uFrost).
- The highlight is sized from the measured option (an absolute child sits inside its parent's padding).
- Not ported: the labels' 200 ms colour transition (instant), the demo's NumberFlow roll.

## Dialog (glass-dialog.tsx)

API: `GlassDialog::new(open).width(px).child(..)` as before; `.alert()`, `.inline()`, `.dim(0–1)`,
`.glass(tint, blur)`. Parts: `GlassDialog::title`, `::description`, `::icon`, `::footer([..])`,
`::footer_stacked(bool, [..])`, and `GlassDialogClose::new(label).solid() / .destructive().on_press(..)`.
The trigger is any GlassButton that sets `open`.

- Pane: `surface_card` (the same glass as GlassPopup's surfaces: PANE / PANE_DARK), 448 px (alert
  320), corners 38, padding 23 / 22 / 14, gap 16, the title, message, icon and footer at the
  web's sizes; Apple's blue and red for solid and destructive answers.
- Motion: in, scale 0.92 → 1 on the web's `linear(…)` points over 0.6 s and opacity over 0.2 s
  ease-out; out, scale 0.97 and opacity 0 over 0.15 s (cubic-bezier(0.23, 1, 0.32, 1)). The glass
  grows about its middle by sizing the lens (not a canvas transform); the content is scaled.
- The dim lies outside the pane only (a shadow spread around the pane's box), so the glass sees
  the page undimmed as on the web (the web's dim is `data-glass-skip`). The pane's own shadow
  (0 28 70 / 0.16) the same way.
- Escape and Command-Period close; a press outside closes (not an alert's).
- Not ported: the focus trap and focus return; the light where a Close press lands
  (`data-glass-pick`); two answers that do not fit side by side wrap on the web (use
  `footer_stacked(true, ..)`); reopened while it sinks it rises from 92 % again; `createConfirm`
  (the caller keeps the answer in its own state, as the alert demo does).

## Accordion (glass-accordion.tsx)

API: `GlassAccordion::new([(title, text)..]).width(px)` as before; `.tiles()`, `.open(i)`
(defaultValue), `.bounce(bool)`, `.no_controls()`.

- Pills: each a GlassLayer (swell off, the surface glass OPTICS / DARK, tint 0.6, blur 10.25),
  width and height tweened together over 0.45 s on cubic-bezier(0.645, 0.045, 0.355, 1), shortened
  when turned back half way (`head`); the label leaves in 150 ms (a tenth smaller) and returns
  over 300 ms 200 ms in; the content arrives over 400 ms, rising 16 px, 150 ms in, and leaves in
  150 ms; the card is cut to the pill's shape while it grows; a pill that opens is lit softly
  (`light`). Up / down / close buttons fade and grow in while a card is open; Escape closes.
- Tiles: each a GlassLayer; height, space above and below and corners on the web's spring
  (stiffness 300, damping 20, or 35 without bounce; mass 1, 0.25 ms slices); closed tiles overlap
  1 px; the chevron turns over; the answer clears over 0.3 s (opacity); a tile that opens is lit.
- Not ported: `quick` tempo; `multiple` and `collapsible={false}`; focus following the card; the
  answer's 2 px blur (Freya has no blur on text); the 1 px shadow under each piece; the controls
  are GlassButton `Md` (40 px) where the web's disc is 36.

## Verified

`cargo build --all-targets`: no warnings. `cargo test --lib`: all pass (Tabs: travel and landing,
held press and drag, a press that chooses nothing; Dialog: rise past the size, sink in 0.15 s;
Accordion: a pill's tween and its turn back, a tile's spring past its height).

Frames (headless `freya-testing` with a virtual cursor; the session is locked, so no window
captures; scratchpad `shot/`):
- Tabs: Week → Year travels clear, bending and magnifying the labels it passes, the label under
  it white and cut to the lens, landing on the highlight; a held press grows glass under the press
  while the highlight fades, a drag carries it to Month and selects; the custom control's
  rounded-rectangle lens travels and lands white.
- Dialog: the pane rises over the dimmed page, bends and frosts what is under it, sinks on an
  outside press; the alert does not close on an outside press; the inline dialog dims and opens
  inside its frame only.
- Accordion: a pill grows from its label into its card while the others make room, the arrows
  step from card to card; a tile steps away from the block, rounds its corners, springs open, and
  the open one closes back into the block.

Not checked: a real GPU window, against the web site's own frames (pixel diffs), light pages.
