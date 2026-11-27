# 07 · Motion

Motion explains a change. It never decorates, never waits, never entertains.

| Token | Duration | Used for |
|---|---|---|
| `now` | 0 ms | press in, selection on, live data, values while dragging |
| `quick` | 90 ms | press release, hover plates, content cross-fades |
| `base` | 120 ms | focus and recede, lift, popover in (fade + 4 px rise), a value settling after a typed change, status text change |
| `max` | 150 ms | the ceiling: no UI animation is longer |
| `fade` | 220 ms | the one exception: a picture fading back to its still (decorative, never blocks input) |

Easing: `cubic-bezier(0.2, 0, 0, 1)` everywhere: fast start, long settle.

## Rules
1. **Interruptible.** A new target starts from the current animated value. Never queue animations.
2. **Same frame.** The first visible response to input is in the same frame. Animation is the *settle*, not the response.
3. **Live data never eases.** A measured value is drawn where it is, every sample, no smoothing.
4. **Nothing loops** in the chrome. The only repeating motion is the content's own (live data, a running preview), and only
   while visible: stop timers when the window is hidden or minimised.
5. **No travel.** Islands do not slide, bounce, scale or fly in. Popovers fade with a 4 px rise. Values move along their
   own axis.
6. **Cross-fade heights,** do not animate shadow geometry.
7. **Reduced motion:** when the OS asks, every token is 0 ms. Live data is unaffected. One switch point in code.
8. **Idle is zero.** A window at rest redraws nothing and wakes nothing. Measure it.
