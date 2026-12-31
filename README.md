# M427 Flanger

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M427 Flanger

```mermaid
flowchart LR
    M427__input(["RECEIVER"])
    M427__rack{{"RACK ON"}}
    M427__pre[/"PRE GAIN AND DRIVE"\]
    M427__in{{"IN"}}
    M427__oscillator(["SWEEP OSCILLATOR"])
    M427__range[["DELAY RANGE"]]
    M427__write(("INPUT PLUS FEEDBACK"))
    M427__line["DELAY LINE"]
    M427__read["FRACTIONAL READ"]
    M427__feedback[/"FEEDBACK"\]
    M427__mix(("MIX"))
    M427__post[/"DRIVE OUT AND TRIM"\]
    M427__output(["FLANGED FLOW"])
    M427__input --> M427__rack
    M427__rack --> M427__pre
    M427__pre --> M427__in
    M427__in --> M427__write
    M427__write --> M427__line
    M427__line --> M427__read
    M427__read --> M427__mix
    M427__mix --> M427__post
    M427__post --> M427__output
    M427__rack --> M427__output
    M427__in --> M427__post
    M427__in --> M427__mix
    M427__read --> M427__feedback
    M427__feedback --> M427__write
    M427__oscillator -.-> M427__read
    M427__range -.-> M427__read
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M427 Flanger** | A SWEPT COMB OF NOTCHES | [#reverb-3](https://xtm.wbsps.ca/#reverb-3) | new module | [wbs-flanger](https://github.com/WardBeckSystems/M427-Flanger.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A flanger for the Ward-Beck XTM and the Ward-Beck Audio Tap: the input mixed with itself a few milliseconds late, the lateness swept slowly, so a comb of notches moves up and down. For promos and music shows.

A free number in the M42x range. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.5
([XTM.WBSps.ca#142](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/142)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M427 Flanger

#### What it is for

The M427 makes the sweeping sound of a jet over a sound. It mixes the sound with a copy that is a few milliseconds late, and moves that time slowly. Use it for promos and music shows.

#### How it works

The Audio Tap runs the M427 as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .Flanged at the end; the source flow does not change. The late copy removes some tones and leaves others, so the sound has notches. The delay moves between DELAY and DELAY plus DEPTH, at most 10 ms, and the notches move with it.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .Flanged, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Notch screen** | Shows the range in which the first notch moves, in Hz. |
| 3 | **DELAY ms** | Sets the shortest delay, from 0.1 to 10 ms. It starts at 1 ms. |
| 4 | **DEPTH ms** | Sets how much the delay moves, from 0 to 10 ms. It starts at 3 ms. |
| 5 | **RATE Hz** | Sets the speed of the movement, from 0.02 to 10 Hz. It starts at 0.25 Hz, which is one sweep in 4 s. |
| 6 | **FEEDBACK** | Sends the late copy back to the start, from −95 to +95 %. It starts at +50 %. The minus side sounds hollow. |
| 7 | **MIX %** | Sets the balance between the source and the late copy, from DRY to WET. It starts at 50 %, where the effect is strongest. |
| 8 | **WIDE** | The white key moves the second channel a quarter turn later, so the sweep goes from side to side. It starts in. |
| 9 | **Masking tape** | A strip to write on. Click it to write, to colour it or to draw on it. |
| 10 | **IN lamp** | The red lamp lights while the module is in. |
| 11 | **FLG** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to put a slow jet sweep on music

1. Push the bottom screw, pick the source at RECEIVER, then push the screw again.
2. Push FLG until the IN lamp lights.
3. Set MIX % to 50.
4. Turn RATE Hz to .1.
5. Turn DEPTH ms until the sweep is wide enough.
6. At an M470W, pick the .Flanged flow at HEADPHONE and push LISTEN.

**Result:** The sweep goes up and down once in 10 s.

#### How to make a hollow, metal sound

1. Turn DEPTH ms to 0.
2. Turn FEEDBACK to the minus side.
3. Turn DELAY ms until the tone suits the sound.

**Result:** The sound is hollow and does not move.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The sound does not sweep. | DEPTH ms is at 0, or MIX % is at DRY. | Turn DEPTH ms up, and set MIX % to 50. |
| The sound rings on one tone. | FEEDBACK is near one of its ends. | Turn FEEDBACK toward 0. |
| The effect disappears in mono. | WIDE moves left and right at different times. | Push WIDE out. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M427 Flanger" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: REVERB in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M427 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#reverb-3](https://xtm.wbsps.ca/#reverb-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. SET MIX to 50 for the deepest sweep.
5. TURN DEPTH for a wider sweep.
6. TURN RATE to set its speed.
7. LISTEN to the .Flanged flow at an M470W.
<!-- /made:use -->

The sweep starts at DELAY and goes up to DELAY + DEPTH, and back, once in each turn of RATE.

- MIX at 50 gives the deepest notches. At DRY you hear only the input.
- FEEDBACK to + makes the sweep sharper. FEEDBACK to − makes it hollow.
- WIDE makes the left and the right sweep at different times. On a mono flow it does nothing.
- The red screen shows the range of the first notch, for MIX 50 and no FEEDBACK.
- Push the red key (IN, lettered FLG) to compare with the input.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| DELAY      | 0.1 … 10 ms | the sweep's short end |
| DEPTH      | 0 … 10 ms | how much longer at the long end (at most 10 ms) |
| RATE       | 0.02 … 10 Hz | the sine LFO |
| FEEDBACK   | −95 … +95 % | + deepens, − hollows |
| MIX        | 0 … 100 % | dry … wet (50 %: the deepest notches) |
| WIDE       | in / out | the second channel's sweep a quarter turn behind |

Meters: `delay_ms` (now), `lo_ms`, `hi_ms`, `notch_lo_hz`, `notch_hi_hz` (the first notch's range, on the red screen), `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M427 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M427 | out | `wbs-rack-m427`, named `<source>.Flanged` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m427/delay_ms` is `GetRacksM427DelayMs` and `SetRacksM427DelayMs`; by OSC, the address `/racks/m427/delay_ms`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M427.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M427",
  "module": "M427",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "delay_ms": 1,
    "depth_ms": 3,
    "rate_hz": 0.25,
    "feedback_pct": 50,
    "mix_pct": 50,
    "wide": true,
    "pre_gain_db": 0,
    "…": "3 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M427","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M427","settings":{"delay_ms":1}}'
curl -s localhost:8467/api/racks -d '{"id":"M427","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m427/on` | M427 · IN | bool | true, false | – | – | get, set |
| `racks/m427/insert` | M427 · INSERT | bool | true, false | – | – | get, set |
| `racks/m427/delay_ms` | M427 · DELAY | number | 0.1 … 10 | ms | 0.01 | get, set |
| `racks/m427/depth_ms` | M427 · DEPTH | number | 0 … 10 | ms | 0.01 | get, set |
| `racks/m427/rate_hz` | M427 · RATE | number | 0.02 … 10 | Hz | 0.01 | get, set |
| `racks/m427/feedback_pct` | M427 · FEEDBACK | number | −95 … 95 | % | 1 | get, set |
| `racks/m427/mix_pct` | M427 · MIX | number | 0 … 100 | % | 1 | get, set |
| `racks/m427/wide` | M427 · WIDE | bool | true, false | – | – | get, set |
| `racks/m427/pre_gain_db` | M427 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m427/pre_drive` | M427 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m427/out_drive` | M427 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m427/out_db` | M427 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-flanger`](https://github.com/WardBeckSystems/M427-Flanger.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const DELAY_MILLISECONDS: (f32, f32) = (0.1, 10.0)` | The range of DELAY, milliseconds: the short end of the sweep. |
| `const DEPTH_MILLISECONDS: (f32, f32) = (0.0, 10.0)` | The range of DEPTH, milliseconds: how much longer the long end is. |
| `const RATE_HERTZ: (f32, f32) = (0.02, 10.0)` | The range of RATE, hertz: the speed of the sweep. |
| `const FEEDBACK_PERCENT: (f32, f32) = (-95.0, 95.0)` | The range of FEEDBACK, percent. |
| `const MIX_PERCENT: (f32, f32) = (0.0, 100.0)` | The range of MIX, percent: 0 dry, 100 wet. |
| `const LONGEST_MILLISECONDS: f32 = 10.0` | The longest delay, milliseconds. |
| `fn lagrange(position: f64) -> [f64; 4]` | The four third-order Lagrange weights for reading `position` (0 … 3) samples after the first of four. |
| `struct M427` | The M427: its controls, the lines, the LFO and the meters. |
| `fn new() -> M427` (`M427`) | In, DELAY 1 millisecond, DEPTH 3 milliseconds, RATE 0.25 hertz, FEEDBACK +50 percent, MIX 50 percent, WIDE in. |
| `fn range_milliseconds(&self) -> (f32, f32)` (`M427`) | The sweep's range, milliseconds: DELAY … DELAY + DEPTH, at most 10. |
| `fn notch_range_hertz(&self) -> (f32, f32)` (`M427`) | The first notch's range, hertz (MIX 50 percent, no feedback): 1 / 2τ at each end. |
| `fn set_phase(&mut self, turns: f64)` (`M427`) | Sets the LFO's phase (turns). |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M427`) | Flanges `channels` (planar, in place). |
| `fn settings(&self) -> Value` (`M427`) | The settings, as the insert grammar has them. |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M427`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M427`) | The meters: `delay_ms` (now), `lo_ms` / `hi_ms` (the sweep), `notch_lo_hz` / `notch_hi_hz` (the first notch's range), `lamp` (IN). |

Insert id: `M427`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `delay_ms`, `lo_ms`, `hi_ms`, `notch_lo_hz`, `notch_hi_hz`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m427(id, rackBreak)` | [web/M427.ts](web/M427.ts) | Makes an M427 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `delay_ms`, `depth_ms`, `rate_hz`, `feedback_pct`, `mix_pct`, `wide`, `insert`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-flanger = { git = "https://github.com/WardBeckSystems/M427-Flanger.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! The M427 Flanger in a program of your own: make it, set it, give it a block of audio.

use serde_json::json;

fn main() -> Result<(), String> {
    let mut flanger = wbs_flanger::M427::new();
    // a slow, wide sweep
    flanger.set(json!({"rate_hz": 0.1, "depth_ms": 5.0, "feedback_pct": 60.0}).as_object().unwrap())?;
    // one block of 256 samples at 48 kilohertz, stereo: one slice for each channel, changed in place
    let (mut left, mut right) = (vec![0.1f32; 256], vec![0.1f32; 256]);
    flanger.process(48_000, &mut [&mut left, &mut right]);
    println!("the first notch sweeps {:?} Hz", flanger.notch_range_hertz());
    println!("meters: {}", flanger.meters());
    Ok(())
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-flanger` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M427` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Flanger.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/reverb-view.ts`):

  ```ts
  import { m427 } from '../../Flanger.WBSps.ca/web/M427';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

Use one `M427` for each flow: it keeps the delay lines of all the channels of that flow. `process` works in place, on
blocks of any length and any number of channels. A new sample rate or channel count starts with empty lines. It adds no
latency to the dry sound.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Flanger.WBSps.ca
```
<!-- /made:test -->

## MIDI 2.0

The draft profile is in [`midi/README.md`](midi/README.md) and `midi/profile.json` (plugin `racks`). The file lists the parameters of all the inserts of this plugin,
not only of this repository.
Both files are generated: do not edit them by hand.

## Install

There is no separate install step for the face: the build of the XTM includes it. The DSP (digital signal processing)
is part of the Audio Tap. To get a new M427, build and install the Audio Tap and the XTM.

## How it works

1. A sine LFO moves the delay between DELAY and DELAY + DEPTH.
2. The line is read between the samples by a 3rd-order Lagrange interpolator (the M423 Long Delay's), so the sweep is smooth and 0.73 ms is 0.73 ms.
3. FEEDBACK into the line; out (1 − MIX) × dry + MIX × delayed. With MIX 50 % and no feedback the first notch is at 1 / 2τ.

## Layout

- `rust/`: the DSP, crate `wbs-flanger` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M427`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M427`, `M427.2` …, output
  `<source>.Flanged`).
- `rust/examples/use_it.rs`: the DSP in a program of your own.
- `web/M427.ts`: the face, for the XTM.
- [module.json](module.json): the card of the module: its number, its engine and its guide.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
