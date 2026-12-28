# Block diagrams: Flanger.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M427 Flanger

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| RECEIVER | input | The source flow, 1 to 64 channels, read by the Tap racks worker (apps/racks) | – |
| RACK ON | switch | Audio pass-through (host: Audio Tap racks) | `racks/m427/on` |
| PRE GAIN AND DRIVE | gain | Host preamp: gain -20 to +40 dB, then soft clip tanh(k x)/tanh(k), k = drive/10 (Plugin-Core inserts/src/lib.rs) | `racks/m427/pre_gain_db` `racks/m427/pre_drive` |
| IN | switch | IN out: straight through | `racks/m427/insert` |
| SWEEP OSCILLATOR | generator | Raised cosine, 0.02 to 10 Hz; WIDE puts every second channel a quarter turn behind | `racks/m427/rate_hz` `racks/m427/wide` |
| DELAY RANGE | control | DELAY 0.1 to 10 ms up to DELAY + DEPTH (0 to 10 ms), at most 10 ms | `racks/m427/delay_ms` `racks/m427/depth_ms` |
| INPUT PLUS FEEDBACK | mixer | Sum written into the line | – |
| DELAY LINE | delay | Ring per channel of 10 ms plus 8 samples | – |
| FRACTIONAL READ | processor | Third order Lagrange over four samples at the swept delay | – |
| FEEDBACK | gain | -95 to +95 percent of the delayed signal | `racks/m427/feedback_pct` |
| MIX | mixer | (1 - MIX) x input + MIX x delayed, 0 to 100 percent | `racks/m427/mix_pct` |
| DRIVE OUT AND TRIM | gain | Host output stage: soft clip (drive 0 to 100 percent), then -20 to +20 dB (Plugin-Core inserts/src/lib.rs) | `racks/m427/out_drive` `racks/m427/out_db` |
| FLANGED FLOW | output | The output flow of the module | – |
