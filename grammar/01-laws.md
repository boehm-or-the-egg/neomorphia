# 01 · Laws

The twelve laws of Neomorphia. Every other file in this repo applies them. When a component spec and a law disagree, the
law wins and the spec is a bug. Each law has a one-line test you can run against a design or a screenshot.

---

**L1 · One surface.** The window, every island and the body of the hero object are the same colour (`canvas`). Depth comes
only from light. There are no cards with their own fill, no panels in a second grey, no background images.
*Test:* sample the window and an island with a colour picker. Same value.

**L2 · One light.** Every shadow in the interface comes from one light at the top left: a white highlight up-left, a cool
shade down-right. The drawing inside the work (charts, objects, devices) borrows the same light.
*Test:* every shadow's dark side is bottom-right. No exceptions, including popovers and tooltips.

**L3 · Four heights, nothing between them.** `inset` (sunk in), `low` (resting), `lift` (selected, rising toward you),
`raised` (islands, popovers). Nothing else casts or receives a shadow. Height means something: it is the state.
*Test:* list every shadow in the build. Each one is exactly one of the four recipes.

**L4 · Depth is meaning.** Raised means "a thing you can move or that holds things". Sunk means "a place a value lives" or
"this is the chosen one, pressed in". Lifted means "selected". Flat means "exists but cannot be changed". Never use a
height for decoration.
*Test:* point at any shadowed element and say what its height tells the user. If you cannot, remove the shadow.

**L5 · One signal.** One colour (`signal`, orange) for exactly two jobs: *the value being changed right now* and *the one
thing that needs the user*. It is a fill or a dot, never text, never an outline, never hover, never "selected".
*Test:* count signal marks per screen. At rest: zero. While editing: at most three places (the edited things, the value,
the action that resolves the change).

**L6 · Selection is depth plus weight, never colour.** A chosen segment is raised; an active chip is pressed in; a
selected object lifts. Text goes from `ink-2` to `ink`. No accent fills, no coloured outlines.
*Test:* convert the screenshot to greyscale. Selection is still obvious.

**L7 · Values are positions.** A number that has a range is drawn where it sits: a fill to a depth, a mark at a height, a
knob on a track. The number itself appears once, in mono, and the one being edited appears large (`hero`).
*Test:* hide all digits. You can still read which values are high and low.

**L8 · Now and was.** The current value is solid; the previous value is a hollow ring (`ghost`) in the same place, with the
word "was". The same mark everywhere a value can change. "Was" shows on hover or while it differs, never as permanent
clutter.
*Test:* change a value. Can the user see what it was, and undo it, without leaving the view?

**L9 · Softness is never the only cue.** Shadows are subtle by design, so every state also changes something else: weight,
ink, a dot, a dashed ring, an icon. Every disabled control says why in a tooltip.
*Test:* squint, or view on a cheap screen at low brightness. Every state still reads.

**L10 · Immediate and honest.** Input answers in the same frame. No spinners, no "applying…", no confirmations for anything
reversible. Errors revert in one frame and say why in plain words. Never fake a value you do not have.
*Test:* every action either happens instantly with undo, or says plainly why it cannot.

**L11 · Quiet motion.** Motion explains a change and is done in at most 150 ms, fast start, long settle, interruptible.
Nothing loops, bounces or slides in from off-screen. Live data never eases. Reduced motion sets everything to 0 ms.
*Test:* record at 60 fps. No UI animation is longer than 9 frames.

**L12 · Fewer marks.** Premium is spacing, contrast and consistency, not more objects. Every element must do a job a user
can name; secondary information appears on focus or hover. When in doubt, remove it and see what breaks.
*Test:* count drawn marks (text runs, lines, shapes, dots) outside the work object. Then try to remove a third.
