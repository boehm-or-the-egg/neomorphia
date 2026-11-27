# Slint adapter

- `tokens.slint`: generated from `tokens/tokens.json` (`python tools/build_tokens.py`). Globals `T` (tokens), `Motion`
  (set `Motion.on` from the OS reduced-motion setting), `Shadows` (baked pictures), struct `Nine`.
- `slice9.slint`: `Slice9` draws a nine-slice picture; `Fringe` draws an outer shadow beyond its host's edges. Corners are
  capped at half the element so small elements (an 18 px toggle) do not smear.
- `controls.slint`: `Island`, `Label`, `Value`, `Well`, `HeroValue`, `SegControl`, `Chip`, `TextBtn`, `Slider`, `Toggle`,
  `Was`, `Cell`. Primitives only, no std-widgets.

## Wiring the shadows (Rust)
Slint's software renderer has no cheap blur, so each height is baked once at start-up by `adapters/rust/bake.rs` (pure
Rust, no dependencies) and handed to the `Shadows` global:

```rust
#[path = "path/to/adapters/rust/bake.rs"]
mod bake;

fn nine(b: &bake::Baked) -> Nine {
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&b.rgba, b.width, b.height);
    Nine { img: slint::Image::from_rgba8_premultiplied(buf), s: b.slice as i32, e: b.reach as i32 }
}

let s = ui.global::<Shadows>();
for (name, spec) in bake::ALL {
    let n = nine(&bake::bake(&spec));
    match name {
        "island" => s.set_island(n), "recede" => s.set_recede(n), "cell" => s.set_cell(n),
        "cell-lift" => s.set_cell_lift(n), "cell-in" => s.set_cell_in(n), "control" => s.set_control(n),
        "segment" => s.set_segment(n), "well" => s.set_well(n), "knob" => s.set_knob(n), _ => {}
    }
}
```

The pictures are baked at 1x. For 150 % or 200 % displays, bake a scaled spec (multiply offsets, blur and radius by the
scale factor) if the 1x pictures look soft; check for banding at every scale you ship.

A complete, runnable example: `examples/slint-demo/` (tested with Slint 1.18, software renderer).

## Known limits
- The toggle knob (14 px) borrows the 24 px knob picture, so its shadow is slightly heavy. A dedicated picture would fix it.
- Hover, animation, the slider's hover-only "was" ring, receded/inverted islands, the fault ring and the tooltip compile but
  have not been checked by interaction tests.
- If your app imports the adapter from outside its crate, Slint's build script may not notice edits to it; touch your own
  `.slint` file to force a rebuild.
