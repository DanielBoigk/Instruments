---
title: "Piano 11 — Radiation and room: what belongs to the instrument and what doesn't"
---
# Piano 11 — Radiation and room: what belongs to the instrument and what doesn't

> [!tip] Builds on
> [[piano-06-bridge-and-soundboard|06 Soundboard]]. Next: [[piano-12-fitting-to-recordings|12 Fitting to recordings]].

## Directivity

The soundboard is large compared with the wavelengths it radiates above a few hundred Hz, so its radiation is strongly **directional** and changes with frequency. The case and the open **lid** of a grand act as reflectors that send much of the treble towards the audience. The same note sounds different from the pianist's seat, from under the lid, and from the hall.

## Microphones

A recording is the piano **as seen by its microphones**: close microphones over the strings catch more hammer and treble, distant ones more of the room. Two microphones a metre apart see different soundboard responses and different arrival times, which is where a recording's stereo image comes from.

**Model:** one radiation response $h_\text{rad}$ per output channel ([[piano-06-bridge-and-soundboard|page 06]]), e.g. a left and a right "virtual microphone" — the same bridge force convolved with two responses. A "mic position" control in the plugin would switch or blend sets of responses.

## The room

In most recordings the **room reverb** is a large part of the sound: it lengthens decays, smears attacks and colours the spectrum.

- **Not part of the instrument.** The plugin produces a dry (or close-room) signal; reverb is the user's choice of reverb plugin. At most an option for a short "lid and case" early-reflection stage.
- **But it must be accounted for when fitting.** Decay times measured from a reverberant recording mix string decay with room decay; see [[piano-12-fitting-to-recordings|page 12]].
