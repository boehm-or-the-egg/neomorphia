# 06 · Space and layout

## Space
- One 8 px scale: 8, 16, 24, 32, 40, 48, 64. Use 4 only inside a control; 3 only between a track and its segment.
- Content islands: padding 24. Bar islands: 46 px tall, padding 6, a 32 px target inside.
- 16 px between islands and between an island and the window edge.
- Property rows: 40 px pitch; label left, value right-aligned to the island's content edge.
- Minimum hit target 32 × 32.

## The composition: the work fills the window
1. **The hero is the work.** Put the one object the app is about in the middle of the window, large, in the same material
   and light as the chrome. A device is drawn as the device; a document as the document. The chrome serves it.
2. **One column, shared edges.** Align islands to the hero's edges. The left edges of the hero, the content island and the
   bottom-left bar are one line; their right edges are another. A right-hand properties column starts at the same x on
   every screen.
3. **Islands at fixed slots.** Views at the top centre. The content island under the hero. Bars at the bottom: the context
   (profile, file) at left, the status line at right. Islands are only as large as their content; no full-height sidebars,
   no toolbars that span the window.
4. **Islands never nest.** Inside an island: wells, tracks, chips, quiet buttons, rows. A popover is the only thing that
   floats over another island.
5. **One top line.** Island titles and the right column's title share a baseline.

## Focus: one island in focus, the others recede
| Situation | In focus | Receded (`low`) |
|---|---|---|
| Nothing selected | the hero | content island, context bar |
| Something selected or being edited | content island | context bar |
| Pointer over / keyboard into a bar | that bar | content island |
| Popover open | the popover | every island; the hero under a faint canvas veil |
| Blocked (the app cannot act) | the status line | everything else; the hero flattens |

- The hero never recedes except under a popover or when blocked.
- The status line never recedes: it is where the app talks.
- Receded islands stay clickable; a click focuses and acts in the same click.

## Progressive disclosure
Secondary information appears on focus or hover: a release point while its row has focus, a "was" ring while hovering a
moved control, a tooltip's shortcut. The resting screen shows what the thing *is*; the edit screen shows what is
*changing*.

## Resize
Scale one unit (for example, the size of a cell) with the window between a minimum and a maximum, and derive everything
on the hero from it. The chrome keeps its fixed sizes (type, bars, controls); only the hero and the content island grow.
