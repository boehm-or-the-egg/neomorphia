# 11 · Patterns

Whole-screen recipes built from the components. Start a new screen from the closest pattern.

## P1 · Overview → edit (the core loop)
The pattern every Neomorphia app is built around.
1. **Overview.** The hero in focus, large, in the middle. Below it the content island, receded, showing every value by
   position (channels, marks) with no signal anywhere. One hint line. Bars at the bottom: context at left, status at right.
2. **Select.** The user clicks (or presses, or box-selects) objects on the hero. They lift (`now`). The content island comes
   into focus (`base`) and re-cuts to show only the selection.
3. **Edit.** The content island shows: the selection's name as its title; channels for the selection; the now line and knob
   (signal); the hero number in its well; "was" beside it; property rows at the right (40 px pitch). The selected objects'
   marks turn signal. Every step previews live on the hero and the real system.
4. **Keep or drop.** Enter keeps (one undo step); Esc drops. The status line says what changed ("Zone A B 2.0 → 0.6"),
   shows Undo, and, while unsaved, "SAVE" with the signal dot.
5. **Persist.** Save; the status line says "Saved" for 2 s; signal is gone. The screen is back to overview.

Signal count: overview 0 · edit 3 (marks, the value, Save).

## P2 · Browse and tune (a library of presets)
1. Left two thirds of the content island: presets as a named list in two columns (preview card rows). The running one is
   pressed in.
2. Right third: the running preset as an instrument: its name and one sentence; "was <previous> · Undo" only after a
   change; the parameter being touched as the hero number with its "was"; parameters as vertical faders side by side.
3. One click applies a preset to the hero and the real system in the same frame. One drag tunes. Save appears only while
   unsaved. "Save as…" turns the row into an inline name field. No dialogs.

## P3 · Settings
A content island of property rows (label left, control right, 40 px pitch), grouped by hairlines, not by boxes. Each change
takes effect at once and is one undo step. No "Apply", no "OK/Cancel".

## P4 · Blocked
The app cannot act (service down, resource held elsewhere, disconnected). The hero flattens under a faint veil; every
island recedes; controls are disabled with reasons; the status line is the one island in focus and holds one sentence and
the one button that fixes it. When the cause clears, everything returns in one frame with the user's selection intact.

## P5 · Live
While real-time data flows: a live mark (1.5 px ink line + pointer) on the relevant object, at most one instrument screen
in the content island showing the last few seconds as a hairline trace, the threshold being set as a signal line, events
that crossed it as small signal dots. No smoothing. When live data is unavailable, say so in `ink-2` where it would be.
Stop everything when the window is hidden.

## P6 · Picking from a set by value
Clicking a channel (or a column on an axis) selects every object at that value. Same response as P1 step 2.
