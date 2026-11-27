# 04 · Colour

The palette is neutral on purpose. Colour has to earn its place, and only three things ever get it: the value being
changed (signal), a refusal (fault), and colour that belongs to the content itself (a device's lights, a photo, a chart's
data series).

## Neutrals
| Token | Value | Job | Contrast |
|---|---|---|---|
| `canvas` | `#eaebeb` | the one surface | — |
| `cap` | `#f3f4f4` | raised movable things, one step lighter | — |
| `flat` | `rgba(30,35,40,.035)` | unchangeable objects, no shadow | — |
| `ink` | `#1f2328` | text and live state | 13.2:1 on canvas |
| `ink-2` | `#5b6168` | labels, hints, numerals | 5.2:1 on canvas |
| `ink-3` | `#9ba1a7` | hairlines, teeth: graphics only | not for text |
| `glyph` | `#3b4047` | legends on cells | 9.5:1 on cap |
| `well` | `rgba(110,116,124,.06)` | floors of sunk things | — |
| `plate` | `rgba(110,116,124,.08)` | hover behind quiet buttons | — |
| `fill` / `fill-sel` | `rgba(60,66,74,.13)` / `.22` | a channel filled to its value / selected | — |
| `fill-live` | `rgba(31,35,40,.30)` | live measured data | — |
| `mark` | `rgba(40,45,52,.36)` | a value mark on a cell | — |
| `ghost` | `#8b9197` | the was ring | — |
| `ink-solid` | `#2a2f35` | a toggle that is on; an inverted island | — |

## The signal: `#e0530f`
**Where it goes:**
- the knob's centre dot and the now line of the value being changed;
- the marks of the selected objects being edited;
- the caret in a well while typing;
- the "needs you" dot inside the one control that resolves it (for example "Save" while there are unsaved changes);
- a data threshold the user is setting (drawn on the instrument screen).

**Where it never goes:** text, outlines, borders, hover, the selected segment, the active chip, icons, a toggle that is on,
"healthy" indicators, decoration, brand marks.

**Budget:** main screen at rest = 0 signal marks. Editing = at most 3 places. If a screen wants a fourth, one of them is
wrong.

## Fault: `#c4382a`
Refusals only. Always paired with a shape (a dashed ring around the well, a dot before a sentence, an icon) and a sentence
that says why. Never a red fill, never a red screen.

## Window chrome
The close button turns its own red (`close-hot #c42b1c`, held `close-down #a82418`) on hover. Not signal (closing is not a
change in progress) and not fault (it is not a refusal).

## The instrument screen
`screen #0d0e10` with `screen-ink #eef0ee` (real values), `screen-ink-2` 55 % (reference lines, labels), `screen-dim` 18 %
(unlit ticks). Signal on the screen marks only the threshold being set and events that crossed it.

## Content colour
Colour that belongs to the content (a device's LEDs, an image, data series) appears only inside the hero and its
thumbnails, never in the chrome. Light emitted by content is light: it pools and adds, it is not a gradient laid over a
shape.

## Accessibility
- Never colour alone (L9). Greyscale test every screen.
- Text contrast: `ink` and `ink-2` on canvas, `glyph` on cap. `ink-3` and signal are never used for text.
