# Termagotchi README media

Builds the deterministic 1000 × 560, 25 fps Termagotchi intro and lifecycle tour (`assets/termagotchi.gif`) from the real app + UI at 100 × 28 cells, plus the five 1000 × 560 companion portraits (`assets/companions/*.png`) showing every life stage of each sprite family in its matching shell.

Shared cell rasterization, chapter pills, and fonts live in **[termrec](https://github.com/KakiGit/termrec)**. This folder owns the Termagotchi storyboard, the cold-open fit-swap hook, the flat-palette GIF encoder that keeps the patterned shells crisp and compact, the outro card, and the companion stage-board builder.

## Requirements

- A recent stable Rust toolchain
- Python 3.10+, `ffmpeg` on `PATH`, and the `termrec` toolkit:

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or, for local development beside the repos:
python3 -m pip install -e ../termrec
```

## Build

```sh
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py
```

Useful options:

```sh
# Only render check frames + contact-sheet.png into target/demo-preview, skip encoding
python3 tools/record-gif/build_gif.py --preview

# Try a different palette size or output path
python3 tools/record-gif/build_gif.py --max-colors 128 --out /tmp/termagotchi.gif
```

## Companion portraits

```sh
cargo run --release --features demo-recorder --bin record-cast -- target/cast-frames
python3 tools/record-gif/build_cast.py
```

The capture renders 30 clean stills — six life stages (Egg, Baby, Child, Teen, Adult, Elder) for each of the five families — with the speech bubble hidden and the pet centered front-facing in its matching shell. `build_cast.py` crops each real stage frame into a rounded panel and lays out a 3 × 2 stage board inside the themed shell, writing:

- `assets/companions/clover.png` — Classic + Meadow Mint
- `assets/companions/cinder.png` — Ember + Honey Sun
- `assets/companions/coral.png` — Tide + Sky Scout
- `assets/companions/fern.png` — Sprout + Berry Pop
- `assets/companions/wisp.png` — Floaty + Twilight Plum

It also writes a QA contact sheet to `target/cast-preview/contact-sheet.png`.

## How it works

1. **`src/recorder.rs`** (compiled only with `--features demo-recorder`) drives the real app at 25 fps with synthetic key presses. The cold-open hook keeps a Child strolling while swapping all five sprite families and matching shells (Classic + Meadow Mint → Ember + Honey Sun → Tide + Sky Scout → Sprout + Berry Pop → Floaty + Twilight Plum) every 0.52 seconds. It then resets the real game to the lifecycle story: cracked egg → hatch → Baby meal/cuddle → Child evolve/clean → Teen evolve → a finished 4.5-second Catch the Stars round → Adult Spark/Dewdrop/Pebble → Elder → pat → night sleep and sunrise → outro. It writes `frames.bin` (13 bytes per cell, 100 × 28 cells) and `manifest.json` into `target/demo-frames/`.
2. **`build_gif.py`** loads the capture through `termrec`, overlays static chapter ribbons and the outro card with clean hard cuts, then encodes through `termrec.encode_gif` with `dither=none` (flat palette mapping keeps terminal pixel art crisp and avoids dithering shimmer/bloat).
3. **`capture_cast` + `build_cast.py`** render the companion portraits: the capture writes one clean still per family and life stage into `target/cast-frames/`, and the builder composes each themed shell card with all six stages visible.

The 28-row terminal height is deliberate: it unlocks the full handheld shell chrome (header, patterned side panels, meadow screen, and action deck), matches the companion portrait grid, leaves generous sky for speech bubbles, and makes the frame-skin swaps read clearly at 100 columns wide.
