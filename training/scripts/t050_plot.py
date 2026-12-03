"""T-050: plot Salamander's layer levels from training/results/salamander/t050_layers.csv (CC BY 4.0).

    python3 training/scripts/t050_plot.py   # needs matplotlib (a venv; nothing is installed globally)

Writes training/results/salamander/t050_layers.png: the attack level of each of the 16 layers relative
to v4 (the model's first layer) against the layer's MIDI velocity, one line per key, with the mean,
the model's law below the first layer before (40 dB/decade) and after T-050 (0.36 dB per MIDI step).
"""
import csv
import math
import pathlib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

RES = pathlib.Path(__file__).resolve().parents[1] / "results" / "salamander"
VEL = [13.5, 30.5, 35.5, 40, 45, 48.5, 53.5, 60.5, 68.5, 76.5, 84.5, 92.5, 100.5, 108.5, 116.5, 124]
rate = float(next(l for l in open(RES / "t050_below_first.toml")
                  if l.startswith("below_first_layer_db_per_velocity")).split("=")[1])
levels = {}
for r in csv.DictReader(open(RES / "t050_layers.csv")):
    levels.setdefault(int(r["key"]), [0.0] * 16)[int(r["layer"]) - 1] = float(r["level_db"])
fig, ax = plt.subplots(figsize=(8, 5))
for k, L in sorted(levels.items()):
    ax.plot(VEL, [x - L[3] for x in L], color="0.75", lw=0.8)
mean = [sum(L[j] - L[3] for L in levels.values()) / len(levels) for j in range(16)]
ax.plot(VEL, mean, "o-", color="k", label=f"mean of {len(levels)} keys (C2–C7)")
v = [x / 2 for x in range(2, 81)]
ax.plot(v, [40 * math.log10(x / 40) for x in v], "--", color="C0", label="before: 40 dB per decade (guess)")
ax.plot(v, [rate * (x - 40) for x in v], color="C3", label=f"T-050: {rate:.2f} dB per MIDI step")
ax.set(xlabel="MIDI velocity (middle of the layer's SFZ range)", ylabel="attack level relative to v4 (dB)",
       ylim=(-25, 22), title="Salamander layers: attack level, harmonics 1–6 below 5 kHz, 10–110 ms")
ax.legend(fontsize=8)
fig.tight_layout()
fig.savefig(RES / "t050_layers.png", dpi=120)
print("wrote", RES / "t050_layers.png")
