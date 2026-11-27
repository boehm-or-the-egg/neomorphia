# AGENTS.md · Neomorphia harness

You are building or reviewing an interface in **Neomorphia**: a strict, opinionated neomorphic design grammar. One light
grey surface, raised or sunk by one soft light, one orange signal colour, three type styles, same-frame response. This file
is your entry point. Humans read `README.md`; you read this.

## Load order
Read only what the task needs, in this order:

1. `grammar/01-laws.md`: the twelve laws. **Always.** They override everything else.
2. `grammar/02-vocabulary.md`: the words. Use them in code, comments and reports.
3. The pattern closest to the screen you are building: `grammar/11-patterns.md`.
4. The cards for the components you will use: `components/CATALOG.md`.
5. As needed: `03-depth` (shadows), `04-colour`, `05-type` (and voice), `06-layout`, `07-motion`, `08-interaction`,
   `09-states`, `10-lessons` (read before proposing anything "richer").
6. Values: `tokens/tokens.json`. Never type a raw colour, radius, duration or shadow: use the token.

## Hard rules (the laws, compressed)
- One surface (`canvas #eaebeb`). Islands are the same colour, raised by light only. No second grey, no cards.
- One light, top left. Exactly four heights: `inset`, `low`, `lift`, `raised`. Height is state, never decoration.
- One signal (`#e0530f`) for two jobs only: the value being changed, and the one thing that needs the user. Fills and dots,
  never text. Rest screen: 0 signal marks. Edit screen: at most 3 places.
- Selection = depth + ink weight. Never colour, never outlines.
- Values are positions; the edited value is the one large mono number; the previous value is a hollow "was" ring.
- Type: `label` (Manrope 600 10 UPPER, 1.2 tracking), `value` (JetBrains Mono 500 12, tabular), `hero` (Mono 300 44), `text`
  (Manrope 500 11, sentences). Nothing else.
- Motion ≤ 150 ms, `cubic-bezier(0.2,0,0,1)`, interruptible, 0 ms under reduced motion. Live data never eases.
- Same-frame response. No spinners, no modals, no confirmations; undo instead. Errors revert and say why.
- No gradients, glass, blur, grain, rims, coloured buttons, island-in-island.
- Fewer marks. If an element has no job a user could name, delete it.

## Workflow
1. **Brief.** Fill `templates/BRIEF.md` (even for yourself). Name the hero, the pattern, the values, the signal places, the
   states and the target adapter. If the user's request leaves a field open, choose the default the grammar implies and
   say which default you chose.
2. **Build** with an adapter:
   - Web: link `adapters/css/tokens.css` then `adapters/css/neomorphia.css`; use the `nm-` classes from the catalog.
   - Slint: import `adapters/slint/controls.slint`; bake shadows with `adapters/rust/bake.rs` (see `adapters/slint/README.md`
     and the working example in `examples/slint-demo/`).
   - Anything else: port the CSS recipes; bake shadows if the renderer has no cheap blur (`grammar/03-depth.md`).
3. **Lint.** `python tools/nlint.py <your sources>`. Zero errors. Every remaining warning gets an inline
   `nlint-ok: <rule> (<reason>)` or a fix.
4. **Look.** Take screenshots at 100 % (and 150 % with baked shadows): rest, editing, one blocked state. Look at them
   yourself. Compare against `reference/shots/`.
5. **Review.** Run `checks/REVIEW.md` item by item on the screenshots. Fix, re-shoot, repeat.
6. **Hand back** in at most 15 lines: what was built, the defaults you chose, review failures left, paths to screenshots.

## Interpreting vague requests
| The user says | In Neomorphia that means |
|---|---|
| "make it pop", "more premium" | more space, better alignment, stronger contrast between `ink` and `ink-2`, fewer marks. Not more colour, not more shadow. |
| "cluttered", "busy", "all over the place" | count marks and remove a third; align everything to the hero's edges and one top line; one hero number. |
| "too flat", "can't see the buttons" | check the shadow bake first (banding, clipping); then add a non-shadow cue (L9). Never darken the shade. |
| "make it colourful", "add an accent" | colour belongs to the content (the hero's own data, images, lights). The chrome keeps one signal. Say so. |
| "dark mode" | not part of v1 of this grammar. Do not invent one; say so and offer the instrument screen for dark live content. |
| "add a confirmation" | add undo instead, and a status line sentence. |

## Extending the grammar
- New token: add it to `tokens/tokens.json` with a `job`, run `python tools/build_tokens.py`, use it. A token without a job is
  rejected.
- New component: compose from existing cards first. If impossible, write a card in `components/CATALOG.md` in the same
  format (Is · Anatomy · States · Behaviour · Never), check it against every law, then implement it in the adapters.
- Never edit `adapters/css/tokens.css` or `adapters/slint/tokens.slint` by hand (generated).

## File map
```
AGENTS.md              you are here (LLM entry point)
README.md              the Translation Layer: plain-English explanation for humans
grammar/               the rules: laws, vocabulary, depth, colour, type, layout, motion, interaction, states, lessons, patterns
components/CATALOG.md  every allowed component as a spec card
tokens/tokens.json     every value, each with its job (source of truth)
adapters/css/          tokens.css (generated) + neomorphia.css (component classes)
adapters/slint/        tokens.slint (generated) + slice9.slint + controls.slint
adapters/rust/bake.rs  dependency-free shadow baker (nine-slice pictures for renderers without blur)
examples/slint-demo/   a runnable Slint app using the adapter (renders reference/slint-demo.png)
reference/             specimen.html (a whole screen), parts.html (every part), shots/ (PNG captures)
checks/REVIEW.md       the review checklist to run before showing anything
templates/BRIEF.md     the brief to fill before building a screen
tools/                 build_tokens.py, nlint.py, shoot.py (stdlib Python)
```
