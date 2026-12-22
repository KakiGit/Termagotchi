<h1 align="center">✦ Termagotchi</h1>

<p align="center"><em>A cozy pixel-art companion that lives in your terminal — hatch an egg, raise it through six life stages, fill a Pocket Journal of badges and keepsakes, and play Catch the Stars.</em></p>

<p align="center">
  <a href="https://github.com/KakiGit/Termagotchi/actions/workflows/ci.yml"><img src="https://github.com/KakiGit/Termagotchi/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff9ec4.svg" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange.svg" alt="Rust 2024">
  <img src="https://img.shields.io/badge/dependencies-2-8fe3d1.svg" alt="Termforge + crossterm">
  <a href="https://github.com/sponsors/KakiGit"><img src="https://img.shields.io/badge/%E2%99%A5-Sponsor-ff69b4?logo=github&logoColor=white" alt="Sponsor KakiGit"></a>
</p>

<p align="center">
  <img src="assets/termagotchi.gif" alt="Termagotchi intro: one strolling pet swaps through Classic, Ember, Tide, Sprout and Floaty looks with matching shells, then Mochi hatches and grows from Egg to Elder, plays Catch the Stars, and sleeps under the stars in the terminal." width="1000">
</p>

> **Hatch** a new companion. Raise it through six life stages over about 48 hours. Feed it, play with it, keep it clean and well-rested — right inside your terminal, powered by [Termforge](https://github.com/KakiGit/termforge).

<p align="center">
  <a href="#quick-start"><strong>▶ Play now</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor Termagotchi</strong></a>
</p>

---

## ✨ Why you'll love Termagotchi

| | |
| --- | --- |
| 🥚 **A pet that grows with you** | Egg → Baby → Child → Teen → Adult → Elder over ~48 real hours. Pick from five sprite families — Classic, Floaty, Ember, Tide, or Sprout — at the start of every generation, with auto-suggested names and a rolled palette. [Meet the five companions ↓](#meet-the-five-companions) |
| 🍓 **Care that feels alive** | Feed, treat, play, clean, sleep, heal, train, and pet. Needs show through expressions, thought bubbles, particles, weather-like ambience, and a living pixel meadow — not a spreadsheet. |
| 🖼️ **Switchable shells** | **Meadow Mint** is the default green shell; press `T` to preview Berry Pop, Sky Scout, Honey Sun, Twilight Plum, or Frameless too. Patterned shell panels and pixel-art stickers frame the meadow, rounded keys are built into the lower deck, and the Pocket Journal unfolds directly on the shell screen with its tabs in the header and its controls in the lower lip. Your choice is remembered separately from the pet save. |
| 🎮 **Catch the Stars** | An 18-second pixel mini-game with a gliding basket, fruit, stars, rare Golden Stars, combo bonuses, 1–3 star ratings, and a proper result card. |
| 📖 **A Pocket Journal** | Permanent progress across generations: 60 badge tiers, a Hearth Level, an 18-look Field Guide, a Keepsake Album, three gentle Little Wishes, and a 96-piece Trinket Closet your companion can wear. No streaks, timers, or FOMO. |
| 🕰️ **Forgiving offline time** | Needs decay at half speed while you are away (capped at 8h); age keeps moving. Large gaps and laptop suspends get the same gentle policy with a “Welcome back” summary. |
| 🐣 **Three adult forms** | Training and care mistakes decide whether your pet becomes a **Spark**, **Dewdrop**, or **Pebble** — each with its own palette and adult/elder art. |
| 💾 **Crash-safe saves** | Versioned checksummed text saves, atomic writes, and backup recovery; older incompatible saves prompt for a fresh save. |
| 🪶 **Tiny and fast** | Written in Rust 2024 with original pixel art, powered by [Termforge](https://github.com/KakiGit/termforge) and `crossterm` — just two direct crates. |

---

<a id="meet-the-five-companions"></a>
## 🐾 Meet the five companions

Every generation begins with one of five little souls. Each has their own look, palette, six life stages, and a voice of their own.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/companions/clover.png" alt="Clover the Classic companion: Egg, Baby, Child, Teen, Adult, and Elder stages inside the Meadow Mint shell." width="480"><br>
      <b>Clover · Classic — The Meadow Regular</b><br>
      A round, steady little soul who loves snacks, routines, and slow evening walks. Easygoing, affectionate, and always happy to see you.
    </td>
    <td align="center" width="50%">
      <img src="assets/companions/cinder.png" alt="Cinder the Ember companion: Egg, Baby, Child, Teen, Adult, and Elder stages inside the Honey Sun shell." width="480"><br>
      <b>Cinder · Ember — The Hearth Keeper</b><br>
      Born from a spark on the coldest night, with a flame tail that glows brighter when loved ones come home. Brave, spirited, protective, and secretly soft.
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/companions/coral.png" alt="Coral the Tide companion: Egg, Baby, Child, Teen, Adult, and Elder stages inside the Sky Scout shell." width="480"><br>
      <b>Coral · Tide — The Shoreline Scamp</b><br>
      Washed in with the morning tide, collecting shells, songs, and shiny trinkets across the meadow. Playful, social, dramatic, and quick to laugh.
    </td>
    <td align="center" width="50%">
      <img src="assets/companions/fern.png" alt="Fern the Sprout companion: Egg, Baby, Child, Teen, Adult, and Elder stages inside the Berry Pop shell." width="480"><br>
      <b>Fern · Sprout — The Garden Friend</b><br>
      Grown from a seed dropped by a passing star, wearing new leaves like a tiny crown. Patient, thoughtful, nurturing, and quietly stubborn.
    </td>
  </tr>
  <tr>
    <td align="center" colspan="2">
      <img src="assets/companions/wisp.png" alt="Wisp the Floaty companion: Egg, Baby, Child, Teen, Adult, and Elder stages inside the Twilight Plum shell." width="480"><br>
      <b>Wisp · Floaty — The Daydreamer</b><br>
      Drifted in on a bedtime wish, following a little wisp wherever wonder leads. Gentle, curious, sleepy, and deeply loyal.
    </td>
  </tr>
</table>

---

## 📖 Meet the Pocket Journal

Press `J` anywhere on the meadow. The Journal opens inside whichever shell you chose: its five tabs settle into the shell header, the Hearth Level and badge counts sit at the top of the screen, and two paper pages open directly underneath. The pet keeps living while you browse, and everything is saved with your companion and carried across generations.

<p align="center">
  <img src="assets/journal-preview.png" alt="The Pocket Journal open inside the Meadow Mint shell: tabs in the header, Hearth Level and counters above two paper pages of badges." width="1000">
</p>

- **Badges:** 20 badge families across Care, Play, Growth, and Legacy, each with three tiers (60 in all). Locked badges show exactly how far along you are and what the next tier needs. Unlocks appear as a quiet gold ribbon over the scene, queue politely, and never interrupt a mini-game.
- **Hearth Level:** lifetime XP from successful care, finished games, evolutions, new looks, completed wishes, and badge tiers. It is a cozy title and progress bar in the Journal header — cosmetic prestige only, never a stat advantage.
- **Field Guide:** 18 look cards — three adult forms × six meadow tints. A look is discovered when a companion reaches Adult. Locked cards show their name and goal; discovered cards show their colour and a note.
- **Keepsake Album:** remembers your last 12 companions with name, generation, look, lifespan, and cause. The newest card appears first.
- **Little Wishes:** three small, non-expiring goals at a time, such as “Catch 5 stars” or “Share 3 meals.” Complete one, earn XP, and a fresh wish takes its place. No timers, no daily reset, no punishment for ignoring them.
- **Trinket Closet:** a fixed 96-piece catalog — 24 wearable designs, each in four finishes (**Classic**, **Gilded**, **Moonlit**, and **Rainbow**) — with one specific trinket tied to every task: the 60 badge tiers, 18 Field Guide looks, 12 Keepsake Album slots, and six repeatable Wish achievement stages (**1, 5, 15, 30, 60, 100** total wishes). Completion order never changes which item a task awards. Trinkets are purely cosmetic and come in three slots: **Head**, **Outfit**, and **Accessory**. Press `5` in the Journal to browse the collection, try any item on your live companion (even locked ones), and press `Enter` to wear or take it off. Locked items state exactly which task must be completed, such as “Earn Good Appetite ★★☆” or “Discover Classic Dewdrop in the Field Guide”. A new unlock fills an empty slot automatically; existing choices are never replaced. Ownership and outfit are account-wide, so they carry across death, hatching, and every new generation, while new trinkets keep a red dot on the Closet tab and their list row until highlighted. Badge, Field Guide, and Wish detail pages preview that task's exact next reward above the progress bar, and Closet navigation follows the visible row order from top to bottom.

Some badges celebrate care (Good Appetite, Bubble Buddy, Gentle Hands), play (Star Collector, Combo Crescendo, High Scorer, Lucky Star), growth (First Hatch, Perfect Childhood, Three of a Kind, Look Collector, Family Tree), and legacy (Golden Years, Keeper of Days).

Trinkets include the Star Cap, Berry Bib, Winner’s Rosette, Bubble Crown, Meadow Apron, Study Glasses, Heart Beret, Party Vest, Suds Scarf, Apple Beret, Rain Poncho, Memory Locket, Cozy Nightcap, Gardener Overalls, Lucky Bell, Explorer Hat, Starry Cape, Pearl Collar, Golden Halo, Cloud Pajamas, Bow Tie, Cupcake Hat, Royal Ruff, and Comet Monocle. Hats sit above the sprite, outfits cover the torso, and accessories perch at the face or neck across all five families, every growth stage, and both walking views. Item art lives in `assets/sprites/trinkets/` with separate front and right-facing side maps (plus optional behind-the-body side tails); fitting follows each companion's actual head, eyes, neck, and torso shape, and walking left mirrors the side art.

---

<a id="quick-start"></a>

## ▶ Quick start

**Requirements:** a recent stable Rust toolchain (edition 2024) and a terminal at least **50 × 13** cells. Truecolor is recommended; `NO_COLOR=1` gives a readable monochrome pixel ramp. Linux, macOS, and Windows terminals are supported by the crossterm layer. GPU acceleration uses headless EGL/GLES when available (Unix) for the entire game; otherwise the whole game runs on the CPU renderer.

```sh
# Run straight from source
cargo run --release

# Or install onto your PATH
cargo install --path .
termagotchi
```

```text
termagotchi [--save <PATH>]

    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

### Make it look sharper

- **Zoom out / use a smaller terminal font** to give Termagotchi more cells — the layout and pixel scenes scale with the grid.
- **HD 2×2 quadrant pixels are the default for the whole game.** Set `TERMFORGE_RESOLUTION=half` to switch the entire game to classic half-block cells (`1×2`) in one step.
- **GPU acceleration is automatic for the whole game.** Set `TERMFORGE_GPU=0` to force the CPU renderer everywhere (useful for remote sessions or debugging).
- `TERMFORGE_GRAPHICS=cell` disables Kitty graphics when you want plain cell output.
- `TERMAGOTCHI_REDUCED_MOTION=1` calms ambient animations.
- `TERMFORGE_DEBUG=1` starts with the `F3` diagnostics overlay visible.

> Legacy pre-rename engine variables and saves are still detected automatically where applicable.

> **A note on tmux and font size:** tmux/nested tmux cannot change your terminal font — panes inherit the outer emulator's font. For higher resolution, zoom or shrink the terminal font in your emulator profile, or use a larger grid. See [the Termforge engine notes](https://github.com/KakiGit/termforge/blob/main/docs/ENGINE.md) for the technical details.

---

## 🎮 Controls

| Input | Action |
| --- | --- |
| Name entry `←` `→` / `[` `]` | Choose a built-in sprite family or an installed custom model for the new generation |
| Name entry `Tab` | Cycle auto-generated cute name ideas (Markov chain) |
| `1` | **Meal** — restores satiety, adds a little weight |
| `2` | **Treat** — boosts happiness, costs a little health and weight |
| `3` | **Play** — start *Catch the Stars* (Child or older) |
| `4` | **Clean** — restores hygiene |
| `5` | **Sleep / wake** — recovers energy; the scene turns to night |
| `6` | **Medicine** — treats illness; serious illness needs two doses |
| `7` | **Train** — raises discipline (Child or older) |
| `8` | **Pet** — raises bond and a little happiness |
| `J` | Open / close the **Pocket Journal** |
| `W` `A` `S` `D` / arrows | Catch the Stars: move basket |
| `Enter` / click | Continue after a Catch the Stars result card |
| `1`–`5` / `Tab` / arrows | Journal: jump tabs, switch tabs, and select entries (or click tabs/rows and scroll with the wheel); in the Closet, `Enter`, clicking the selected row, or clicking the preview card wears or removes an owned trinket |
| `T` | Open the Shell Style picker — preview Meadow Mint, Berry Pop, Sky Scout, Honey Sun, Twilight Plum, or Frameless (`1`–`6` jump directly) |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Ctrl-C` | Open quit confirmation |
| `Esc` | Abort mini-game, close help / Journal / result card, cancel a prompt |
| **Mouse** | Main screen: click care actions and footer shortcuts (Help, Journal, Style, Studio, Save, Quit); Journal: click tabs, rows, compact prev/next hints, and Closet preview card, wheel to move selection; confirm dialog: click a choice; result card: click to continue; Studio: drag to orbit and wheel to zoom |
| `F2` | Debug builds (or `TERMAGOTCHI_DEBUG=1`): open the debug console to switch sprite family/stage/species, edit stats, or start a new generation (`newgen`); `Tab` completes commands and values |
| `F3` | Toggle engine debug overlay (FPS, frame stages, input latency, backend, resolution) |

All blocked actions explain themselves in the hint line.

---

## 🐣 How the pet works

- **Lifecycle:** Egg (1m) → Baby (10m) → Child (1h) → Teen (4h) → Adult (24h) → Elder (48h), about 48 real hours per life. Every stage has its own animated pixel sprite. The egg wobbles, cracks, and bursts into confetti when it hatches.
- **Sprite families:** choose **Classic** (legged meadow chibi), **Floaty** (no legs, hovering with a dreamy wisp), **Ember** (flame-tailed fox), **Tide** (fin-eared sea scamp), or **Sprout** (leaf-eared garden buddy) at the start of each new generation. Every family has its own front and two-frame side-walking sprites for every life stage and adult form, plus its own palette family.
- **Cute names:** the name screen suggests three names generated with an order-2 Markov chain (with backoff) trained on a small corpus of short pet names. Press `Tab` to cycle suggestions, type any name yourself, or press Enter to accept the highlighted idea.
- **A look of its own:** every egg rolls one of six cosmetic palette tints from its hatch seed, so two Spark siblings can still look different.
- **Animation:** the pet strolls back and forth across the meadow, turning to a side profile with alternating stepping legs while walking, bouncing with little dust puffs, and turning front-facing for pauses, sleep, and care actions. Plus idle breathing, blinking, hopeful hops, a fairy companion, drifting clouds, swaying flowers, petals, birds by day, stars and fireflies by night, and action particles (crumbs, hearts, bubbles, sparkles, confetti).
- **Needs:** satiety, happiness, energy, hygiene, health, bond, discipline, weight, and illness decay at different rates per stage. Sleep slows decay and restores energy; exhaustion puts the pet to sleep automatically.
- **Illness:** poor hygiene or hunger builds illness; a sick pet loses health each second. Medicine can take more than one dose and costs a little happiness. Clean, well-fed, rested pets recover unless overweight.
- **Care mistakes:** every 45 seconds with a critical need (very low satiety, happiness, hygiene, or untreated illness) adds a mistake.
- **Adult forms:** **Spark** (discipline 55+), **Dewdrop** (two or fewer care mistakes), or **Pebble** (everything else), each with its own palette and adult/elder art.
- **Death & legacy:** a pet can die from neglect or peacefully of old age at 48 hours. The moonlit death screen summarizes its life; `N` starts the next generation with a fresh egg.
- **Mini-game:** *Catch the Stars* lasts 18 seconds. Glide the basket to catch fruit (+2), stars (+4), and rare Golden Stars (+8), while dodging rocks (−3). Clean catches build a combo: every 5 catches adds +1 bonus point (up to +2), and a rock resets it. The HUD shows the live 1–3 star rating, combo, personal best, time, and score, and the last six seconds gently speed up. Finishing shows a result card with stars, catches, best combo, new best, and any badges or wishes earned. Finishing pays happiness (with a small bonus per star), bond, discipline, weight loss, and energy/satiety costs; aborting gives a smaller reward.
- **Time away:** needs decay at half speed for up to 8h, then pause; age always advances. Neglect cannot kill you while away, but old age still can. Large gaps like laptop suspend use the same policy and show a “Welcome back” summary.

Core balance constants live in [`src/game/balance.rs`](src/game/balance.rs); mini-game constants live in [`src/game/minigame.rs`](src/game/minigame.rs); badges, wishes, looks, and Hearth Level tuning live in [`src/game/journal.rs`](src/game/journal.rs); the fixed task-to-trinket map lives in [`src/game/rewards.rs`](src/game/rewards.rs); the trinket catalog and wardrobe equipment rules live in [`src/game/wardrobe.rs`](src/game/wardrobe.rs).

---

## 💾 Saves

The save path is chosen in this order:

1. `--save <PATH>`
2. `TERMAGOTCHI_SAVE`
3. `$XDG_DATA_HOME/termagotchi/save.txt`
4. `~/.local/share/termagotchi/save.txt`
5. `./termagotchi/save.txt` when no home directory is available

This version uses a fresh save format. Saves from older versions are not migrated; the recovery screen asks you to start a new save.

Saves happen after every care action, mini-game, on quit, and every 30 seconds while a living pet is active. The current pet and the Pocket Journal are stored together, so backups and recovery restore both.

- **Format:** versioned text (`TERMAGOTCHI 5 <checksum>`), explicit `key=value` fields, hex-encoded name, 64-bit FNV-1a checksum — no serializer dependency. Journal progress uses `j_` prefix fields, stable badge, wish, and trinket tokens, compact keepsake records, seen-trinket tokens, and per-slot equipped fields. Trinket ownership is derived from completed tasks rather than stored separately.
- **Atomic writes:** write + sync `save.txt.tmp`, copy the previous valid save to `save.txt.bak`, rename the temp file over the main save.
- **Recovery:** if the main file is unreadable, a recovery screen offers the backup, a new pet, or quitting without writing. A corrupt main file is never copied over a good backup. Starting a new pet from backup recovery keeps the backup’s Journal.
- **Older saves:** version-1 through version-4 saves are not migrated. Loading one shows an incompatibility message asking you to start a new save; the old file is left untouched. Seen and equipped trinket tokens are sanitized against current task completion on load.
- Unknown fields are ignored for forward compatibility; newer format versions are refused and left untouched.

---

## 🧩 Custom models

Community `.tmesh` character packs can sit in a `models/` folder beside the active save file (`~/.local/share/termagotchi/models/` by default). Their names then join the **Model** selector on the new-generation page. Selecting one shows a warning that a custom model may cause visual glitches or gameplay issues; model files are data only and are never executed.

A model must be a complete lifecycle sheet using Termforge's `21 × 20`, 3× supersampled `.tmesh` grid:

- `egg` in front view.
- `baby`, `child`, `teen`, `adult_dewdrop`, `adult_spark`, and `adult_pebble`, each with `front`, `side_a`, and `side_b` views (side views face right).

Each file declares its colours with the game's palette classes: `o` outline, `b` body, `l` light, `d` shade, `p` belly/skin, `c` cheek, `e` eye, `w` eye highlight, `a` accent, `h` accent highlight, and `m` mouth. The declared RGB values become the model's palette, and `e`/`w` drive blinking. Files are validated and baked in memory with the software renderer; oversized, incomplete, or malformed models are skipped with a notice, and a saved model that later disappears falls back to the saved built-in family.

---

## 🛠 Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

### Project layout

```text
src/main.rs              argument parsing; starts Termforge and runs App on it
src/lib.rs               library surface used by the binary
src/clock.rs             compatibility re-exports of Termforge timing helpers
src/rng.rs               small seeded xorshift PRNG
src/app.rs               game ShellGame implementation: screens, input, saves
src/game/                pure pet rules: needs, life stages, Catch the Stars
src/game/journal.rs      badges, Hearth Level, Field Guide, keepsakes, Little Wishes
src/game/rewards.rs      fixed task-to-trinket reward map and requirement text
src/game/wardrobe.rs     collectable trinket catalog and equip/seen rules
src/names.rs             order-2 Markov chain cute-name generator
src/store.rs             save codec, checksums, atomic writes, recovery, migration
src/custom.rs            community .tmesh discovery, validation, and sprite baking
src/ui/                  symbol bars, pixel scenes, sprites, pixel helpers
src/ui/journal.rs        Pocket Journal tabs, Trinket Closet, and detail pages
src/ui/trinkets.rs       trinket fit profiles, anchors, and finish palettes
src/ui/fit.rs            2D body rig extraction and view-aware item fitting
src/ui/result.rs         Catch the Stars result card
src/recorder.rs          opt-in deterministic captures for the README GIF + portraits
assets/                  README GIF, companion portraits, sprites, and Blender exports
assets/companions/       Five companion portraits showing every life stage
assets/models/           Blender source scene + deterministic .tmesh export
assets/sprites/trinkets/ Front/side pixel-art maps for every trinket design
tools/blender/           Blender model builder used through Blender Lab MCP
tools/record-gif/        Termagotchi GIF + portrait builders; rendering via termrec
.github/FUNDING.yml      GitHub Sponsors button configuration
.github/workflows/       CI and cross-platform release workflows
```

The reusable engine lives in its own repository: **[KakiGit/termforge](https://github.com/KakiGit/termforge)** and is published on **[crates.io](https://crates.io/crates/termforge)**.

The game rules have no terminal, filesystem, or clock dependency. `Game::advance(seconds)` and `Game::apply(action)` are pure state transitions; `App` implements Termforge's `ShellGame` trait and turns events into animation effects and messages. `Engine::start()` enters the terminal and creates the single `EngineGraphics` context (resolution mode + GPU/CPU backend), then `Engine::run_game(&mut app)` drives the loop. Every pixel scene goes through that shared context; Termforge's terminal layer diffs cells and emits only changes in one buffered write per frame. A dedicated input thread timestamps terminal events, the engine integrates elapsed simulation time between event timestamps, and `EngineMetrics` tracks FPS, update/draw/present timings, input latency, and backend choice for the F3 overlay and `TERMFORGE_LOG` diagnostics.

### Rebuilding the README GIF, companion portraits, and social preview

The demo banner is a deterministic capture of the real renderer, not a mock-up: the opt-in `demo-recorder` feature drives `App` at 100 × 28 cells and 25 fps. It opens with a cold-open lookbook hook — the same strolling pet swaps through all five sprite families and matching handheld shells on every beat — then cuts to the full Egg → Elder lifecycle, care actions, Catch the Stars mini-game, night sleep, sunrise, and outro card. The shared **[termrec](https://github.com/KakiGit/termrec)** toolkit rasterizes cells, adds chapter ribbons and the outro card, and the storyboard encodes the GIF. The feature adds no dependencies to the game.

The five companion portraits are captured from the same real app at 100 × 28 cells: each family in its matching shell, with Egg through Elder arranged as a stage board and the speech bubble hidden.

The repository social preview (`assets/social-preview.png`) is a 1280 × 640 poster composed from the game’s real sprites, palette, and typefaces. Its wordmark, pets, and install command all stay inside GitHub’s 40pt safe area.

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or for local development beside the repos:
python3 -m pip install -e ../termrec

# Lifecycle tour -> assets/termagotchi.gif
cargo run --release --features demo-recorder --bin record-demo -- target/demo-frames
python3 tools/record-gif/build_gif.py            # writes assets/termagotchi.gif (1000 × 560)
python3 tools/record-gif/build_gif.py --preview  # QA frames only, no encode

# Companion portraits -> assets/companions/*.png
cargo run --release --features demo-recorder --bin record-cast -- target/cast-frames
python3 tools/record-gif/build_cast.py           # writes the five 1000 × 560 stage boards

# Repository social preview -> assets/social-preview.png (1280 × 640)
python3 tools/social-preview/build_social_preview.py
```

`ffmpeg` is needed for encoding. See [`tools/record-gif/README.md`](tools/record-gif/README.md) and [`tools/social-preview/README.md`](tools/social-preview/README.md) for details.

### Regenerating sprites from the Blender models

The front and side-view pet sprites are generated from the Blender character models in [`assets/models/termagotchi.blend`](assets/models/termagotchi.blend). The model builder ([`tools/blender/build_termagotchi.py`](tools/blender/build_termagotchi.py)) exports a deterministic `.tmesh`; Termforge’s software 3D viewport projects it to 2D and the `pixel_art` module converts that render into the embedded sprite text assets.

```sh
# Optional: author/review the scene interactively via the Blender Lab MCP add-on.
# Run the builder inside Blender (MCP execute_blender_code or --background --python)
tools/blender/regenerate_sprites.sh
```

The script rebuilds all five sprite families in `assets/models/termagotchi.{blend,tmesh}` with Blender and regenerates the front sprites plus the two-frame `*_side_a` / `*_side_b` walking poses in `assets/sprites/` (`classic_*` assets keep their original unprefixed filenames). Output is deterministic: running it twice produces identical `.txt` files.

---

<a id="sponsor"></a>

## ♥ Sponsors

Termagotchi is free, open source, and built in public with Termforge, `crossterm`, and a lot of love for terminals. If it made you smile, helped you raise a companion, or you want more life stages, mini-games, and engine features:

<p align="center">
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor @KakiGit on GitHub →</strong></a>
  <br><br>
  <a href="https://github.com/KakiGit/Termagotchi"><strong>★ Star Termagotchi on GitHub →</strong></a>
</p>

Every star and sponsorship helps keep the updates — and the hatchlings — coming. ✦
