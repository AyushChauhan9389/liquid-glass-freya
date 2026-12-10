# Shader inputs the popup needs from the engine

What `src/components/popup.rs` (the port of `glass-popup.tsx`) needs from the native glass shader
and `Glass` to stop approximating. Line numbers are in the web kit's
`src/components/liquid-glass/engine.ts` ("engine") and `glass-popup.tsx` ("popup"). Values are the
popup's on the dark page.

Today the popup stands in for items 1–3 with two glasses split at the control's edge: the
control's glass (`Glass` with `blob`) draws inside the control's box, and a second glass with the
card's frost, tint and bend, clipped to below that edge, draws the rest of the same melted shape.

## 1. `uBlobMat`: the blob's own glass (frost, blur, bend)

- Meaning: inside one melted shape, the blob (the surface) wears its own glass. It switches in by
  `own`, which is 0 within about 8 px of the control's body and 1 beyond.
- engine 934: `uniform vec4 uBlobMat;`
- engine 1314: `if (uBlobShape.y > 0.0) lit = 1.0 - smoothstep(-2.0, 8.0, bodyRect(local - vec2(uBodyX, 0.0), uCorners));`
- engine 1316: `float own = (1.0 - lit) * uBlobLine.z;`
- engine 1317–1320:
  `frostCover = mix(uFrost, uBlobMat.x, own)`,
  `frostBlur = mix(uFrostBlur, uBlobMat.y, own)`,
  `bendCurve = mix(uBendCurve, uBlobMat.z, own)`,
  `edgeBand = mix(uEdgeBand, uBlobMat.w, own)`
- engine 2608: `set('uBlobMat', clamp(mat?.frost ?? 0), Math.max(0, mat?.blur ?? 0) / unit, Math.max(0.05, mat?.bendCurve ?? 1.6), 0.35 * Math.max(0.05, mat?.bendDepth ?? 1))`
- popup: `surfaceGlass()` 533–543, passed as `blob.material` at 621 (stretch), 648 (morph), 693 (grow).
- Values: frost 0.6 (`CARD.darkTint`), blur 10.25 px, bendCurve 12, bendDepth 0.7 (`CARD`, popup 76).

## 2. `uBlobLook`: the blob's tint colour and saturation

- Meaning: the blob's tint colour and saturation, mixed in by the same `own`.
- engine 936: `uniform vec4 uBlobLook;`
- engine 1430: `float vivid = mix(uSaturation, uBlobLook.w, own);`
- engine 1450: `glass = mix(glass, mix(uColor, uBlobLook.rgb, own), frostCover * step(0.5, uTextured));`
- engine 2610–2612: `const look = mat?.color ?? m.color` and
  `set('uBlobLook', look[0], look[1], look[2], Math.max(0, mat?.saturation ?? m.tune?.saturation ?? 1))`
- popup: `surfaceGlass()` 540–541 (`color: cardTint`, `saturation: CARD.saturation`).
- Values: tint black (`CARD.dark`), saturation 1.5.

## 3. `uBlobLine`: the blob's hairline, and whether it has a material at all

- Meaning: x = hairline width, y = alpha, z = the blob has its own material (1/0),
  w = shade (0 black, 1 white). With a material, the rim light reads the body alone.
- engine 935: `uniform vec4 uBlobLine;`
- engine 1077: `return uBlobShape.y > 0.0 && uBlobLine.z > 0.5 ? bodyShape(p) : shape(p);`
- engine 1596: `glass = mix(glass, vec3(uBlobLine.w), smoothstep(-uBlobLine.x - aa, -uBlobLine.x + aa, dist) * uBlobLine.y * own);`
- engine 2609: `set('uBlobLine', Math.max(0, mat?.borderWidth ?? 0) / unit, clamp(mat?.borderAlpha ?? 0), mat ? 1 : 0, clamp(mat?.borderShade ?? 1))`
- popup: `surfaceGlass()` 538–542 (`borderAlpha`, `borderWidth`, `borderShade`); `LINE` at 80.
- Values: width 0.3 px; white at 79% on dark (`LINE.darkAlpha`), black at 8% on light (`LINE.alpha`).

## 4. `uBorder`, `uBorderWidth`, `uBorderAlpha`: hairline on the whole lens

- Meaning: the card alone (and the `SURFACE_CARD` submenu card) draws its edge with this line
  instead of a rim light.
- engine 919–920: `uniform vec3 uSurface, uColor, uBorder;` and `uniform float uBorderWidth, uBorderAlpha;`
- engine 1170–1172: `lineColor = uBorder; lineAlpha = step(1e-4, uBorderWidth) * uBorderAlpha; lineWidth = uBorderWidth;`
- engine 2644: `set('uBorder', ...(m.border ?? m.color))`
- engine 2647: `set('uBorderWidth', m.border ? (Math.max(0, m.borderWidth ?? 1) + outlined) / unit : 0)`
- engine 2650: `set('uBorderAlpha', clamp(m.borderAlpha ?? 1))`
- popup `lensFor` 858–860: `border: card > 0 ? (lightTone ? [0, 0, 0] : [1, 1, 1]) : undefined`,
  `borderAlpha: card > 0 ? card * (lightTone ? LINE.alpha : LINE.darkAlpha) : undefined`,
  `borderWidth: card > 0 ? LINE.width : undefined`.
- popup `SURFACE_CARD` 85–99 (the submenu card's optics).
- Values: white, 0.79 × card, 0.3 px. Native stand-in: `light` dimmed to 0.12.

## 5. `uRim`, `uCaustic`, `uFresnel`: strength and Fresnel

- Meaning: the control's lit rim fades into the unlit card. `strength = 1 - card` scales rim,
  caustic and shadow; `fresnel = 1 - card` scales the Fresnel term.
- engine 916: `uniform float uRim, uCaustic, uInner, uTopRefl, uTopBase, uRimWidth, uFresnel;`
- engine 1544: `glass += rimCol * (rimLine * rimDir * uRim + fresnel * front * uFresnel * step(0.001, uRim)) * lit;`
- engine 2615: `set('uRim', 0.55 * m.strength * (k.rim ?? 1))`
- engine 2616: `set('uCaustic', 0.08 * m.strength * (k.caustic ?? 1))`
- engine 2621: `set('uFresnel', 0.02 * (k.fresnel ?? 1))`
- popup `lensFor` 851–856: `shadow: 0.12 * lerp(0.55, 1, s.t)`, `shadowSoftness: 34 * lerp(0.6, 1, s.t)`,
  `shadowOffset: 22 * lerp(0.5, 1, s.t)`, `strength: 1 - card`,
  `tune: { bendCurve: lerp(1.6, CARD.bendCurve, card), bendDepth: lerp(1, CARD.bendDepth, card), saturation: lerp(1, CARD.saturation, card), frostEdge: CARD.frostEdge, fresnel: 1 - card }`.
- Native stand-in: `light: lerp(0.55, 0.12, card)`, `shadow: 0.12 * lerp(0.55, 1, t) * (1 - card)`.

## 6. `uFrostMix`, `uFrostEdge`: frost that lets the sharp page through, heavier at the rim

- Meaning: `frostMix` 0.89 lets 11% of the sharp, bent page show through the frost; `frostEdge`
  1.15 makes the blur heavier towards the rim.
- engine 925–926: `uniform float … uFrost, uFrostBlur, uFrostMix;` and `uniform float uFrostEdge, uSaturation, uBendCurve, uEdgeBand;`
- engine 1420: `frost = mix(frosted(at + bend, frostBlur * mix(1.0, uFrostEdge, pow(bendEdge, 1.3))), frost, deep);`
- engine 1425: `glass = uFrostMix < 1.0 ? mix(bent(at, bend, split, lod), frost, uFrostMix) : frost;`
- popup `lensFor` 950–957: `refract: 44, magnify: 0, dispersion: lerp(0.12, 0, card), blurCenter: 0.35, blurEdge: 2.2, frost: lerp(cover, cardCover, card), blur: CARD.blur * card, blurMix: CARD.frostMix`;
  856 `frostEdge: CARD.frostEdge`.
- Values: frostMix 0.89, frostEdge 1.15 (`CARD`, popup 76). Native now: full blur, no sharp mix.

## 7. `uGlow`: the press light's centre, reach and amount

- Meaning: centre, reach `r` (it grows with the surface until it covers it) and amount. Applied as
  a brightening `L^(1 / (1 + glow))`, not a white overlay.
- engine 930: `uniform vec4 uGlow;`
- engine 1267–1269: `if (uGlow.w > 0.0) { vec2 gd = (local - uGlow.xy) / max(uGlow.z, 1.0); glowAt = uGlow.w * exp(-dot(gd, gd));`
- engine 1568–1571: `float glassL = max(dot(glass, vec3(0.2126, 0.7152, 0.0722)), 1e-4); float glowHere = glowAt * mix(uGlowBlob, 1.0, lit); … glass *= pow(glassL, 1.0 / (1.0 + glowHere)) / glassL;`
- engine 2655: `set('uGlow', (glow?.x ?? 0) / unit, (glow?.y ?? 0) / unit, (glow?.r ?? 0) / unit, Math.max(0, glow?.amount ?? 0))`
- popup `measure` 717–728: `lit.x`, `lit.y`, `lit.r`, `lit.amount` (from `GLOW`/`GLOW_SMALL`/`MORPH_GLOW`, engine 362–461).
- Values: amount up to 3.55 × stack (3, or 3.5 morphing); reach 1.65 + 3 × spread × the control's
  height, growing to 2 × 0.9 × the surface's half-diagonal while it opens.
- Native now: `glow` 0..1 at a fixed reach of `hb.y * 1.6`, as a +0.28 white wash. `Shape::lit` in
  popup.rs already carries `r` and `amount` to pass straight through.

## 8. `uGlowHalo`: the light spilling past the edge

- Meaning: x = whether it spills and around what (0 none, 1 the body, 2 the blob), y = how much.
  The spill brightens the page just outside the glass.
- engine 931: `uniform vec2 uGlowHalo;`
- engine 1270–1279: `if (uGlowHalo.x > 0.5) { float edgeDist = uGlowHalo.x > 1.5 ? roundRect(local - uBlob.xy, uBlob.zw, uBlobShape.x) : bodyRect(local - vec2(uBodyX, 0.0), uCorners); float halo = glowAt * uGlowHalo.y * exp(-max(edgeDist, 0.0) / 28.0) * smoothstep(0.0, 14.0, border); … outsideCol = vec4(uSurface / max(pageMax, 1e-3) * cover, cover + outsideCol.a * (1.0 - cover)); }`
- engine 2656: `set('uGlowHalo', glow?.halo ? (glow.halo.around === 'blob' && blob ? 2 : 1) : 0, clamp(glow?.halo?.amount ?? 0))`
- popup 865: `halo: { around: 'blob', amount: s.out * s.lit.spill }` while joined;
  popup 1527: `halo: { around: 'body', amount: s.out * s.lit.spill }` on the card alone;
  popup 985: `halo: undefined` on a growing surface.
- Values: `spill` = `GLOW.halo` = 0.35, × how far the surface sticks out (`out`, 0–1).

## 9. `uGlowBlob`: how much of the light the blob takes

- Meaning: 1 when the press opens the surface or is a choice in the list; 0 keeps a light pressed
  on the control off the surface.
- engine 932: `uniform float uGlowBlob;`
- engine 1569: `float glowHere = glowAt * mix(uGlowBlob, 1.0, lit);`
- engine 2657: `set('uGlowBlob', clamp(glow?.blob ?? 1))`
- popup 725: `blob: glowWide || glowList ? 1 : 0`.

## 10. The surface's cut-out (a clip, not a uniform)

- Meaning: while joined, the surface's glass draws everything except the control's box (even-odd).
  Natively an intersecting rect clip below the control's edge stands in for it, which is only right
  for a surface straight below (or above) the control. A `Glass` field such as `cut: Option<Rect>`
  (a `ClipOp::Difference` in `draw_glass`) would make it literal.
- popup 1497–1500: `const x0 = s.seam.left - L; const y0 = s.seam.top - T; write(canvas, 'clip-path', s.parted || s.morph ? '' : \`path(evenodd,"M0 0H${box.W}V${box.H}H0Z M${x0} ${y0}H${s.seam.right - L}V${s.seam.bottom - T}H${x0}Z")\`)`
- The control's own side, popup 1290–1297, is the inverse: an inset of its box plus `SEAM_OVERLAP`
  (1 px, popup 103). That one is already literal natively (`Overflow::Clip`).

## Not a shader input

The blur on labels and content (`MENU.labelBlur` 3, `MENU.contentBlur` 6, `MORPH.contentBlur` 5.5;
popup 776, 785, 826) is a CSS `filter` on text, which Freya does not have.
