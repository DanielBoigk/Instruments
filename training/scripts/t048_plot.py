"""T-048, T-050: plot the velocity fit from training/results/maestro/ (CC BY-NC-SA 4.0 like its input).

    python3 training/scripts/t048_plot.py   # needs matplotlib (a venv; nothing is installed globally)

Writes training/results/maestro/t048_velocity.png: left, the fitted curves (Disklavier velocity → model
MIDI velocity): the identity, one exponent (T-048) and the exponent with the Hardest touch (T-050);
middle, the mean residual per velocity bin under each, the shape check that does not depend on the
free offsets (a flat line means the curve follows the data's shape); right, the residual of every
onset over velocity under the single exponent, per recording year.
"""
import csv
import pathlib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

RES = pathlib.Path(__file__).resolve().parents[1] / "results" / "maestro"
toml = {k.strip(): v.strip() for k, v in (l.split("=", 1) for l in open(RES / "t048_velocity.toml")
                                          if "=" in l and not l.startswith("#"))}
gamma, g2, hardest = float(toml["gamma"]), float(toml["curve_gamma"]), float(toml["hardest_touch"])
bins = list(csv.DictReader(open(RES / "t048_bins.csv")))
pts = list(csv.DictReader(open(RES / "t048_points.csv")))

fig, (a, c, b) = plt.subplots(1, 3, figsize=(15, 4.5))
u = list(range(1, 128))
a.plot(u, u, color="0.6", lw=1, label="identity (default)")
a.plot(u, [127 * (x / 127) ** gamma for x in u], color="C0", label=f"exponent γ = {gamma:.2f}")
a.plot(u, [127 * min(1, x / hardest) ** g2 for x in u], color="C3",
       label=f"γ = {g2:.2f}, Hardest touch H = {hardest:.0f}")
a.set(xlabel="Disklavier MIDI velocity u", ylabel="model MIDI velocity v", xlim=(0, 128), ylim=(0, 128),
      title="Fitted velocity curves")
a.legend(fontsize=8)
rows = [r for r in bins if int(r["onsets"]) > 0]
mid = [0.5 * (int(r["u_lo"]) + int(r["u_hi"])) for r in rows]
for col, colour, label in [("mean_resid_db_default", "0.6", "identity"), ("mean_resid_db", "C0", "exponent"),
                           ("mean_resid_db_hardest", "C3", "exponent + H")]:
    c.plot(mid, [float(r[col]) for r in rows], "o-", color=colour, label=label)
for x, r in zip(mid, rows):
    c.annotate(r["onsets"], (x, -7.5), ha="center", fontsize=7, color="0.4")
c.axhline(0, color="0.4", lw=0.8)
c.set(xlabel="Disklavier MIDI velocity u (bin centre)", ylabel="mean model − measured (dB)", ylim=(-8, 4),
      title="Residual per bin (numbers: onsets)")
c.legend(fontsize=8)
years = sorted({p["year"] for p in pts})
for i, y in enumerate(years):
    s = [p for p in pts if p["year"] == y]
    b.scatter([int(p["u"]) + 0.6 * (i - len(years) / 2) / len(years) for p in s],
              [float(p["resid_db"]) for p in s], s=5, alpha=0.5, label=y)
b.axhline(0, color="0.4", lw=0.8)
b.set(xlabel="Disklavier MIDI velocity u", ylabel="model − measured (dB), exponent only", ylim=(-20, 20),
      title="Residual per onset")
b.legend(fontsize=7, ncol=2, markerscale=2)
fig.tight_layout()
fig.savefig(RES / "t048_velocity.png", dpi=120)
print("wrote", RES / "t048_velocity.png")
