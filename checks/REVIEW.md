# Review checklist

Run this before showing any Neomorphia screen, mock or build, to anyone. Do it on a screenshot at 100 % scale, and again at
150 % if the target uses baked shadows. Every item is pass/fail. Report the failures, fix them, re-shoot.

## Automatic
- [ ] `python tools/nlint.py <your source dir>` reports no errors (warnings each have a reason written next to them).
- [ ] `python tools/build_tokens.py --check` passes (adapters match tokens.json).

## Material
- [ ] Window and islands sample the same colour (L1).
- [ ] Every shadow is one of the four heights, dark side bottom-right (L2, L3).
- [ ] No gradients, grain, glass, blur, rims or borders on islands.
- [ ] Shadows are smooth at 100 % and 150 %: no banding, no hard edges, no clipped corners.
- [ ] No island inside an island.

## Signal and colour
- [ ] Rest screen: zero signal marks. Edit screen: at most three places (L5).
- [ ] Signal is never text, outline, hover, selection or "on".
- [ ] Greyscale screenshot: selection, state and focus still read (L6, L9).
- [ ] Fault appears only with a shape and a reason.

## Type
- [ ] Only the four styles. Every number is mono and tabular.
- [ ] At most one hero number, and only while editing.
- [ ] Labels upper-case (in code), sentences in sentence case. Small text is crisp, not thin or blurry.

## Layout
- [ ] Islands align to the hero's edges; shared top line; 8 px scale; 40 px rows.
- [ ] The hero is the largest, most central thing.
- [ ] One island in focus, the others receded.

## Behaviour
- [ ] Every input answers in the same frame. No spinner anywhere.
- [ ] Every reversible action has undo and no confirmation.
- [ ] Every changed value shows "was" and can be undone in place.
- [ ] Every disabled control has a tooltip with a reason.
- [ ] Every animation ≤ 150 ms and interruptible; reduced motion = 0 ms.
- [ ] Idle: nothing redraws.
- [ ] Every state in grammar/09-states.md that applies is handled.

## Restraint (L12)
- [ ] Count the drawn marks outside the hero. Try to remove a third. Did anything break? If not, remove them.
- [ ] For every element: can you name its job in five words? If not, remove it.
- [ ] Does any part look "designed" rather than useful? Remove the decoration.
