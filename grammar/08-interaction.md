# 08 · Interaction

## Feel budget (acceptance numbers)
| What | Budget |
|---|---|
| Any input to its visible answer | same frame (≤ 16 ms at 60 Hz) |
| A drag to the system following it | the system receives each step crossed; p95 < 60 ms end to end |
| Animations | ≤ 150 ms, interruptible |
| Spinners, "applying…", progress for local actions | none, ever |
| Window open to painted | < 300 ms |
| Idle | 0 redraws, ~0 % CPU |

## The optimistic rule
Paint the new state in the same frame as the input, send the request, reconcile on the answer. If the system refuses,
paint the previous state in one frame and let the status line name the reason.

## Editing a value
- **Drag** a knob or a channel: the value follows the pointer and snaps to allowed steps. Values that are not allowed have
  no tooth on the axis and cannot be landed on.
- **Type**: Enter (or double-click the well, or just start typing) enters editing; the well shows the signal caret. `.`
  and `,` are the same. Up/Down = one step, PgUp/PgDn = a bigger step. Enter keeps (one undo step). Esc drops and restores.
- **Typed value not allowed**: dashed fault ring on the well, one sentence ("2.3 isn't a step here"), and the nearest
  allowed values as chips. Nothing is sent.
- **Wheel** over a value's area = one step.
- Every change previews live, on the hero and on the real system, while editing.

## Undo, never confirm
- No modal dialogs. No confirmations for anything reversible. Deletes go to a trash with Undo in the status line.
- Undo/redo: Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z, and an undo control in the status line. One drag = one step. One typed Enter =
  one step. Previews and selections are not steps.
- **Peek**: press and hold "was" (or hold Alt alone ≥ 200 ms) to show the previous value; release to return. It is not
  an undo step.
- **Persisting** (writing to permanent storage, flashing a device, publishing) is the one explicit action. Its control
  appears only while there is something to persist, carrying the signal dot, and says "Saved" for 2 s afterwards.

## Selection
- Click selects; Ctrl+click toggles; drag a box to select many; Esc clears; Ctrl+A selects all that can be selected; a
  click on empty canvas clears.
- Selecting brings the content island into focus (`base`). The selection is remembered per view.

## Keyboard first
- Every action has a keyboard path. Keyboard input goes to the island in focus. Esc always steps back toward the hero:
  close the popover, then leave editing, then clear the selection.
- Tab / Shift+Tab cycle hero → content → bars. Ctrl+1…9 switch views. Ctrl+, opens settings.
- Shortcuts are shown in tooltips beside the label: `Undo  Ctrl+Z`.

## Tooltips
Solid, dark (`tip-bg`), 28 px tall, radius 8, `text` style. Label, then the shortcut in mono `ink-3`, then at most one
short sentence. They open toward the inside of the window. Every disabled control has one that names the reason.
