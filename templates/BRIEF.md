# Brief template: a Neomorphia screen

Copy this, fill every field, and hand it to whoever builds the screen (a person or a model). A brief that leaves a field
empty will be filled with a guess.

```
SCREEN:        <name>
HERO:          <the one object this screen is about, and how it is drawn as itself>
PATTERN:       <P1 overview→edit | P2 browse and tune | P3 settings | P4 blocked | P5 live | P6 pick by value> (grammar/11-patterns.md)
TARGET:        <css | slint | other: name it> (adapters/)
SIZE:          <reference window size, e.g. 1600 x 1000 logical px; minimum size>

VALUES:        <each value the user can change: name, unit, range, allowed steps, common value>
SIGNAL:        <the max 3 places signal appears while editing; 0 at rest>
STATES:        <which rows of grammar/09-states.md apply, and the exact status-line sentences>
KEYBOARD:      <shortcuts beyond the defaults in grammar/08-interaction.md>
PERSIST:       <what "Save" writes, if anything; what is live-only>

MUST NOT CHANGE: <tokens, existing components, behaviour that stays>
ACCEPTANCE:
  - checks/REVIEW.md passes, nlint clean
  - signal count: rest 0, edit <= 3
  - same-frame response; idle 0 redraws
  - screenshots at 100 % (and 150 % for baked shadows): rest, editing, one blocked state
  - <screen-specific checks>
HANDBACK:      <= 15 lines + paths to screenshots
```
