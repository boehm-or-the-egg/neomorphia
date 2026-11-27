# 09 · States

Every app built with Neomorphia handles these states. None of them shows a spinner. Every disabled control names its
reason in a tooltip.

| State | Hero | Content and controls | Status line | Way out |
|---|---|---|---|---|
| **Ready, nothing selected** | normal, in focus | receded, one hint line ("Click cells to select") | one ink dot, or the last change | select something |
| **Editing** | selected objects lift, their marks signal | in focus; now line, knob, hero number, was ring | the change line, Undo, "Save" with the signal dot if unsaved | Enter keeps, Esc drops |
| **Saved** | normal | normal | "Saved" for 2 s, no signal | — |
| **First run / reading** | flattened, glyphs at 45 % | receded, no controls | one sentence and a rule that fills with end ticks ("Reading your data once · 3 of 5") | automatic |
| **Service not running** | flattened, faint veil | disabled, reasons in tooltips | "The service isn't running · Start it" (a button) | the button |
| **Starting** (≤ 1 s) | flattened | disabled | "Starting" with an end-ticked rule | automatic |
| **Something else holds the resource** | flattened, veil | disabled | "Another app is using it · Quit it for now" | act, then return in one frame |
| **Disconnected** | outline drawn dashed, cells flat | disabled; selection kept | "Unplugged · plug it in, nothing is lost" | reconnect; state returns in one frame |
| **Read-only / locked** | values shown, not draggable, a lock glyph in the hero's corner | values shown, knobs absent | one sentence saying what is locked and what still works | per the sentence |
| **Value not allowed** | unchanged | dashed fault ring, nearest allowed values as chips | the reason | pick a chip, retype, Esc |
| **Refused by the system** | reverts in one frame | reverts | the system's reason in plain words, fault dot | none needed |
| **Data unavailable** | no live mark, never a faked one | "live data unavailable" in `ink-2` where it was | nothing extra | none |
| **Mode on** (for example a low-latency or focus mode) | normal | normal | the status bar inverts (`ink-solid` fill, light text), calmly | toggle it off |

## The status line, compacted
At rest the status line holds one ink dot and at most the last change. Words appear only when something needs the user.
Version numbers, connection details and timings belong in an About page or a tooltip, not in the status line.
