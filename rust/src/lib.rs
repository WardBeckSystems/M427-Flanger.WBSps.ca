// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M427, the Flanger: the input mixed with itself a few milliseconds late, the lateness swept slowly, so a comb of
//! notches moves up and down the spectrum. An effect for promotions and music shows.
//!
//! A free number in the M42x range (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item 3.5,
//! XTM.WBSps.ca#142; user, 2026-12-13: "use WBS catalogue model numbers", WBS (Ward-Beck Systems),
//! "each deserves its own repository"). This repository's DSP, wrapped as an insert by Ward-Beck-Plugin-Core
//! (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the XTM's (Ward-Beck XTM
//! console's) REVERB bucket 3 (EFFECTS ▸ REVERB).
//!
//! The signal, per channel:
//!
//! 1. The sweep: a sine LFO (Low-Frequency Oscillator) of RATE (0.02 … 10 hertz) moves the delay between DELAY and
//!    DELAY + DEPTH (DELAY 0.1 … 10 milliseconds, DEPTH 0 … 10 milliseconds; the sum at most 10 milliseconds). With
//!    WIDE in, the second channel's LFO is a quarter turn behind.
//! 2. The fractional delay: the line read between the samples by a third-order Lagrange interpolator (four samples;
//!    the interpolator of the M423 Long Delay), so the sweep is smooth and a delay of 0.73 milliseconds is 0.73
//!    milliseconds.
//! 3. FEEDBACK (−95 … +95 percent): the delayed signal fed back into the line. + deepens the notches into peaks between
//!    them; − moves the peaks onto the notches' places (the hollow sound).
//! 4. The output: (1 − MIX) × the input + MIX × the delayed (MIX 50 percent: equal, the deepest notches).
//!
//! The notches: with MIX 50 percent and no feedback, the comb 1 + z^−τ cancels at frequency (2 × whole number + 1) / 2τ,
//! so the first notch sweeps between 1 / (2 (DELAY + DEPTH)) and 1 / (2 DELAY): the face prints that range.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of DELAY, milliseconds: the short end of the sweep.
pub const DELAY_MILLISECONDS: (f32, f32) = (0.1, 10.0);
/// The range of DEPTH, milliseconds: how much longer the long end is.
pub const DEPTH_MILLISECONDS: (f32, f32) = (0.0, 10.0);
/// The range of RATE, hertz: the speed of the sweep.
pub const RATE_HERTZ: (f32, f32) = (0.02, 10.0);
/// The range of FEEDBACK, percent.
pub const FEEDBACK_PERCENT: (f32, f32) = (-95.0, 95.0);
/// The range of MIX, percent: 0 dry, 100 wet.
pub const MIX_PERCENT: (f32, f32) = (0.0, 100.0);
/// The longest delay, milliseconds. Why: DELAY + DEPTH stops here.
pub const LONGEST_MILLISECONDS: f32 = 10.0;
/// The shortest delay that the four samples of the read allow, samples. It counts only below 20 kilohertz: DELAY 0.1
/// milliseconds is 4.8 samples at 48 kilohertz.
const SHORTEST_SAMPLES: f64 = 2.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(name: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{name} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(name: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let number = value.as_f64().ok_or_else(|| format!("{name} must be a number"))? as f32;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{name} must be {lowest} … {highest}"));
    }
    Ok(number)
}

/// The four third-order Lagrange weights for reading `position` (0 … 3) samples after the first of four. Why: the
/// fractional read; exact at whole samples, a gain of 1 at zero frequency (Laakso and others 1996; the M423's).
pub fn lagrange(position: f64) -> [f64; 4] {
    let (from_0, from_1, from_2, from_3) = (position, position - 1.0, position - 2.0, position - 3.0);
    [-from_1 * from_2 * from_3 / 6.0, from_0 * from_2 * from_3 / 2.0, -from_0 * from_1 * from_3 / 2.0, from_0 * from_1 * from_2 / 6.0]
}

/// The M427: its controls, the lines, the LFO and the meters.
pub struct M427 {
    insert: bool,
    delay_milliseconds: f32,
    depth_milliseconds: f32,
    rate_hertz: f32,
    feedback_percent: f32,
    mix_percent: f32,
    wide: bool,
    shape: (u32, usize),
    lines: Vec<Vec<f32>>,
    write_position: usize,
    /// the LFO's phase, turns (0 … 1)
    phase: f64,
    /// the delay of the first channel now, milliseconds (the meter)
    now_milliseconds: f32,
}

impl Default for M427 {
    fn default() -> M427 {
        M427::new()
    }
}

impl M427 {
    /// In, DELAY 1 millisecond, DEPTH 3 milliseconds, RATE 0.25 hertz, FEEDBACK +50 percent, MIX 50 percent, WIDE in.
    /// Why: the classic jet sweep.
    pub fn new() -> M427 {
        M427 {
            insert: true, delay_milliseconds: 1.0, depth_milliseconds: 3.0, rate_hertz: 0.25, feedback_percent: 50.0, mix_percent: 50.0,
            wide: true, shape: (0, 0), lines: Vec::new(), write_position: 0, phase: 0.0, now_milliseconds: 1.0,
        }
    }

    /// The sweep's range, milliseconds: DELAY … DELAY + DEPTH, at most 10. Why: the face prints it, the tests check it.
    pub fn range_milliseconds(&self) -> (f32, f32) {
        (self.delay_milliseconds, (self.delay_milliseconds + self.depth_milliseconds).min(LONGEST_MILLISECONDS))
    }

    /// The first notch's range, hertz (MIX 50 percent, no feedback): 1 / 2τ at each end. Why: the face prints it.
    pub fn notch_range_hertz(&self) -> (f32, f32) {
        let (shortest, longest) = self.range_milliseconds();
        (500.0 / longest, 500.0 / shortest)
    }

    /// Sets the LFO's phase (turns). Why: the tests freeze the sweep at one end.
    pub fn set_phase(&mut self, turns: f64) {
        self.phase = turns.rem_euclid(1.0);
    }

    fn shape(&mut self, rate: u32, channel_count: usize) {
        if (rate, channel_count) == self.shape {
            return;
        }
        self.shape = (rate, channel_count);
        let length = (LONGEST_MILLISECONDS as f64 * 1e-3 * rate as f64).ceil() as usize + 8;
        self.lines = vec![vec![0.0; length]; channel_count];
        self.write_position = 0;
    }

    /// Flanges `channels` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        if !self.insert {
            return;
        }
        self.shape(sample_rate, channels.len());
        let rate = sample_rate as f64;
        let length = self.lines[0].len();
        let (shortest, longest) = self.range_milliseconds();
        let (shortest, span) = (shortest as f64, (longest - shortest) as f64);
        let step = self.rate_hertz as f64 / rate;
        let feedback = self.feedback_percent / 100.0;
        let (wet, dry) = (self.mix_percent / 100.0, 1.0 - self.mix_percent / 100.0);
        let frames = channels[0].len();
        for frame in 0..frames {
            for (channel_index, channel) in channels.iter_mut().enumerate() {
                let phase = self.phase - if self.wide && channel_index % 2 == 1 { 0.25 } else { 0.0 };
                // 0 … 1 over the sweep: (1 − cosine) / 2, so phase 0 is DELAY and phase 0.5 is DELAY + DEPTH
                let sweep = 0.5 - 0.5 * (std::f64::consts::TAU * phase).cos();
                let milliseconds = shortest + span * sweep;
                if channel_index == 0 {
                    self.now_milliseconds = milliseconds as f32;
                }
                // read τ samples ago: the four samples around it, the Lagrange weights at position 1 + fraction
                // Not less than SHORTEST_SAMPLES: the newest sample in the line is one sample old, so a shorter read would take
                // the oldest sample of the line for a newer one, and FEEDBACK would then grow without end.
                let delay_samples = (milliseconds * 1e-3 * rate).max(SHORTEST_SAMPLES);
                let base = delay_samples.floor() as usize;
                let fraction = delay_samples - base as f64;
                let line = &self.lines[channel_index];
                // samples at write − (base − 1), write − base, write − (base + 1), write − (base + 2): the read is at
                // position 1 + fraction in them
                let at = |back: isize| line[((self.write_position as isize - back).rem_euclid(length as isize)) as usize] as f64;
                let weights = lagrange(1.0 + fraction);
                let delayed = weights[0] * at(base as isize - 1) + weights[1] * at(base as isize) + weights[2] * at(base as isize + 1) + weights[3] * at(base as isize + 2);
                let delayed = delayed as f32;
                let input = channel[frame];
                self.lines[channel_index][self.write_position] = input + feedback * delayed;
                channel[frame] = dry * input + wet * delayed;
            }
            self.write_position = (self.write_position + 1) % length;
            self.phase = (self.phase + step) % 1.0;
        }
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "delay_ms": self.delay_milliseconds, "depth_ms": self.depth_milliseconds, "rate_hz": self.rate_hertz, "feedback_pct": self.feedback_percent, "mix_pct": self.mix_percent, "wide": self.wide})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let (mut insert, mut delay, mut depth, mut rate, mut feedback, mut mix, mut wide) =
            (self.insert, self.delay_milliseconds, self.depth_milliseconds, self.rate_hertz, self.feedback_percent, self.mix_percent, self.wide);
        for (name, value) in changes {
            match name.as_str() {
                "insert" => insert = flag(name, value)?,
                "delay_ms" => delay = number(name, value, DELAY_MILLISECONDS)?,
                "depth_ms" => depth = number(name, value, DEPTH_MILLISECONDS)?,
                "rate_hz" => rate = number(name, value, RATE_HERTZ)?,
                "feedback_pct" => feedback = number(name, value, FEEDBACK_PERCENT)?,
                "mix_pct" => mix = number(name, value, MIX_PERCENT)?,
                "wide" => wide = flag(name, value)?,
                _ => return Err(format!("M427 has no setting '{name}'")),
            }
        }
        (self.insert, self.delay_milliseconds, self.depth_milliseconds, self.rate_hertz, self.feedback_percent, self.mix_percent, self.wide) =
            (insert, delay, depth, rate, feedback, mix, wide);
        Ok(())
    }

    /// The meters: `delay_ms` (now), `lo_ms` / `hi_ms` (the sweep), `notch_lo_hz` / `notch_hi_hz` (the first notch's
    /// range), `lamp` (IN).
    pub fn meters(&self) -> Value {
        let (shortest, longest) = self.range_milliseconds();
        let (notch_lowest, notch_highest) = self.notch_range_hertz();
        json!({"delay_ms": self.now_milliseconds, "lo_ms": shortest, "hi_ms": longest, "notch_lo_hz": notch_lowest, "notch_hi_hz": notch_highest, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(module: &mut M427, settings: Value) {
        module.set(settings.as_object().unwrap()).unwrap();
    }

    /// The level (decibels) a sine of `frequency` leaves `module` at, after 0.2 seconds to settle; the sweep frozen at
    /// `phase` (RATE at its lowest, so it moves less than 0.05 percent of the sweep in the test).
    fn gain_decibels(module: &mut M427, frequency: f32, phase: f64) -> f32 {
        module.set_phase(phase);
        let sample_count = 48000 / 2;
        let mut samples: Vec<f32> = (0..sample_count).map(|index| (std::f32::consts::TAU * frequency * index as f32 / 48000.0).sin()).collect();
        for block in samples.chunks_mut(256) {
            module.process(48000, &mut [block]);
        }
        let tail = &samples[9600..];
        let root_mean_square = (tail.iter().map(|sample| sample * sample).sum::<f32>() / tail.len() as f32).sqrt();
        20.0 * (root_mean_square * std::f32::consts::SQRT_2).log10()
    }

    #[test]
    fn notch_sweep_matches_the_set_range() {
        // The done-when of XTM.WBSps.ca#142: DELAY 0.73 milliseconds, DEPTH 4.1 milliseconds, MIX 50 percent, no
        // feedback. At the sweep's two ends (phase 0: 0.73 milliseconds; phase 0.5: 4.83 milliseconds) the first notch
        // is where 1 / 2τ puts it (684.9 hertz, 103.5 hertz), at least 40 decibels deep (the fractional delay: 35.04 and
        // 231.84 samples), and an octave off it the comb is near +3 decibels.
        let mut module = M427::new();
        set(&mut module, json!({"delay_ms": 0.73, "depth_ms": 4.1, "mix_pct": 50.0, "feedback_pct": 0.0, "rate_hz": 0.02, "wide": false}));
        let (notch_lowest, notch_highest) = module.notch_range_hertz();
        assert!((notch_highest - 684.93).abs() < 0.01 && (notch_lowest - 103.52).abs() < 0.01, "{notch_lowest} … {notch_highest}");
        for (phase, notch) in [(0.0, notch_highest), (0.5, notch_lowest)] {
            let deep = gain_decibels(&mut module, notch, phase);
            assert!(deep < -40.0, "phase {phase}: the notch at {notch} Hz is {deep:.1} dB");
            let peak = gain_decibels(&mut module, 2.0 * notch, phase);
            assert!(peak > -0.5, "phase {phase}: between the notches {peak:.1} dB");
        }
        // the delay meter walks the whole range in one LFO period, and no further
        set(&mut module, json!({"rate_hz": 2.0}));
        module.set_phase(0.0);
        let (mut shortest, mut longest) = (f32::MAX, f32::MIN);
        let mut block = vec![0.0f32; 64];
        for _ in 0..(24000 / 64 + 1) {
            module.process(48000, &mut [&mut block]);
            let delay = module.meters()["delay_ms"].as_f64().unwrap() as f32;
            shortest = shortest.min(delay);
            longest = longest.max(delay);
        }
        assert!((shortest - 0.73).abs() < 0.01 && (longest - 4.83).abs() < 0.01, "{shortest} … {longest}");
    }

    #[test]
    fn feedback_deepens_and_inverts() {
        // +80 percent: between the notches the comb peaks (> +6 decibels); −80 percent: the peaks sit where the +
        // notches were
        let mut module = M427::new();
        set(&mut module, json!({"delay_ms": 1.0, "depth_ms": 0.0, "mix_pct": 50.0, "feedback_pct": 80.0, "rate_hz": 0.02}));
        assert!(gain_decibels(&mut module, 1000.0, 0.0) > 6.0, "+: a peak at 1 / τ");
        set(&mut module, json!({"feedback_pct": -80.0}));
        assert!(gain_decibels(&mut module, 500.0, 0.0) > 6.0, "−: a peak at 1 / 2τ, where the notch was");
    }

    #[test]
    fn lagrange_and_out() {
        assert_eq!(lagrange(1.0), [0.0, 1.0, 0.0, 0.0]);
        assert!((lagrange(1.5).iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let mut module = M427::new();
        set(&mut module, json!({"insert": false}));
        let mut samples = vec![0.5f32; 480];
        module.process(48000, &mut [&mut samples]);
        assert!(samples.iter().all(|sample| *sample == 0.5));
        assert!(module.set(json!({"delay_ms": 20.0}).as_object().unwrap()).is_err());
        assert!(module.set(json!({"feedback_pct": -99.0}).as_object().unwrap()).is_err());
        assert_eq!(module.settings()["delay_ms"], json!(1.0));
        set(&mut module, json!({"delay_ms": 8.0, "depth_ms": 5.0}));
        assert_eq!(module.range_milliseconds(), (8.0, 10.0), "DELAY + DEPTH stops at 10 ms");
    }

    /// The feedback dies away at every rate, also with the shortest delay at a low rate.
    #[test]
    fn the_feedback_dies_away_at_low_rates() {
        for rate in [8_000, 11_025, 16_000, 22_050, 48_000] {
            for feedback in [-95.0, 95.0] {
                let mut flanger = M427::new();
                let settings = json!({"delay_ms": 0.1, "depth_ms": 10.0, "rate_hz": 0.02, "feedback_pct": feedback, "mix_pct": 100.0});
                flanger.set(settings.as_object().unwrap()).unwrap();
                let mut channel: Vec<f32> = (0..rate as usize).map(|sample| if sample < 100 { (sample as f32 * 1.7).sin() } else { 0.0 }).collect();
                flanger.process(rate, &mut [&mut channel]);
                let end = channel[rate as usize - 100..].iter().fold(0.0f32, |peak, sample| peak.max(sample.abs()));
                assert!(end < 0.01, "{rate} hertz, feedback {feedback}: {end}");
            }
        }
    }
}
