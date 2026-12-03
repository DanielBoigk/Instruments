# MAESTRO velocity preset (CC BY-NC-SA 4.0)

`maestro-velocity.inpiano` sets the piano's *Velocity curve* (−62.5 %) and *Hardest touch* (85)
so that Disklavier MIDI velocities (MAESTRO v3.0.0) give the change of attack loudness the
recordings show (tasks T-048, T-050): a Disklavier velocity of 85 or more strikes as hard as the
model's loudest layer. It is **not** part of the plugin: its source is non-commercial (ADR-0007).

To use it, copy it into the user preset directory, where hosts that browse presets list it:

- Linux: `$XDG_DATA_HOME/Instruments/Piano/Presets` (usually `~/.local/share/Instruments/Piano/Presets`)
- macOS: `~/Library/Application Support/Instruments/Piano/Presets`
- Windows: `%APPDATA%\Instruments\Piano\Presets`

The two parameters follow the measured shape within about ±0.8 dB per velocity bin from 30 to 94
(T-050 *Outcome*); it is meant for MIDI from a Disklavier or for rendering MAESTRO performances.
