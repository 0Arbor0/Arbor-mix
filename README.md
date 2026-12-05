# Arbor-mix (NVIDIA)

> [!IMPORTANT]
> **This repository is closed (2026-12-05).** Arbor-mix is no longer developed
> or supported, and the repository is now archived (read-only). Issues and pull
> requests are no longer accepted.
>
> **Where to go instead:** we are now testing **larp (CNF Build)**, an
> open-source Xbox Series to Windows compatibility layer:
> **https://github.com/gamingwithhomie/larp**
>
> Thanks to everyone who tested Arbor-mix.

> **NVIDIA only.** Arbor-mix is made for **NVIDIA GeForce RTX** cards: both
> release exes are locked to DLSS Quality, and everything here was built and
> measured on an RTX card. AMD Radeon and Intel Arc cards are not supported
> and were never tested.

**Arbor-mix** is a compatibility layer that runs an Xbox Series (GDK) title
natively on Windows, from files you supply yourself. It is a fork of the
open-source VIctory family (see [Credits](#credits)), tuned for **NVIDIA
GeForce RTX** cards, and it aims for one thing first: a **steady frame rate**.
Every change in it was measured A/B on the same route, over two runs or more,
and kept only if the gain was outside the noise.

> **This repository contains no game files, code or assets**, and none are
> distributed with its releases. You need your own copy of the title. Arbor-mix
> is not affiliated with or endorsed by Microsoft/Xbox, NVIDIA, AMD or the
> game's developer or publisher. Official downloads come only from this
> repository's [Releases](https://github.com/0Arbor0/Arbor-mix/releases).

> **Known issues in v1.0.1 (2026-12-05).** Thanks to everyone testing
> Arbor-mix. The current release still has rough edges:
>
> - some setups still get black or missing shading on a clean cache;
> - the "PRELOADING AGAIN" notice can promise 10–30 minutes even when it takes
>   about a minute;
> - if DLSS fails at runtime, the game keeps running without upscaling and
>   doesn't say so.
>
> Fixes are coming in the next updates. Please report problems in
> [Issues](https://github.com/0Arbor0/Arbor-mix/issues) with the play log and a
> screenshot (see [issue #1](https://github.com/0Arbor0/Arbor-mix/issues/1) for
> where the logs are); every report helps.

## Status

*As of 2026-12-02.* Measured on one PC: Ryzen 7 9700X, 32 GB RAM, GeForce
RTX 5070 Ti (16 GB), Windows 11, Series X profile, 2560x1440 output with
DLSS Quality (about 1706x960 rendered), no frame generation, ray tracing off. The
`Arbor-mix-pw.exe` row is at the PortWatch Lab spec instead (3840x2160
output, 2560x1440 rendered).

| | Result |
| --- | --- |
| Our test route (cutscene, then open world), frame cap lifted | 31.0 fps average over three runs, no frame over 100 ms, worst frame 91 ms |
| Against our previous profile (before the visual fixes and the read-back pool), same route | same average (31.0 vs 31.0), 15% fewer frames over 50 ms |
| `Arbor-mix-fps.exe` (1440p output, cap lifted), two short check runs | 38.8 to 39.9 fps |
| `Arbor-mix-pw.exe`, PortWatch Lab spec | holds the game's own 30 fps |
| First start | prepares the pipelines before the game opens: about 13 minutes, once per version (the long part comes on the second start, see [First start](#first-start-what-you-will-see)) |

Other cards and processors were not measured by us. Ray tracing is off on
purpose: the title's ray-traced passes cost more CPU time than this build
has to spare.

## Download

Two files in [Releases](https://github.com/0Arbor0/Arbor-mix/releases/latest),
built from this source. Take one, put it next to your own
`game_scarlett_master.exe` and start it. Check the SHA-256 printed on the
release page before you run it.

| File | For |
| --- | --- |
| `Arbor-mix-fps.exe` | playing: the measured profile (1440p output, DLSS Quality) with the frame cap lifted |
| `Arbor-mix-pw.exe` | the PortWatch Lab test spec (1440p rendered, 4K output, DLSS Quality, no frame generation), frame rate as the game sets it |

Both are **locked builds**: the profile is compiled in, so `--set`,
`VICTORY_*` environment variables and the F1 menu are ignored, and the
pipeline preload on the first start cannot be skipped. That way a test run
is always the build as measured. To change settings, build from source
(below): the same profile is then only the default.

## First start: what you will see

The release files prepare the game's pipelines (its shaders) before the game
opens. This happens in a **console window**, as text with a counter. The
game's own window opens only when the preload is done. It is neither a
freeze nor a black screen: **let it finish**.

| Start | Preload |
| --- | --- |
| First (clean install) | short: a few minutes |
| Second | again, and this is the long one: the pipelines noted during the first session. About 13 minutes on a Ryzen 7 9700X, longer on smaller CPUs |
| Third and later | none, until a new version of this build, or until the game has noted many new pipelines |

A preload that was interrupted goes on from where it stopped at the next
start. After an update from an earlier version, the first start is the long
one: the pipelines are already noted.

- **DLSS files, once.** `Arbor-mix-pw.exe get-dlss` fetches NVIDIA's DLSS
  files, and has to be done once; the exe also asks for it by itself when it
  is opened in a terminal. The PortWatch profile needs DLSS, so it needs an
  NVIDIA GeForce RTX card.
- **`get-d3d12` is not needed on an up-to-date Windows 11**: its own
  Direct3D 12 runs shader model 6.8. It is only for Windows 10 and for
  systems without shader model 6.6.
- **`Arbor-mix-pw.exe` always puts out 4K** (the scene at 1440p, DLSS
  Quality), also on a monitor that is not 4K.
- **Memory.** Measured on a GeForce RTX 5070 Ti (16 GB): about 14.4 GB of
  video memory and almost 30 GB of RAM in use in the open world. Cards with
  8 to 12 GB and PCs with 16 GB of RAM were not tested, and are probably not
  enough for this profile.
- **HDR** was not tested.

## The profile

**No settings to set.** A build from source (`victory play`) starts with the exact
profile this build was measured with. Nothing has to be put into the
environment; the F1 menu and `--set NAME=value` still go over it if you want
(source builds only; the release exes ignore both).

| On by default in Arbor-mix | What it does |
| --- | --- |
| `VICTORY_SUBMIT_SPLIT=1` | prepares a submission while the last one is sent (port of upstream #3854) |
| `VICTORY_PORT_CONSTANTS=1`, `VICTORY_PORT_L0=1` | the title's constants heap in place, and its 32-bit graphics heap as a CUSTOM write-back L0 heap at its own addresses |
| `VICTORY_WINDOWS_BAR_MB=3072`, `VICTORY_CARD_WINDOWS_MB=1024` | card write windows (Resizable BAR) |
| `VICTORY_FORCE_PRESSURE=1`, `VICTORY_THIN_THREADS=6` | texture prefetch held back from the start; thin-list workers |
| `VICTORY_CARD_AWAKE=1`, `VICTORY_CARD_CPU_HEAP=1`, `VICTORY_PARTIAL_WRITTEN=1`, `VICTORY_PIPELINE_WAIT_MS=25` | as in every measured run |
| `VICTORY_EARLY_DEPTH=1` | pixel programs keep the console's early depth test |
| `VICTORY_READBACK_POOL=1` + relay wait with a deadline | read-back buffers reused instead of made per frame, and the relay no longer waits forever (port of minivi afe65856b); A/B: 28% fewer frames over 50 ms |
| ray tracing | **off** (the title's ray-traced passes cost too much CPU); ambient light stands in for it |

### Visual fixes on top

Only fixes that cost no measurable performance, and **no ray tracing**:

- `VICTORY_AMBIENT_SPECULAR=0`: vehicles no longer turn green or purple
  (a different colour each run), as upstream decided in 0338ec6ce.
- Upstream visual fixes that were still missing here, cherry-picked with `-x`
  (21 commits): confetti faces on prelude texture uploads, console swizzle and
  border sampler modes (#1636), the ambient raise kept inside its image
  (#3044), render-target XOR textures that can upload (#4441), wide non-XOR
  textures detiled a few columns at a time (#4545), stencil gather as unsigned
  texels (#4647), and the shader/lane fixes they depend on.
- Heat haze stays left out (it smears under DLSS). The program 02384a60fda6f2d0
  that was left out with it is drawn again: same fps, fewer frames over 50 ms.

### How it was measured

On one PC (GeForce RTX 5070 Ti 16 GB, Ryzen 7 9700X, 32 GB DDR5-6000), with an
automated open-world route driven by recorded input from the same save, 3
runs per side, alternating, first run of each new exe discarded (shader
warm-up), frame cap off so the CPU/GPU limit shows. Against foxhound
(297f58aee) on the same PC, same route, its own release profile:

| | fps (mean of 3) | frames > 100 ms per run | CPU ms per frame (layer) |
| --- | --- | --- | --- |
| Arbor-mix | **30.1** | 2.7 | ~20.5 |
| foxhound | 23.8 | 9.3 | ~29.7 |

Release check (same route, 3 runs per side, alternating), this release
against the measured profile without the visual fixes and read-back pool:

| | fps (mean of 3) | frames > 50 ms per run | frames > 100 ms per run | worst frame ms | CPU ms per frame |
| --- | --- | --- | --- | --- | --- |
| Arbor-mix v1 | **31.0** | **801** | **0** | **91** | **19.5** |
| profile before | 31.0 | 940 | 0.33 | 98 | 20.4 |

These are our numbers on our route, not PortWatch Lab results. In normal
play the title holds itself to 30 fps.

### Settings for a PortWatch Lab run

PortWatch Lab asks for 4K output rendered at 1440p with DLSS Quality and no
frame generation. With the release, just use `Arbor-mix-pw.exe`. From source, in the F1 menu: **SERIES X PICTURE 3840X2160**, **DLSS QUALITY**,
**FRAME GENERATION OFF** (or `victory play --res 4k --dlss quality`).

### Building it

See "How to run it" below; from this repository:

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
cargo build --release --locked -p victory
```

Then put `target\release\victory.exe` beside your own dump's
`game_scarlett_master.exe` and double-click it. A new exe's first start
builds its pipelines (the game restarts once by itself); expect low fps on
that first run only. For a locked build like the release files, add
`--features arbor-fps` or `--features arbor-pw`; its first start preloads
the pipelines instead (about 13 minutes on our PC).

Licence: GPL-3.0-or-later, as upstream ([LICENSE](LICENSE)). Arbor-mix's
own changes are the profile, the locked builds and the performance ports this
page lists; credits for everything else are [below](#credits).

---

*Upstream README (VIctory on NVIDIA) follows.*

# VIctory on NVIDIA

> **Reporting a problem?** Please attach **both** logs from the run that went
> wrong. Without them we can only guess. Paste `%LOCALAPPDATA%` into the address
> bar of File Explorer to get there.
>
> 1. **The play log**, in `%LOCALAPPDATA%\victory\logs\`: the newest
>    `victory-nvidia-play-<date>-<time>-<number>.log` (from `victory.exe`) or
>    `victory-nvidia-<date>-<time>.log` (from the script launcher). The window
>    shows its path at the start, on the line `Log: ...`.
> 2. **The crash log**: `%LOCALAPPDATA%\VIctory\data\7952987A\crashes.log`, and,
>    if there is one from that run, the newest `victory-<date>-<time>-<number>.crash.log`
>    in `%LOCALAPPDATA%\VIctory\data\7952987A\temp\`.
>
> Also say which GPU, Windows version (10 or 11) and release you used.

## Frame generation: what your card supports

| Your card | Frame generation | Limits |
| --- | --- | --- |
| GeForce RTX 40 and RTX 50 | **DLSS frame generation** | 2x on RTX 40; more than 2x (up to 6x) needs an RTX 50 |
| GeForce RTX 20 and RTX 30 | **AMD FSR 3 frame generation** (DLSS frame generation needs an RTX 40 or later) | **2x at most**. DLSS upscaling still works on these cards, so the Series X profile is fine |
| Other cards (no DLSS) | **AMD FSR 3 frame generation** | **2x at most, Series S profile only** (F1 menu, CONSOLE): without DLSS the game's own upscaler, which FSR 3 needs, only takes the Series S sizes. Not tested here |

- **At every start the game tells you** which one your card runs, and why
  not if it can't, at the top of the picture for the first 30 seconds (and
  in the console window).
- **F1 menu, FRAME GEN TYPE** (source builds; the release exes run without frame generation): AUTO (DLSS where the card has it, else FSR 3),
  DLSS, or FSR 3 (also on an RTX 40/50, if you prefer it). FRAME GENERATION
  switches it off or on.
- FSR 3 needs AMD's FidelityFX DLLs (`amd_fidelityfx_loader_dx12.dll` and
  `amd_fidelityfx_framegeneration_dx12.dll`, about 30 MB). They are AMD's and
  not part of this program. On a card without DLSS frame generation (or with
  FSR 3 chosen in F1) the first start of `victory.exe` asks once whether to
  download them from AMD's own GitHub (the FidelityFX SDK);
  `victory.exe get-fsr` does it later, and `Get-AMD-FSR.cmd` does it for the
  script launcher. Each file is checked against the copy this fork was tested
  with, and only loaded with AMD's valid signature. A `fidelityfx` folder next
  to `victory.exe`, or `VICTORY_FIDELITYFX_DIR`, works too.

## Quick start: how to run it

**The easy way: one file, nothing to build**

1. Download `Arbor-mix-fps.exe` (or `Arbor-mix-pw.exe`, see [Download](#download)) from the
   [latest release](https://github.com/0Arbor0/Arbor-mix/releases/latest). Where the text
   below says `victory.exe`, it means the file you downloaded.
2. Put it into the folder of **your own dump** of the title's Xbox Series
   build v1.0.2.1, next to `game_scarlett_master.exe`.
3. Double-click it. Windows may say the publisher is unknown (the file is not
   signed): "More info", then "Run anyway".

> **Release files are locked builds.** In `Arbor-mix-fps.exe` and
> `Arbor-mix-pw.exe` the profile is fixed: what this page says about the F1
> settings menu, `--set`, `victory-settings.txt` and `VICTORY_*` variables
> applies to a build from source only. Their first start prepares the
> pipelines before the game opens (about 13 minutes on our PC, with a progress
> line in the console); later starts skip it. The game's window opens only
> when that is done, and the long part comes on the second start: see
> [First start: what you will see](#first-start-what-you-will-see).

- The first start asks once whether to download NVIDIA's DLSS and frame
  generation files (about 70 MB) from NVIDIA's own GitHub. They are NVIDIA's
  and are not part of this program; say no and the game still runs, with its
  own upscaling and no frame generation.
- Settings, saves, caches, logs and NVIDIA's and AMD's files are kept under
  `%LOCALAPPDATA%\victory`. The one exception is on Windows 10. Its own Direct3D 12
  stops at shader model 6.5, and the game's translated shaders need 6.6. Without
  6.6 the game shows a black screen and closes within seconds. So the first start
  there offers to fetch Microsoft's newer Direct3D 12 runtime (the D3D12 Agility
  SDK, `D3D12Core.dll`, about 22 MB from nuget.org). It goes into a `D3D12`
  folder beside `victory.exe`. `victory.exe get-d3d12` does the same by hand.
  The file is checked against Microsoft's signature and the tested SHA-256.
  Windows 11 keeps using its own runtime. A `D3D12` folder that is already
  there, for example from a repack or another guide (1.618, 1.620), is used
  at the version of its `D3D12Core.dll`. Before v2026.11.27.6 that version
  had to be 1.614, or Windows refused Direct3D 12 with `0x887E0003` (the
  fix in .4 and .5 did not take effect).
- C: drive full? Set `VICTORY_HOME` to another folder, once, in a command
  prompt: `setx VICTORY_HOME D:\victory`. Then start victory.exe from a new
  window. Settings, saves, caches, logs and the downloads all go there
  instead of `%LOCALAPPDATA%\victory`. To keep what you have, move that
  folder's contents there first.
- You need Windows 10 or 11, 32 GB of RAM or more, an SSD and an NVIDIA
  GeForce RTX card with a recent driver. This repository and its releases
  contain no game files.
- **Builds from source with frame generation ready: the first start of each new version restarts by itself once.** A new
  `victory.exe` runs at about 14 fps on its first start, and normally from then
  on. So the first start plays about 20 seconds, says so at the top of the
  picture, and starts the game again. It doesn't happen again for that version
  (a mark is kept in `%LOCALAPPDATA%\victory\warmed`).
- RTX 20 and 30 cards can try DLSS frame generation with the
  [MFG Unlocker](https://github.com/dashdogy/MFG-Unlocker) mod (not ours, and
  not tested with this fork, which was only run on an RTX 50). Not in the
  release exes, which do not load it. It is an option,
  off by default: **F1, MFG UNLOCKER, ON**, then restart. On, the next start
  downloads it by itself from the mod's own GitHub release (v1.7.2, about 5 MB,
  checked against the SHA-256 its author published) into
  `%LOCALAPPDATA%\victory\mfg-unlocker`, and every start loads it. Nothing is
  renamed or copied. On an RTX 20 or 30 the first start also asks once (No unless
  you type y). `victory.exe get-mfg` downloads it by hand. The mod writes its own
  `RTXMFG-...` logs and settings beside `victory.exe`, and Backspace opens its
  menu. The start's notice says "UNLOCKED BY A MOD" and the log says it was
  loaded. If the game crashes or frame generation fails, turn it off in F1 (or
  add `VICTORY_MFG_UNLOCKER=` to `%LOCALAPPDATA%\victory\victory-settings.txt`).
  FSR 3 frame generation (2x) is the supported way on those cards. A
  `winmm.dll` copy of the mod beside `victory.exe` still works too.

**In the game**

- **F1** brings up the settings menu (arrow keys pick and change, Enter does
  it): DLSS, frame generation, frame rate cap and more.
- **F3** shows the stats panel (frame rate, frame generation, draws, GPU and
  memory numbers).

**Building it yourself instead**

Install [Rust](https://rustup.rs) and the
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
with "Desktop development with C++", then in PowerShell:

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
.\Get-NVIDIA-DLSS.cmd
powershell -ExecutionPolicy Bypass -File scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

Put the path to **your** `game_scarlett_master.exe` in the last line. The
first start builds the layer, which takes a few minutes.

Options, requirements in full and the details are under
[How to run it](#how-to-run-it).

A fork of VIctory, a compatibility layer
that runs an Xbox Series title natively on Windows from files **you** supply,
tuned for **NVIDIA RTX** cards.

> **This repository contains no game files, code or assets.** You need your
> own legally obtained copy of the title. It is not affiliated with or endorsed
> by the title's developer or publisher, nor by NVIDIA. See
> [docs/asset-policy.md](docs/asset-policy.md).

## Built from many projects, and from running every one of them

This repository did not come from one place, and the base it stands on today
is the end of a long comparison, not the start of the work. Over several weeks
we built, ran and measured many projects on the same NVIDIA PC: Leonida,
Marvisak's VIctory,
[fxceless's fork](https://github.com/fxceless/victory-fork),
[the 7900 XTX fork](https://github.com/avatarmanz/VIctory-7900XTX),
[Belobug's](https://github.com/Belobug/VIctory-Belobug-AMD),
[DexNom's](https://github.com/DexNom/VIctory),
[CGBJ's cool_fox](https://github.com/codec-d/cool_fox), Kelvaroq's, Neptune,
xcl (another layer for the same title) and then
[foxhound](https://github.com/readmet3xt-lab/foxhound). On each we found what
stopped it on an RTX card, fixed or worked around it, measured the result, and
carried what we learned to the next. Every pull request sent here was built
and run on the same card before it was merged. No single project got here
alone, and choosing the base that runs best was only one result of that work.

### What this fork brings

Not one fix but a long line of them: days of work, much of it around the clock,
across every one of those codebases, more than 300 measured runs on the same
RTX PC, and each fault chased towards its cause before the next build. In rendering, in
speed, in the picture and in simply being able to play it:

**Rendering fixes**

- **Draws no longer skipped on NVIDIA.** NVIDIA caps the view heap below what
  the title asks for; thousands of draws a frame were dropped, the screen
  rarely updated and the character jumped from place to place. The pool of
  descriptor slots was reworked until almost none were.
- **Menus, loading screens and subtitles on Series S**, black until then (the
  interface plane laid over the game), and **faces that move** (their network
  carried through as integers): ported from fxceless's pull requests 1189 and
  927 and made to work on this card.
- **The intro video without flicker**: its frames came out of order.
- **Black blobs gone**: a single bad number from a shader, spread by blur and
  the upscaler into patches on faces and in the air, is caught where it is
  written.
- **White, hazy rooms explained and tamed**: the title's ray tracing was
  running with its structure builder off, so every ray missed. Which passes
  can be left out without filling the picture with rainbow glitter was worked
  out pass by pass.
- **The ray-tracing structure builder running on NVIDIA**, on CGBJ's renderer:
  the draws dropped for it went from thousands a frame to one.
- **White-outs with black holes further into the game** followed up in frames
  captured in play: thousands of draws a frame were being dropped there for
  that same missing structure.

**Speed**

- **Memory compares moved to the card**: 11 to about 22 frames a second on the
  base of the time.
- **Settings measured, not guessed**: one switch at a time, on the same scene,
  run after run.
- **The base itself chosen by measurement**: the same rooms went from 15-17
  frames a second to 26-30, at a higher resolution.
- **The 30 frames a second were the title's own frame interval**, not the
  layer's limit: found, and lifted.

**Picture and frames**

- **DLSS in place of the title's upscaler**, with its model and mode to choose.
- **DLSS frame generation with up to six frames shown for each one rendered**,
  switched and changed while playing, without a restart, once it was on at the
  start or made ready with `-FrameGenReady` (foxhound's is 2x, set at the start). By Streamline's own count it shows exactly 2, 4 and 6.
- **Why frame generation showed nothing on a full 12 GB card**, found and
  fixed: the card's memory is now shared out so that it has room.
- **The frame rate at the top left of the picture**: frames rendered a second
  and, with frame generation, frames shown (`FPS: 28.4  FG: 170.4`).

**Playing it**

- **The F1 settings menu**, in every build from source (not in the release exes): DLSS, frame generation, frame rate
  cap, console profile, picture size, the light estimates and the main speed
  switches, saved to `victory-settings.txt` and applied at the next start
  ("SAVE AND RESTART NOW" does that for you; lines marked LIVE change at once).
- **The F3 stats panel**, in every build: frame rate and frame time, frames
  shown with frame generation, draws, how busy the GPU and the submitting
  thread are, copies, RAM and VRAM. The menu switches it too.
- **Open water without dark blocks.** Two of the title's water light programs
  run on 32-lane cards only in a form that left whole tiles of the sea dark
  (around boats, along shores, under bridges) and cost about 15 ms of the
  card a frame. They are left out there: no blocks and 30 fps instead of 25
  on the first boat ride (RTX 5070), with water that is darker and bluer.
  WATER LIGHT in the menu (`VICTORY_WATER_LIGHT=1`) runs them again.
- **One command to play**: the launcher builds the layer the first time and
  applies what the menu saved.
- **`Get-NVIDIA-DLSS.cmd`**: the eight NVIDIA files that are loaded, about
  70 MB, taken out of NVIDIA's 263 MB release without downloading the rest.
  NVIDIA's licence does not let a repository carry them, so they come from
  NVIDIA.

**Tested, not assumed**

- Every pull request sent here was read line by line and, where it touched the
  game, built and run on this card before it was merged: ten so far.

Where each of these is today: this fork's own code in this tree is the F1
menu, the stats panel in every build, the water light switch, frame
generation from 2x to 6x with its live switching and memory handling, the
lifted frame rate cap, the frame rate line, the launcher and the NVIDIA file
fetcher. The foxhound line carries the descriptor slots, the
compares on the card, the interface plane and the face network in its own
form. The black-blob scrub, the graphics card picker and the ray-tracing
builder path were in the parent project's history, and come over as this base
turns out to need them.

### The base since 2026-11-26: foxhound

On 2026-11-26 this fork moved onto
[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)
(`02fc18a`, GPL-3.0-or-later). On the same PC it ran the same rooms at close to
twice the frame rate of what this fork had, at a higher resolution, so its
tree is now this one's, and this fork's own additions
are on top. What foxhound is and how it got there is in its own README, kept as
[docs/README-foxhound.md](docs/README-foxhound.md); its measurements are in
[docs/findings.md](docs/findings.md).

What foxhound brings:

- the Series X profile at a native 2560x1440;
- DLSS Super Resolution and DLSS Frame Generation through NVIDIA Streamline,
  loaded when the game runs (nothing of NVIDIA's is needed to build);
- an estimate of indirect light and of reflections in place of the title's ray
  tracing, and fewer stalls at scene cuts.

What this fork has on top of it is under
[What this fork brings](#what-this-fork-brings) above.

## Where it stands

Tested on one PC: Windows 11, Ryzen 7 9800X3D, 64 GB RAM, **GeForce RTX 5070
12 GB**; the title's Xbox Series build v1.0.2.1, Series X profile, 2560x1440
output, DLSS Quality. Frame rates are the layer's own count, in the opening
rooms.

| | |
|---|---|
| Opening rooms | mostly 26-30 frames a second rendered (33-38 ms a frame) |
| Frame generation | 2x to 6x on top of that: by Streamline's own count, exactly 2, 4 and 6 frames shown for each one rendered |
| Device losses, crashes | none in the measured runs |
| Before this base (Series S, 720p to 1080p by DLSS) | 15-17 frames a second in the same rooms |

foxhound's own measurements, on an RTX 4070 SUPER, are in its README.

What is known to be wrong:

- **No ray tracing.** The title's own is off (`VICTORY_BVH_BUILDER=1`, or the
  menu's RAY TRACING, turns it on: slow and with a broken picture on this
  base). An estimate stands in for indirect light and reflections.
- **Frame generation needs room in the card's memory.** The layer fills the
  card with textures up to its budget; with frame generation on from the start
  the launcher holds a fifth of the budget back (a little less while it is only
  ready), so a few more textures can come late. Switched on from the menu on a
  full 12 GB card it can still say that memory is past the budget; it then
  runs, perhaps unevenly.
- **Frames are only generated while the game's window has the focus**, and
  about a second passes after a change before they come.
- **The first run of every new build stutters** while the driver compiles
  pipelines (foxhound's README, *Warming up*, says how to make them ahead).
- "SAVE AND RESTART NOW" can leave the old game's process behind without a
  window; it goes when the PC restarts.
- What foxhound lists as wrong (the heat-haze pass left out, hitches in
  cutscenes) applies here too.

## How to run it

You need Windows 10 or 11 (x64), a CPU with AVX2, 32 GB of RAM or more, an
SSD, an NVIDIA GeForce RTX card with a recent driver (RTX 40 or later for frame
generation, with hardware-accelerated GPU scheduling on; more than 2x needs an
RTX 50), [Rust](https://rustup.rs) (the toolchain is pinned), the Visual Studio
Build Tools with "Desktop development with C++", and **your own dump** of the
title's Xbox Series build v1.0.2.1 (the folder with
`game_scarlett_master.exe`).

```powershell
git clone https://github.com/0Arbor0/Arbor-mix
cd Arbor-mix
copy victory.example.toml victory.toml      # then set game_dir to your dump's folder, outside this one
.\Get-NVIDIA-DLSS.cmd                        # once: NVIDIA's DLSS and frame generation files, about 70 MB
scripts\play-nvidia.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe'
```

The first start builds the layer (a few minutes). `Get-NVIDIA-DLSS.cmd` gets
NVIDIA's files from
[NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline) into
`nvidia-sdk\` (git-ignored). They are NVIDIA's, under NVIDIA's licences, which
are saved beside them; this repository does not carry them and may not. Nothing
is downloaded unless you run that file; `VICTORY_STREAMLINE_DIR` names another
folder if you have the Streamline SDK already.

`scripts\play-nvidia.ps1` is `scripts\play-foxhound.ps1` under the name this
fork has always had; its options:

| Option | What |
|---|---|
| *(none)* | Series X profile, 2560x1440, DLSS Quality, no frame rate cap, frame generation ready but off |
| `-FrameGen`, `-FrameGenX 4` | frame generation on from the start, 2 to 6 frames shown for each one rendered |
| `-Dlss off` / `dlaa` / `balanced` / `performance` | the title's own upscaling, or another DLSS mode |
| `-Fps 60` | a frame rate cap (30 is the title's own) |
| `-SeriesS` | the Series S profile: 1280x720 inside, faster, softer |
| `-Res 1080to1440` / `4k` | scene at 1080p upscaled by the title / the stock 3840x2160 output |
| `-FrameGenReady` | frame generation made ready but off, so the F1 menu can switch it while playing (costs frame rate: ready, frames go through Streamline's swap chain; without it, a change in F1 takes effect at the next start) |
| `-FgType auto` / `dlss` / `fsr` | which frame generation (see the top of this page); FSR 3's DLLs from `VICTORY_FIDELITYFX_DIR`, else `amd-sdk\FidelityFX\bin` here |
| `-Build diag` | the diagnostics build (slower; captures, timelines, recording time in the F3 panel) |
| `-More @{VICTORY_X='1'}` | add or override any switch |

What the F1 menu saved (`victory-settings.txt`) goes over these at every start;
delete that file to go back to them. Full screen: start the game, then run
`.\scripts\fullscreen.ps1` in another window. Logs go to
`%LOCALAPPDATA%\victory\logs`, saves to `%LOCALAPPDATA%\victory\data`.

If the menu works but loading a scene closes the game, see the
[Windows memory troubleshooting guide](docs/windows-memory.md). It shows how
to check memory on systems with 32 GB of RAM or GPUs with 8 GB of VRAM.

## How it works, and the findings

- [docs/README-foxhound.md](docs/README-foxhound.md): foxhound's own README
  (set-up by hand, warming up, its switches).
- [docs/architecture.md](docs/architecture.md): the layer's parts.
- [docs/findings.md](docs/findings.md): measurements behind the choices.
- [docs/dlss.md](docs/dlss.md): DLSS and Frame Generation.
- [docs/linux-proton.md](docs/linux-proton.md): building on Linux and first
  runs under Proton (experimental).
- [docs/fork-ray-tracing.md](docs/fork-ray-tracing.md): the title's ray tracing
  and the light estimate.
- [docs/asset-policy.md](docs/asset-policy.md): what may and may not be in this
  repository.

## Credits

A tree of other people's work with a little on top. This repository starts
from a single commit, so the authors are named here instead of in the history.
Arbor-mix is an independent repository, not affiliated with any of the
projects below.

- **VIctory-NVIDIA** by trustno1-coder and its contributors: the direct
  parent of Arbor-mix. The NVIDIA path (DLSS, frame generation, Reflex), the
  F1 menu, the one-file launcher and most of what this page describes are
  theirs; Arbor-mix adds the measured profile, the locked builds and its own
  performance ports on top.
- **[foxhound](https://github.com/readmet3xt-lab/foxhound)** by
  readmet3xt-lab: the base of VIctory-NVIDIA since 2026-11-26, and through it:
- **VIctory** by Marvisak and its
  contributors: the loader, the runtime services, the Direct3D 12 back end and
  the shader recompiler.
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**,
  **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**,
  **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**,
  **[DexNom/VIctory](https://github.com/DexNom/VIctory)**,
  **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**
  and the others foxhound's README names.
- Everyone who sent pull requests to VIctory-NVIDIA and to the projects above;
  their work is in this tree.
- Testing save sharing (F1 > EXPORT SAVE / IMPORT SAVE, source builds) with their own saves, in
  VIctory-NVIDIA's discussion #520:
  [DueTonight](https://github.com/DueTonight) and
  [mikan123pro](https://github.com/mikan123pro).
- NVIDIA Streamline, DLSS and Reflex are NVIDIA's; they are loaded at run time
  from a folder you supply.
- Much of this fork's code was written with
  [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as VIctory and foxhound. See [LICENSE](LICENSE); the one file
that is not covered is named in [docs/asset-policy.md](docs/asset-policy.md).
