# 10 · Lessons

The grammar is the residue of several rounds of designs that were built, shown and judged. These are the directions that
were tried and rejected, and why. Read this before proposing anything "richer".

| Tried | Verdict | Rule it produced |
|---|---|---|
| A tactile hybrid: grain texture, sculpted keycaps with skirt gradients, turned-metal knobs, lamps, a speaker grille, numbered leader-line scales | "Texture too prominent, not clean enough, cluttered, all over the place; needs to be a lot more premium." Element count was 256 on the main screen. | L12. Premium is spacing, contrast and consistency. The rebuilt screen had 89 elements (−65 %) and was accepted. |
| A drafting grid behind the work | Removed: "doesn't add much". | Every element names its job. |
| A blue accent for selection *and* change | Selection moved to depth; the one colour moved to orange and to two jobs only. | L5, L6. |
| A lit 1 px white rim on every island | Removed in the quiet pass. | Depth from the shadow pair alone. |
| Per-object value text, icons and ghost outlines on every cell | Removed: the hero said too much at once. | Cells carry one mark, only where they differ from the common value; the value lives in the content island. |
| Lighting drawn as gradients over shapes | "Reads like 2009 gradients slapped over keys, nothing like lighting." | Content light is light: a pool that adds and mixes, brightest at its source, rendered from one model. |
| A status line listing service, version, device state, latency | "Compact this into purely necessary information. Otherwise it can go." | One dot while healthy; words only when something needs the user. |
| A dark instrument screen always on | Kept in reserve: it is the strongest mass on a screen and pulls the eye from the value being edited. | At most one instrument screen, only while data is live. |
| A permanent Undo and permanent "was" | Undo only when there is something to undo; "was" only on hover. | Progressive disclosure (06). |
| Warnings on extreme-but-valid values | Removed: users who chose a tool know their values. | Offer every allowed step with no warning; refuse only what is not allowed. |

## What was kept every time
- One surface, one light, raised or sunk by light alone.
- The one large number for the value being edited, in a light mono.
- Now as a solid signal knob, was as a hollow ring: the same mark on every page.
- The hero drawn as the real thing, in the same light as the chrome, and the depth metaphor tied to what the hero does
  (a key that travels, a button that presses).
- Same-frame response, undo instead of confirm, no spinners.
