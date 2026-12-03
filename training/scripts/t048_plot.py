"""T-048: plot the velocity fit from training/results/maestro/ (CC BY-NC-SA 4.0 like its input).

    python3 training/scripts/t048_plot.py   # needs matplotlib (a venv; nothing is installed globally)

Writes training/results/maestro/t048_velocity.png: left, the measured curve (Disklavier velocity →
the MIDI velocity at which the model matches the recorded level, per bin) against the fitted
exponent and the identity; right, the residual of every onset over velocity, per recording year.
"""
import csv
import pathlib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

RES = pathlib.Path(__file__).resolve().parents[1] / "results" / "maestro"
gamma = float(next(l for l in open(RES / "t048_velocity.toml") if l.startswith("gamma")).split("=")[1])
bins = list(csv.DictReader(open(RES / "t048_bins.csv")))
pts = list(csv.DictReader(open(RES / "t048_points.csv")))

fig, (a, b) = plt.subplots(1, 2, figsize=(11, 4.5))
u = list(range(1, 128))
a.plot(u, u, color="0.6", lw=1, label="identity (default curve)")
a.plot(u, [127 * (x / 127) ** gamma for x in u], color="C0", label=f"fitted exponent γ = {gamma:.2f}")
mb = [(0.5 * (int(r["u_lo"]) + int(r["u_hi"])), float(r["v_measured"]), int(r["onsets"]))
      for r in bins if r["v_measured"] != "NaN"]
a.plot([m[0] for m in mb], [m[1] for m in mb], "o-", color="C3", label="measured (median per bin)")
for x, y, n in mb:
    a.annotate(str(n), (x, y), textcoords="offset points", xytext=(4, -10), fontsize=7, color="C3")
a.set(xlabel="Disklavier MIDI velocity u", ylabel="model MIDI velocity v", xlim=(0, 128), ylim=(0, 128),
      title="Velocity curve (numbers: onsets per bin)")
a.legend(fontsize=8)
years = sorted({p["year"] for p in pts})
for i, y in enumerate(years):
    s = [p for p in pts if p["year"] == y]
    b.scatter([int(p["u"]) + 0.6 * (i - len(years) / 2) / len(years) for p in s],
              [float(p["resid_db"]) for p in s], s=5, alpha=0.5, label=y)
b.axhline(0, color="0.4", lw=0.8)
b.set(xlabel="Disklavier MIDI velocity u", ylabel="model − measured (dB), fitted γ", ylim=(-20, 20),
      title="Residual per onset")
b.legend(fontsize=7, ncol=2, markerscale=2)
fig.tight_layout()
fig.savefig(RES / "t048_velocity.png", dpi=120)
print("wrote", RES / "t048_velocity.png")
