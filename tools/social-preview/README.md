# Termagotchi repository social preview

Builds `assets/social-preview.png`, the 1280 × 640 poster used as the repository social preview on GitHub.

The composition uses the real pet sprites from `assets/sprites/`, the game palettes from `src/ui/sprites.rs`, and the Pixelify Sans / JetBrains Mono fonts shared through **[termrec](https://github.com/KakiGit/termrec)**. It is a poster rather than a terminal capture:

- Left: pixel wordmark, tagline, install command pill, and `Hatch · Raise · Play · Collect` microcopy.
- Right: the five companion families in a sunny meadow, with Floaty hopping in the centre, a thought bubble for Catch the Stars, and an egg waiting in the grass.
- Edges: a slim patterned handheld-shell trim.

## GitHub social card safe area

GitHub's repository social card template (`repository-open-graph-template.png`) specifies a 40pt border around important details. At 1280 × 640 that is the rectangle from `(80, 80)` to `(1199, 559)`; its red guide lines occupy columns 76–79 / 1200–1203 and rows 76–79 / 560–563.

Every wordmark glyph, pet, bubble, install command, and microcopy sits inside that rectangle. Only the sky, meadow, flowers, sun, and shell trim run through the border. The build writes `template-check.png` that outlines the safe area, plus `crop-1.91.png` (the tighter aspect used by social feeds) and `thumbnail-400.png` for readability checks.

## Requirements

- Python 3.10+
- Pillow, numpy, fonttools, and `termrec` (the same dependencies as the README media):

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or for local development beside the repos:
python3 -m pip install -e ../termrec
```

## Build

```sh
python3 tools/social-preview/build_social_preview.py
```

Outputs:

- `assets/social-preview.png` — the 1280 × 640 poster
- `target/social-preview/preview.png` — copy for inspection
- `target/social-preview/template-check.png` — poster with the 40pt safe-area outline
- `target/social-preview/crop-1.91.png` — centre crop used by ~1.91:1 feed cards
- `target/social-preview/thumbnail-400.png` — 400 × 200 readability check

Options:

```sh
# Write somewhere else, or skip the QA folder
python3 tools/social-preview/build_social_preview.py --out /tmp/termagotchi-social.png
python3 tools/social-preview/build_social_preview.py --no-qa
```

The PNG is deterministic: the scenery uses a fixed random seed, and sprites and type are laid out at fixed coordinates. Upload `assets/social-preview.png` under **Settings → Social preview** in the GitHub repository to publish it.
