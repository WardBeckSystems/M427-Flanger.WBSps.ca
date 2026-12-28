# MIDI 2.0 profile: Flanger.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `racks/m427/delay_ms` | number |
| `racks/m427/depth_ms` | number |
| `racks/m427/feedback_pct` | number |
| `racks/m427/insert` | bool |
| `racks/m427/mix_pct` | number |
| `racks/m427/on` | bool |
| `racks/m427/out_db` | number |
| `racks/m427/out_drive` | number |
| `racks/m427/pre_drive` | number |
| `racks/m427/pre_gain_db` | number |
| `racks/m427/rate_hz` | number |
| `racks/m427/wide` | bool |

A further copy of a rack module is `racks/<module>-<number>/...`, with the same parameters.
