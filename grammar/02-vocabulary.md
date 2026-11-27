# 02 · Vocabulary

Neomorphia is a grammar: a small set of nouns (things), verbs (what they do) and modifiers (states). Use these words in
code, briefs and reviews so that one word always means one thing.

## Nouns: surfaces and places

| Word | Is | Height | Token |
|---|---|---|---|
| **canvas** | The one surface: window and everything that is "the same material". | none | `canvas` |
| **island** | A raised region that groups controls. Only as large as its content. Islands never nest. | `raised` | `canvas`, `r-island` |
| **bar** | An island exactly 46 px tall holding one row of controls (views, status, profiles). | `raised` | `bar-h` |
| **hero** | The work itself: the one object the app exists for (a device, a document, a map). It is drawn in the same material and light as the chrome, and it is not an island: it never recedes except under a popover or a blocked state. | `raised` body | — |
| **cell** | A small raised object on the hero (a key, a pad, a tile, a node). | `low` | `cap`, `r-control` |
| **well** | A sunk place where a value lives (a field, a number, a track floor). | `inset` | `well`, `r-control` |
| **track** | A well that holds options (segmented control) or a knob (slider). | `inset` | `well` |
| **channel** | A well filled to a value, for showing several values side by side. | `inset` | `well`, `fill` |
| **popover** | The only thing allowed to float over another island. | `raised` | `canvas`, `r-island` |
| **instrument screen** | The only dark surface: live signals and mirrors of a device's own screen. At most one per view, and only while live. | `low` + inner shadow | `screen` |
| **status line** | The bar where the app talks. It never recedes. | `raised` | — |

## Nouns: marks

| Word | Is | Token |
|---|---|---|
| **ink** | Text and real, live state. | `ink` |
| **label** | Upper-case small text naming a thing. | `ink-2`, style `label` |
| **value** | A number, in mono with tabular figures. | style `value` |
| **hero number** | The one large number being edited. At most one per screen. | style `hero` |
| **mark** | A 2 px line on a cell at its value's position. | `mark` |
| **knob** | A raised round handle on a track; its centre dot is signal while it is the value being changed. | `cap`, `knob` |
| **now line** | A 1.5 px signal line from an axis to the knob: the value being set. | `signal` |
| **was ring** | A hollow ring at the previous value. | `ghost` |
| **dot** | A 6 px disc. Ink = healthy/live. Signal = needs you. Fault = refused. | `dot` |
| **caret** | A 2 px signal bar in a well while typing a value. | `signal` |
| **hairline** | A 1 px `ink-3` line: axes, dividers, teeth. Never text. | `ink-3` |
| **plate** | A faint fill behind a quiet button on hover. | `plate` |

## Verbs: what things do

| Verb | Means | Visual |
|---|---|---|
| **raise** | Become available or grouped. | `low` or `raised` |
| **sink / press in** | Be chosen (chip, view), be pressed, or hold a value. | `inset` |
| **lift** | Be selected. | `low` → `lift`, `base` |
| **recede** | Step back while something else has focus; stays clickable. | `raised` → `low`, `base` |
| **flatten** | Become unchangeable (blocked, fixed). | no shadow, `flat` |
| **settle** | A value arrives at its new position. | `base`, standard easing |
| **say** | The status line states what happened, in plain words. | text change, `base` |

## Modifiers: states (every component supports the ones that apply)

`rest` · `hover` · `pressed` · `selected` · `active` (the current choice) · `editing` · `changed` (differs from saved) ·
`disabled` (with reason) · `fault` (refused, with reason) · `receded` · `blocked` (the whole app cannot act) · `live`
(showing real-time data).

## Words to avoid

"card" (use island), "panel" (island), "accent" (signal, and only for its two jobs), "primary button" (there is none: the
action that needs you gets the dot), "modal" (none exist), "loading" (none exist), "toast" (the status line says it).
