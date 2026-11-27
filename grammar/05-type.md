# 05 · Type

Three styles, plus one for sentences. Colour varies; style does not. If a design needs a fifth style, it has a hierarchy
problem, not a type problem.

| Style | Family | Weight | Size | Tracking | Case | Used for |
|---|---|---|---|---|---|---|
| `label` | Manrope | 600 | 10 px | 1.2 px (0.12 em) | UPPER | every label, segment, chip, name, status word, button |
| `value` | JetBrains Mono | 500 | 12 px | 0 | as is, tabular | every number, the status change line, axis numerals |
| `hero` | JetBrains Mono | 300 | 44 px | −0.88 px | as is, tabular | the one large number being edited |
| `text` | Manrope | 500 | 11 px | 0 | sentence | messages, errors, tooltips (sentences are not labels) |

## Rules
- **Numbers are always mono with tabular figures**, so digits do not jump while they change.
- **Upper-case in code, not in the renderer**, so characters such as `ß` stay correct and screen readers read words.
- **Light weight at large size reads as precision**, not as a warning. The hero number is 300, never bold.
- **One hero per screen.** It is the focal point. If nothing is being edited, there is no hero.
- **User content keeps its case** (names a user typed). Labels the app owns are upper-case.
- **Legends on cells:** `label` style at 0.6 px tracking, `glyph` colour, bottom-left (8 px in, 6 px up).
- **Icons:** stroked line icons, 20 px box, 1.6 px stroke, round caps and joins, `ink-2` at rest, `ink` on hover. Outline
  at rest; filled only when pressed. Material Symbols Outlined (weight 300, optical size 20) fits; so does any stroked set
  drawn to this spec.
- **Fonts:** Manrope and JetBrains Mono are both SIL OFL. Embed or self-host them; fall back to `system-ui` and
  `ui-monospace`.

## Voice (how the words read)
- Outcome first, plain words: "Zone A 2.0 → 0.6", not "Successfully updated settings".
- Name the reason: "2.3 isn't a step here", "The service isn't running · Start it".
- Labels are nouns ("LEVEL", "SPEED"), buttons are verbs ("SAVE", "UNDO").
- No exclamation marks, no "Oops", no emoji in chrome.
- Arrows show change: `→`. A middle dot separates a statement from its way out: `Device unplugged · plug it in, nothing is lost`.
