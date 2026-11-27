# Components

Every component Neomorphia allows, as a spec card. Build only from these. If a design needs something that is not here,
compose it from these parts first; if that fails, write a new card in this format and check it against the laws
(grammar/01-laws.md) before building.

Card format: **Is** · **Anatomy** (with tokens) · **States** · **Behaviour** · **Never**.
Implementations: `adapters/css/neomorphia.css` (class names below), `adapters/slint/controls.slint` (component names below).

---

## Island · `.nm-island` · `Island`
**Is:** a raised region grouping related controls.
**Anatomy:** `canvas` fill, radius `island` 16, height `raised`, padding 24 (content) or a 46 px bar with padding 6 (`.is-bar`).
**States:** rest (`raised`) · receded (`low`, `.is-receded`, cross-fade `base`) · inverted (`ink-solid` fill, light text: a mode is on).
**Behaviour:** sized to its content. A click on a receded island focuses it and acts in the same click.
**Never:** a second fill colour, a border or rim, an island inside an island, full-height sidebars.

## Popover · `.nm-popover`
**Is:** the only thing that may float over another island (a list, settings, a detail).
**Anatomy:** like an island, `raised`; opens with a fade and a 4 px rise in `base`.
**States:** open (everything else recedes; the hero gets a faint canvas veil) · closed.
**Behaviour:** Esc or a click outside closes it. Opens toward the inside of the window.
**Never:** a modal backdrop that blocks, a confirmation, a close "X" as the only way out.

## Well · `.nm-well` · `Well`
**Is:** a sunk place where a value lives: a field, a number display, the floor of a track.
**Anatomy:** `well` floor, height `inset`, radius 8.
**States:** rest · editing (signal caret) · fault (1.5 px dashed `fault` ring 3 px outside, `.is-fault`).
**Never:** a border, a white field background, a raised input.

## Hero number · `.nm-hero-well` + `.nm-hero` · `HeroValue`
**Is:** the one large number: the value being edited.
**Anatomy:** a well 72 px tall, padding 16; the number in `hero` (mono 300 44 px) `ink`; the unit in `label`; while editing
a 2 × 34 px `signal` caret after the number. "Was" sits beside or below it.
**States:** showing · editing · fault.
**Never:** more than one per screen; bold; coloured text.

## Segmented control · `.nm-seg` · `SegControl`
**Is:** one choice among 2–5 options (views, modes).
**Anatomy:** a track (`well` + `inset`, radius 8, 34 px tall, padding 3); options 28 px tall, 14 px side padding, `label`
style; the current option is a raised `cap` segment (radius 5, `low`) with `ink` text; others `ink-2`.
**Behaviour:** the raised segment slides to the new option in `base`. Options not available are dim with a reason.
**Never:** an accent fill or underline for the current option; icons and words mixed in one control.

## Chip · `.nm-chip` · `Chip`
**Is:** a pickable item in a set (presets, suggestions, nearest allowed values).
**Anatomy:** 32 px tall, 14 px side padding, radius 8, `cap`, `low`, `label` style in `ink-2`.
**States:** rest (raised) · active (pressed in: `well` + `inset`, `ink`) · hover (no change of colour).
**Never:** a coloured active chip; a close icon inside (use the popover menu to delete).

## Quiet button · `.nm-btn` / `.nm-icon-btn` · `TextBtn`
**Is:** every action. There are no primary buttons.
**Anatomy:** 32 px tall, radius 8, no fill at rest; `label` style (text) or a 20 px stroked icon (icon button, 32 × 32).
**States:** hover (`plate` fill, `base`) · pressed (`well` + `inset`, instant) · disabled (`dim`, tooltip with the reason) ·
needs you (a 6 px `signal` dot before the label: `.nm-needs`, `needs: true`).
**Never:** a filled coloured button, a "primary" style, a button that appears permanently for an action that is rarely needed.

## Toggle · `.nm-toggle[role=switch]` · `Toggle`
**Is:** on/off for a setting that takes effect at once.
**Anatomy:** track 32 × 18 (`well` + `inset`, radius 9), knob 14 px `cap` with `low`.
**States:** off (knob left) · on (track `ink-solid`, knob right, `base`).
**Never:** a signal-coloured or green "on". On is ink.

## Slider · `.nm-slider` · `Slider`
**Is:** a value along a range, set by drag.
**Anatomy:** a 12 px channel (`well` + `inset`), filled to the value with `fill-sel` (inset 2, radius 4); a 24 px `cap`
knob with `low` and a 6 px centre dot: `signal` while it is the value being changed (dragging, focused, or moved and not
yet saved), `ink-3` otherwise.
**States:** rest · dragging (follows the pointer, `now`) · moved (the was ring at the old value, on hover) · disabled.
**Behaviour:** reports every step during the drag and a final value on release; the system follows in the same frame.
Wheel = one step. Vertical variant (fader) for side-by-side parameters.
**Never:** value bubbles that pop up, tick labels on every step, coloured fills.

## Was · `.nm-was` · `Was`
**Is:** the previous value, so a change can be seen and undone.
**Anatomy:** a 16 px hollow ring, 1.5 px `ghost`, then "WAS 2.0" in `label`, 8 px apart. On an axis or track the ring sits at
the old position.
**States:** shown while the value differs and (for controls) while hovered · held = peek at the old value.
**Never:** a dashed line through the content; a second "was" marker for the same value.

## Cell · `.nm-cell` · `Cell`
**Is:** a raised object on the hero (a key, a pad, a tile, a node).
**Anatomy:** `cap`, radius 8, `low`; legend bottom-left (8, 6) in `label` 0.6 px tracking, `glyph`. A value **mark**: 2 px,
inset 8 left and right, radius 1, `mark`, at top = 6 + (height − 22) × value / max. Drawn only when the cell differs from
the common value or is selected.
**States:** rest · selected (`lift`, mark `signal`) · pressed (`inset`, instant in, `quick` out) · fixed/unchangeable (`flat`,
no shadow, legend `ink-2`) · disabled (blocked state: flattened, legend 45 %).
**Never:** per-cell value text, outlines for selection, icons on every cell.

## Channel and axis · `.nm-channel` + `.nm-fill`, `.nm-now`, `.nm-knob`
**Is:** several values shown side by side as positions, and the place to drag them.
**Anatomy:** channels are wells (radius 8) 32–40 px wide on a fixed pitch; the fill (inset 4, radius 5, `fill`, `fill-sel` when
selected) runs to the value. Axis: a 1 px `ink-3` spine at 70 %, an 8 px tooth at each whole unit, numerals in `value`
`ink-2`; while editing, a 4 px tooth at each other allowed step. Steps that are not allowed have no tooth. The **now line**
(1.5 px `signal`) runs from the spine through the selected channels to a 24 px knob with a `signal` centre dot. **Live
data** is a 1.5 px `ink` line with a 6 px `ink` pointer.
**Never:** level words and leader lines everywhere, hatching, grid lines.

## Instrument screen · `.nm-screen`
**Is:** the one dark surface, for live signals (a trace, a meter) and mirrors of a device's own display.
**Anatomy:** `screen` fill, radius 8, `low` plus `inset 2 2 5 rgba(0,0,0,.6)`; inside only thin lines, ticks and dots:
`screen-ink` = real, `screen-ink-2` = reference lines and labels, `screen-dim` = unlit ticks, `signal` = the threshold being
set and the events that crossed it. Text mono 10 px upper-case.
**States:** exists only while live; a device mirror shows exactly what the device shows, 1:1, nearest-neighbour.
**Never:** more than one per view; glow effects; fake data.

## Status line · bar `Island` at the bottom right
**Is:** where the app talks. It never recedes.
**Anatomy:** a bar island. Left to right, 24 px gaps: an `ink` dot (healthy/live) · the change line in `value`
("Zone A 2.0 → 0.6") · Undo (icon, only when there is something to undo) · "SAVE" with the `signal` dot (only while unsaved) ·
optional mode toggles.
**States:** rest (dot only) · changed · saved ("Saved" for 2 s) · fault (fault dot + the reason) · blocked (the one island in
focus; one sentence + the one button that fixes it) · mode on (inverted).
**Never:** version numbers, timings, connection details, toasts elsewhere.

## Tooltip · `.nm-tip`
**Is:** the name, shortcut and reason of a control.
**Anatomy:** `tip-bg`, radius 8, 28 px tall, padding 10, `text` style in `tip-ink`; shortcut in mono `ink-3`.
**Behaviour:** on hover after a short delay; opens toward the inside of the window; every disabled control has one.
**Never:** glass, arrows/notches, paragraphs.

## Title strip · drawn window chrome
**Is:** the window's caption when the app draws its own.
**Anatomy:** the canvas itself, 32 px tall: the app's wordmark in `label` at x 16; three window buttons (44 × 32 cells, a
plate inset 4, radius 8, 1.6 px stroked glyphs) at the right. Hover = `plate`; pressed = `inset`; close hover = `close-hot`
with white glyph.
**Never:** a band of another colour, a gradient, state lamps (state lives in the status line).

## Hint line
**Is:** the one quiet line per view that teaches the next step.
**Anatomy:** `label` style, `ink-2`, at the content island's bottom line: "Click cells to select", "Enter keep · Esc drop".
**Never:** paragraphs of explanation, more than one per view.

## Preview card (pictures of content)
**Is:** a pickable picture of content (a preset, a theme, a file).
**Anatomy:** in a list row: thumbnail (fixed aspect), name in `label`, small `ink-3` dots for properties. The running one is
pressed in (`well` + `inset`), the rest sit flat; hover = `plate`. A thumbnail plays only while hovered or running, and fades
back to its still in `fade` (220 ms).
**Never:** heavy cards with their own shadows in a grid; autoplaying every thumbnail at once.
