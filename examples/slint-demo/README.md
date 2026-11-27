# Slint demo

A minimal Slint app built only from `adapters/slint/controls.slint`, rendered offscreen with the software renderer. Running
it rewrites `reference/slint-demo.png` and `reference/slint-demo@2x.png`.

1. Put `Manrope-Variable.ttf` and `JetBrainsMono-Variable.ttf` (both SIL OFL, from their official repositories or Google
   Fonts) in `fonts/`. The folder is ignored by git.
2. `cargo run --release`
