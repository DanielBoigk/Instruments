# MAESTRO velocity preset (CC BY-NC-SA 4.0)

`maestro-velocity.inpiano` sets the piano's *Velocity curve* to the single exponent that best maps
Disklavier MIDI velocities (MAESTRO v3.0.0) to the change of attack loudness the recordings show
(task T-048). It is **not** part of the plugin: its source is non-commercial (ADR-0007).

To use it, copy it into the user preset directory, where hosts that browse presets list it:

- Linux: `$XDG_DATA_HOME/Instruments/Piano/Presets` (usually `~/.local/share/Instruments/Piano/Presets`)
- macOS: `~/Library/Application Support/Instruments/Piano/Presets`
- Windows: `%APPDATA%\Instruments\Piano\Presets`

One exponent fits the measured curve only roughly (T-048 *Outcome*): it helps most for MIDI
from a Disklavier or for rendering MAESTRO performances.
