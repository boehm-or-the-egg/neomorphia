# 03 · Depth

Depth is the material of Neomorphia. It is also where most attempts at "neumorphism" go wrong, so this file is strict.

## The light
- One light, top left. Highlight = pure white. Shade = `rgb(150, 155, 162)`: the material's own cool shade, a hair cooler
  than the canvas. Never black, never a warm brown, never a coloured glow.
- Two layers per height: a highlight offset up-left and a shade offset down-right (slightly further down than right, as a
  light from above casts).

## The four heights

| Height | Layers (dx, dy, blur, colour, alpha) | Used for |
|---|---|---|
| `inset` | inset (2, 2, 5, shade, .30), inset (−2, −2, 4, white, .85) | wells, tracks, channels, toggle track, the active chip, a pressed button, a cell pressed in |
| `low` | (−2, −2, 5, white, .85), (2, 3, 7, shade, .30) | cells, the selected segment, chips, knobs, a receded island |
| `lift` | (−4, −4, 10, white, .85), (4, 6, 13, shade, .32) | a selected cell |
| `raised` | (−8, −8, 20, white, .80), (8, 10, 22, shade, .28) | islands, the hero's body, popovers |

CSS: `var(--nm-inset)`, `var(--nm-low)`, `var(--nm-lift)`, `var(--nm-raised)` (adapters/css/tokens.css).

## Rules
1. **Same colour, different height.** A raised element has the canvas colour (islands) or one step lighter (`cap`, for
   movable things). Never darker. A sunk element has the translucent `well` floor plus the inset pair.
2. **Contrast between heights is small on purpose.** The shadow alphas above are the ceiling. If a height does not read,
   fix spacing or add a second cue (L9). Do not darken the shade.
3. **Height changes are cross-fades.** `low` → `lift` and `raised` → `low` animate opacity between two shadow states with
   `base` (120 ms). Never animate blur radius or offset frame by frame on a software renderer.
4. **Press is instant.** Going in (to `inset`) is `now` (0 ms). Coming back out is `quick` (90 ms).
5. **Outer shadows are cut out under the body.** A translucent element must not show its own shadow through itself.
6. **Nested radius.** A child inside a padded parent has radius = parent radius − padding (a segment of radius 5 inside an
   8 px track with 3 px padding). Round things are fully round.
7. **Dark objects do not glow.** A dark element on the light canvas (the instrument screen, a dark device) casts a soft
   shade only, no white highlight fringe. Give it the `low` pair plus an inner shadow `inset 2 2 5 rgba(0,0,0,.6)`.

## On renderers without blur
Bake each (height, radius) pair once at start-up as a nine-slice picture and stretch it. `adapters/rust/bake.rs` does this
with no dependencies (three box passes per axis ≈ Gaussian within 3 %; all pictures in under 10 ms). Bake at 1x and 2x
(or at the window's scale factor) and check at 100 % and 150 % for banding. A banded or hard-edged shadow undoes the
whole look: check it before anything else.

## Anti-patterns
- Pastel gradients on surfaces ("dribbble neumorphism"). Surfaces are flat colour.
- Glass, frosted blur, translucency over content.
- A lit 1 px rim or border on islands. Removed on purpose: it adds a line without adding meaning.
- Drop shadows that go straight down (material-style elevation). The light is top-left.
- Grain, noise or texture tiles. Rejected as clutter.
- Stacking heights: an island inside an island, a raised chip on a raised card on a raised panel.
