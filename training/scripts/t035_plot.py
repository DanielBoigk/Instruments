"""T-035: plot the spectral tilt of Salamander's layers and the model's law (CC BY 4.0).

    python3 training/scripts/t035_plot.py   # needs matplotlib (a venv; nothing is installed globally)

Reads training/results/salamander/t035_tilt.csv, t035_tilt.toml, t035_check.csv, t035_hammer.csv and
writes t035_tilt.png: (a) the tilt of each layer against v4 over velocity, per key and mean, both
sources, with the law below the first layer for three keys; (b) the law's slope over the keys with
the per-key estimates; (c) the model's renders against the recordings at v1–v3; (d) D2's felt
exponent and strike position per key.
"""
import csv
import math
import pathlib
import tomllib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

RES = pathlib.Path(__file__).resolve().parents[1] / "results" / "salamander"
VEL = [13.5, 30.5, 35.5, 40, 45, 48.5, 53.5, 60.5, 68.5, 76.5, 84.5, 92.5, 100.5, 108.5, 116.5, 124]
law = tomllib.load(open(RES / "t035_tilt.toml", "rb"))
KN = law["below_first_layer_tilt_knots"]
SV = law["below_first_layer_tilt_db_per_octave_per_velocity"]


def slope(k):
    if k <= KN[0]:
        return SV[0]
    if k >= KN[-1]:
        return SV[-1]
    j = max(i for i in range(len(KN)) if KN[i] <= k)
    w = (k - KN[j]) / (KN[j + 1] - KN[j])
    return (1 - w) * SV[j] + w * SV[j + 1]


tilt = {}
for r in csv.DictReader(open(RES / "t035_tilt.csv")):
    if int(r["nmax"]) != 12:
        continue
    tilt.setdefault(r["source"], {}).setdefault(int(r["key"]), [math.nan] * 16)[int(r["layer"]) - 1] = float(
        r["tilt_db_per_octave"])

fig, ax = plt.subplots(2, 2, figsize=(12, 9))
a = ax[0, 0]
for k, t in sorted(tilt["audio"].items()):
    a.plot(VEL, t, color="0.8", lw=0.7)
for src, style, lab in (("audio", "o-", "audio bands, mean"), ("fits", "s--", "component fits, mean")):
    m = []
    for j in range(16):
        x = [t[j] for t in tilt[src].values() if not math.isnan(t[j])]
        m.append(sum(x) / len(x) if x else math.nan)
    a.plot(VEL, m, style, color="k", ms=4, label=lab)
for k, c in ((42, "C0"), (57, "C1"), (84, "C2")):
    v = [x / 2 for x in range(0, 81)]
    a.plot(v, [slope(k) * (x - 40) for x in v], color=c, lw=2, label=f"model law, MIDI {k}")
a.axvline(40, color="0.5", ls=":")
a.set(xlabel="MIDI velocity of the layer", ylabel="tilt against v4 (dB per octave of partial number)",
      title="(a) Spectral tilt of the 16 layers, keys C2–C7", ylim=(-14, 16))
a.legend(fontsize=8)

b = ax[0, 1]
for src, mk in (("audio", "o"), ("fits", "s")):
    ks, ss = [], []
    for k, t in sorted(tilt[src].items()):
        pts = [(VEL[l], t[l]) for l in range(3) if not math.isnan(t[l])]
        if len(pts) >= 2:
            ks.append(k)
            ss.append(sum((v - 40) * y for v, y in pts) / sum((v - 40) ** 2 for v, _ in pts))
    b.plot(ks, ss, mk, mfc="none", label=f"per key, {src}")
kk = list(range(21, 109))
b.plot(kk, [slope(k) for k in kk], "k-", lw=2, label="model curve (D1 b)")
b.plot(KN, SV, "ko")
b.axhline(0, color="0.5", lw=0.5)
b.set(xlabel="MIDI key", ylabel="s (dB per octave per velocity step)",
      title=f"(b) Slope of the tilt below the first layer; pivot partial {2 ** law['below_first_layer_tilt_pivot_octaves']:.2f}")
b.legend(fontsize=8)

c = ax[1, 0]
for r_l, col in ((1, "C3"), (2, "C0"), (3, "C2")):
    xs, ys = [], []
    for r in csv.DictReader(open(RES / "t035_check.csv")):
        if int(r["layer"]) == r_l and r["recording_tilt"] != "NaN":
            xs.append(float(r["recording_tilt"]))
            ys.append(float(r["model_tilt"]))
    c.plot(xs, ys, "o", color=col, label=f"v{r_l} ({VEL[r_l - 1]})")
c.plot([-12, 4], [-12, 4], "k:", lw=1)
c.axhline(0, color="0.5", lw=0.5)
c.set(xlabel="recording: tilt against v4 (dB/octave)", ylabel="model render: tilt against v4 (dB/octave)",
      title="(c) Renders against recordings, per key (before T-035 the model's was 0)")
c.legend(fontsize=8)

d = ax[1, 1]
ks, ps, edge, bs = [], [], [], []
for r in csv.DictReader(open(RES / "t035_hammer.csv")):
    if r["felt_p"] != "NaN":
        ks.append(int(r["key"]))
        ps.append(float(r["felt_p"]))
        edge.append(r["at_grid_edge"] == "true")
    # the strike position only where the comb improves the fit
    if r["strike_beta"] != "NaN" and float(r["rms_comb_db"]) < float(r["rms_nocomb_db"]):
        bs.append((int(r["key"]), float(r["strike_beta"])))
d.plot(ks, ps, "-", color="C0", lw=0.8)
d.plot([k for k, e in zip(ks, edge) if not e], [p for p, e in zip(ps, edge) if not e], "o", color="C0",
       label="felt exponent p (Gaussian pulse, V from the fundamental)")
d.plot([k for k, e in zip(ks, edge) if e], [p for p, e in zip(ps, edge) if e], "o", mfc="none", color="C0",
       label="p at the grid's bound (not determined)")
d.set(xlabel="MIDI key", ylabel="felt exponent p", title="(d) D2 analysis: hammer felt and strike position")
d2 = d.twinx()
d2.plot([k for k, _ in bs], [x for _, x in bs], "s", color="C1", label="strike position β = x₀/L (where the comb helps)")
d2.set_ylabel("β")
h1, l1 = d.get_legend_handles_labels()
h2, l2 = d2.get_legend_handles_labels()
d.legend(h1 + h2, l1 + l2, fontsize=8, loc="upper right")

fig.tight_layout()
fig.savefig(RES / "t035_tilt.png", dpi=110)
print("wrote", RES / "t035_tilt.png")
