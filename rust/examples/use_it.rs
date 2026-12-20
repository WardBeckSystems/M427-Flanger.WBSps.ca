// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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
