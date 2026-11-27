# Neomorphia

**A design language for calm, tactile software interfaces, written so that AI models can build with it.**

![A screen built with Neomorphia, while a value is being edited](reference/shots/screen-edit.png)

Neomorphia is a kind of *neumorphism* ("soft UI"): everything is made of one light grey material, and buttons, panels and
fields are raised out of it or pressed into it by soft light and shadow, like objects moulded from a single sheet. Most
attempts at this style look washed out, cluttered or hard to use. Neomorphia is a strict set of rules that keeps it clean,
readable and fast. The rules come from real work: a desktop app's interface that went through several rounds of building
and rejecting designs until it felt right.

This repository is a **harness for AI models** (like Claude or GPT). An AI reads the rules here and builds interfaces in
this style, checks its own work, and stays inside the lines. This page, the **Translation Layer**, explains in plain
English what everything does, so that a person can understand the project and direct the AI.

---

## The idea in ten sentences

1. **One material.** The window, the panels and the main object all share one colour. Nothing has its own background.
2. **One light.** Light always comes from the top left, so every shadow falls to the bottom right.
3. **Four heights.** A thing is either *pressed in*, *resting*, *lifted* or *raised*. Nothing in between.
4. **Height means something.** Pressed in = "a value lives here" or "this one is chosen". Lifted = "selected". Raised = "a
   group of controls". Flat = "you can't change this".
5. **One colour that matters.** Orange appears only on *the thing you are changing right now* and *the one thing that needs
   you* (like an unsaved change). When nothing is happening, there is no orange on screen at all.
6. **Choosing is shown by depth, not colour.** The selected option is raised or pressed in, not painted.
7. **Numbers are shown as positions.** A value is a fill level, a mark or a knob on a track, so you can read it without
   reading digits. The number you are editing is shown once, large.
8. **Now and before.** The current value is solid; the previous value is a hollow ring labelled "was", so you can always
   see what changed and undo it.
9. **Instant and honest.** Everything responds immediately. No loading spinners, no "Are you sure?" pop-ups; you get undo
   instead. If something fails, it goes back and says why in plain words.
10. **Fewer things.** Premium comes from space and consistency, not from more decoration. Anything without a clear job is
    removed.

![The same screen at rest: no orange anywhere](reference/shots/screen-rest.png)

---

## Words you will see, translated

| Word | Plain English |
|---|---|
| **Canvas** | The background material. Also the colour of the panels. |
| **Island** | A panel: a raised rounded area that groups some controls. Islands are never put inside other islands. |
| **Bar** | A thin island holding one row of controls, like the status bar at the bottom. |
| **Hero** | The main object the app is about (a device, a document, a grid). It sits in the middle and is drawn as itself. |
| **Cell** | A small raised object on the hero, like a key on a keyboard or a pad on a controller. |
| **Well** | A pressed-in area where a value is shown or typed. |
| **Signal** | The orange colour, and the rule about when it may appear. |
| **Ghost / was** | The hollow ring that marks the previous value. |
| **Heights** (`inset`, `low`, `lift`, `raised`) | The four allowed levels of depth, from pressed in to floating. |
| **Recede** | When one panel is in use, the others sink slightly so your eye goes to the right place. |
| **Instrument screen** | The one black panel allowed, used only for live readings (like a heart-rate line). |
| **Status line** | The bar where the app tells you what just happened, in one short sentence. |
| **Token** | A named value, such as "canvas = this exact grey" or "fast animation = 90 milliseconds". Everything uses tokens, so the style stays consistent. |
| **Adapter** | Ready-made code that applies the style in a specific technology (web pages, or the Slint toolkit for desktop apps). |
| **Nine-slice / bake** | A trick for apps whose drawing engine can't make soft shadows quickly: the shadow is drawn once as a picture and stretched to fit. |
| **Lint** | An automatic checker that scans code for rule breaks (a wrong colour, an animation that is too slow, a gradient). |

---

## What each part of the repository does

| Folder or file | What it is for |
|---|---|
| `README.md` | This page, for people. |
| `AGENTS.md` (and `CLAUDE.md`) | The instructions an AI reads first: what to load, the hard rules, the step-by-step workflow, and how to read vague requests like "make it more premium". |
| `grammar/` | The rulebook, in eleven short chapters: the twelve laws, the vocabulary, depth, colour, type, layout, motion, interaction, app states, lessons from rejected designs, and whole-screen patterns. |
| `components/CATALOG.md` | Every allowed building block (panel, button, slider, toggle, chip, field, status bar…) described the same way: what it is, what it is made of, its states, how it behaves, and what it must never do. |
| `tokens/tokens.json` | Every colour, size, shadow, font and timing in one file, each with a sentence saying what it is for. Change the style here and everything follows. |
| `adapters/css/` | The style for websites and web apps, ready to use. |
| `adapters/slint/` | The style for desktop apps built with the Slint toolkit. |
| `adapters/rust/bake.rs` | A small, self-contained program that draws the soft shadows as pictures for apps that need them. |
| `examples/slint-demo/` | A tiny working desktop app that proves the Slint version renders correctly. |
| `reference/` | Example pages showing the style in action, and the screenshots on this page. |
| `checks/REVIEW.md` | A checklist the AI (or you) runs before showing any design: same colour everywhere? no orange at rest? every button explains itself when disabled? |
| `templates/BRIEF.md` | A fill-in form for describing a new screen, so nothing is left to guesswork. |
| `tools/` | Three small helper scripts: one regenerates the style files from the tokens, one checks code against the rules, one takes the screenshots. |

### Every building block, in every state

![All components and their states](reference/shots/parts.png)

### The same rules in a desktop toolkit (Slint)

![The Slint adapter rendering the same language](reference/slint-demo.png)

---

## How to use it with an AI

Point the AI at this repository (or copy it into your project) and ask in normal words. For example:

- *"Using Neomorphia, build a settings page for a music app with volume, an output device choice and a quiet-mode switch."*
- *"Restyle this dashboard in Neomorphia. Keep the data, remove anything that doesn't have a job."*
- *"Review this screen against Neomorphia's checklist and fix what fails."*

The AI will read `AGENTS.md`, fill in the brief, build with the right adapter, run the checker, take screenshots, and go
through the review list before showing you anything. If you say something vague ("make it pop"), `AGENTS.md` tells it what
that means in this style (more space and contrast, not more colour).

### What to expect it to refuse or push back on
- Extra colours in the interface (colour belongs to your content, not the buttons).
- Pop-up confirmations (you get undo instead).
- Loading spinners for things that should be instant.
- Gradients, glass effects or textures.
- A dark mode: this version of the language is light only.

---

## Trying it yourself

- Open `reference/specimen.html` in a browser. Click the cells to select them and watch the screen switch from overview to
  editing; press Esc to go back.
- Open `reference/parts.html` to see every component.
- Check your own code: `python tools/nlint.py path/to/your/code`
- After changing `tokens/tokens.json`: `python tools/build_tokens.py`
- Retake the screenshots: `python tools/shoot.py` (needs Chrome, Edge or Chromium).

The helper scripts need only Python 3, with nothing extra to install.

## Licence
MIT (see `LICENSE`): use it, change it, ship it, in any project, free or commercial. Keep the licence notice.

## Fonts and credits
Neomorphia uses **Manrope** and **JetBrains Mono**, both free under the SIL Open Font License. They are not bundled here;
the example pages load them from Google Fonts.
