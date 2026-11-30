"""
    NoteAnalysis

T-006: per-note analysis of isolated piano notes (Piano 12, step 1 items 1–3, and step 2).

For one channel of one recorded note:

1. [`find_onset`](@ref): the first millisecond frame within `threshold_db` of the loudest.
2. [`track_partials`](@ref): peaks of one long spectrum after the onset, tracked from the
   equal-tempered guess ([`find_partial_peaks`](@ref), T-013's tracker with a prominence
   test), then a robust fit of
   ``f_n = n f_0 \\sqrt{1 + B n^2}`` (outliers in cents dropped) → ``f_0``, ``B``, residuals.
3. [`partial_envelopes`](@ref): the amplitude of each partial over time from a
   Blackman–Harris STFT 12 periods of ``f_0`` long, and a noise floor per partial measured
   halfway between partials.
4. [`fit_decay`](@ref): the envelope in dB fitted with one slope, two slopes (prompt and
   slow), or a prompt component and a beating slow pair, all on top of the measured floor
   (see [`DecayFit`](@ref)).

Across keys, [`fit_piecewise`](@ref) and [`best_break`](@ref) smooth a per-key quantity
with polynomials between breaks, and [`decay_law`](@ref) fits ``σ(f) = α + β f^2`` to the
rates of one note.
"""
module NoteAnalysis

using FFTW: FFTW
using LinearAlgebra: Diagonal, diag
using ..NoteFit: fit_f0_B

export note_midi, et_frequency, find_onset, find_partial_peaks, track_partials, PartialTrack, partial_envelopes,
       Envelopes, DecayFit, fit_decay, decay_model_db, analyse_channel, ChannelAnalysis,
       fit_piecewise, eval_piecewise, best_break, decay_law, median, quantile, cents

# ---------------------------------------------------------------------------------------
# Small helpers (Statistics is not a dependency)

function quantile(v, p)
    s = sort(collect(v))
    isempty(s) && return NaN
    h = (length(s) - 1) * p + 1
    lo = floor(Int, h)
    lo >= length(s) && return s[end]
    return s[lo] + (h - lo) * (s[lo+1] - s[lo])
end
median(v) = quantile(v, 0.5)

cents(f, fref) = 1200 * log2(f / fref)
db(x) = 20 * log10(x)

const NOTE_INDEX = Dict("C" => 0, "C#" => 1, "Db" => 1, "D" => 2, "D#" => 3, "Eb" => 3,
    "E" => 4, "F" => 5, "F#" => 6, "Gb" => 6, "G" => 7, "G#" => 8, "Ab" => 8, "A" => 9,
    "A#" => 10, "Bb" => 10, "B" => 11)

"MIDI key of a note name such as `\"C4\"`, `\"D#1\"`, `\"F#7\"` (C4 = 60, A0 = 21)."
function note_midi(name::AbstractString)
    m = match(r"^([A-G][#b]?)(-?\d+)$", name)
    m === nothing && throw(ArgumentError("not a note name: $name"))
    return NOTE_INDEX[m[1]] + 12 * (parse(Int, m[2]) + 1)
end

"Equal-tempered frequency of MIDI key `k` with A4 = `a4`."
et_frequency(k; a4 = 440.0) = a4 * exp2((k - 69) / 12)

# ---------------------------------------------------------------------------------------
# 1. Onset

"""
    find_onset(x, fs; frame = 0.001, threshold_db = -30) -> sample index

RMS in frames of `frame` seconds; the onset is the start of the first frame within
`threshold_db` of the loudest frame, moved back over frames that are still rising
(at most 10 frames), so it lands at the foot of the attack.
"""
function find_onset(x::AbstractVector, fs; frame = 0.001, threshold_db = -30)
    L = max(1, round(Int, frame * fs))
    nf = length(x) ÷ L
    nf >= 1 || return 1
    e = [sqrt(sum(abs2, view(x, (j-1)*L+1:j*L)) / L) for j in 1:nf]
    thr = maximum(e) * 10^(threshold_db / 20)
    j = findfirst(>=(thr), e)
    steps = 0
    while j > 1 && steps < 10 && e[j-1] < e[j] && e[j-1] > thr * 10^(-20 / 20)
        j -= 1; steps += 1
    end
    return (j - 1) * L + 1
end

# ---------------------------------------------------------------------------------------
# 2. Partials, f0 and B

"Tracked partials of one channel: numbers, frequencies, the fitted ``f_0``, ``B`` and residuals."
struct PartialTrack
    n::Vector{Int}
    f::Vector{Float64}
    f0::Float64
    B::Float64
    resid_cents::Vector{Float64}       # measured vs formula, per kept partial
    dropped::Vector{Int}               # partial numbers rejected as outliers
end

"""
    find_partial_peaks(y, fs, f0_guess, npartials; pad = 8, search = 0.25, min_db = -60,
                       prominence_db = 10) -> (n, f)

Like T-013's `measure_partials` (one zero-padded Hann spectrum; each partial searched
± `search` × f0 around the prediction of [`fit_f0_B`] on the partials found so far), but a
peak is accepted only if it stands `prominence_db` above the median of its search window,
so a missing partial (a weak fundamental, a mic in a node) is skipped instead of replaced
by a noise peak that would derail the prediction. Until five partials are found the
prediction uses ``f_0`` alone (``B = 0``): ``B`` from three low partials is ill-conditioned.
"""
function find_partial_peaks(y, fs, f0_guess, npartials; pad = 8, search = 0.25, min_db = -60,
                            prominence_db = 10)
    N = length(y)
    nfft = nextpow(2, N) * pad
    buf = zeros(nfft)
    buf[1:N] .= y .* [0.5 - 0.5 * cos(2π * k / N) for k in 0:N-1]
    mag = log.(abs.(FFTW.rfft(buf)) .+ 1e-300)
    binhz = fs / nfft
    ns = Int[]; fs_found = Float64[]; peaks = Float64[]
    f0 = f0_guess; B = 0.0
    for n in 1:npartials
        pred = n * f0 * sqrt(1 + B * n^2)
        pred + search * f0 < fs / 2 || break
        lo = max(2, round(Int, (pred - search * f0) / binhz) + 1)
        hi = min(length(mag) - 1, round(Int, (pred + search * f0) / binhz) + 1)
        w = view(mag, lo:hi)
        k = lo - 1 + argmax(w)
        (k == lo || k == hi) && continue                  # no peak inside the window
        (mag[k] - median(w)) * 20 / log(10) >= prominence_db || continue
        a, b, c = mag[k-1], mag[k], mag[k+1]
        δ = 0.5 * (a - c) / (a - 2b + c)
        push!(ns, n); push!(fs_found, (k - 1 + δ) * binhz); push!(peaks, b - 0.25 * (a - c) * δ)
        if length(ns) >= 5               # B from few low partials is ill-conditioned
            f0, B = fit_f0_B(ns, fs_found)
        else
            f0 = median(fs_found ./ ns)
        end
    end
    isempty(ns) && return ns, fs_found
    keep = peaks .>= maximum(peaks) + min_db / 20 * log(10)
    return ns[keep], fs_found[keep]
end

"""
    track_partials(x, fs, onset, f0_guess; dur = 1.5, skip = 0.005, npartials = nothing,
                   min_db = -60, max_resid = 10.0, min_resid = 3.0) -> PartialTrack

Peaks in `dur` seconds starting `skip` after the onset ([`find_partial_peaks`](@ref)), then
the fit of ``f_0`` and ``B``, dropping peaks more than `max_resid` cents or 4 robust
standard deviations (but never less than `min_resid` cents) off the formula, repeated
until nothing changes. The rejection is for wrong peaks (tens of cents off); a partial's
own frequency wobbles by tenths of a cent where its components exchange dominance.
`npartials` defaults to as many as fit below 0.45 `fs` (at most 60).
"""
function track_partials(x::AbstractVector, fs, onset, f0_guess; dur = 1.5, skip = 0.005,
                        npartials = nothing, min_db = -60, max_resid = 10.0, min_resid = 3.0)
    np = npartials === nothing ? clamp(floor(Int, 0.45fs / f0_guess), 1, 60) : npartials
    a = onset + round(Int, skip * fs)
    b = min(length(x), a + round(Int, dur * fs) - 1)
    n, f = find_partial_peaks(view(x, a:b), fs, f0_guess, np; min_db)
    keep = trues(length(n))
    f0, B = f0_guess, 0.0
    for _ in 1:10
        count(keep) >= 3 || break
        f0, B = fit_f0_B(n[keep], f[keep])
        r = [cents(f[i], n[i] * f0 * sqrt(1 + B * n[i]^2)) for i in eachindex(n)]
        rk = r[keep]
        mad = median(abs.(rk .- median(rk)))
        lim = min(max_resid, max(4 * 1.4826 * mad, min_resid))
        newkeep = abs.(r) .<= lim
        newkeep == keep && break
        keep = newkeep
    end
    if count(keep) < 3                   # too few for B: f0 from the lowest partial only
        B = 0.0
        f0 = isempty(n) ? NaN : f[1] / n[1]
        keep = trues(length(n))
    end
    r = [cents(f[i], n[i] * f0 * sqrt(1 + B * n[i]^2)) for i in eachindex(n)]
    return PartialTrack(n[keep], f[keep], f0, B, r[keep], n[.!keep])
end

# ---------------------------------------------------------------------------------------
# 3. Envelopes

"Amplitude envelopes (sinusoid amplitude, linear) per partial; `t` is relative to the onset."
struct Envelopes
    t::Vector{Float64}
    amp::Matrix{Float64}               # frames × partials
    floor::Vector{Float64}             # per partial, same units
    window::Int                        # samples
end

blackman_harris(L) = [0.35875 - 0.48829cos(2π * k / (L - 1)) + 0.14128cos(4π * k / (L - 1)) -
                      0.01168cos(6π * k / (L - 1)) for k in 0:L-1]

# Peak of the log magnitude in bins lo:hi with parabolic interpolation.
function peak_in(mag, lo, hi)
    k = lo - 1 + argmax(view(mag, lo:hi))
    (k <= 1 || k >= length(mag)) && return exp(mag[k])
    a, b, c = mag[k-1], mag[k], mag[k+1]
    den = a - 2b + c
    δ = den < 0 ? clamp(0.5 * (a - c) / den, -0.5, 0.5) : 0.0
    return exp(b - 0.25 * (a - c) * δ)
end

"""
    partial_envelopes(x, fs, onset, freqs, f0; hop = 0.01, periods = 12, stop = length(x))
        -> Envelopes

Blackman–Harris STFT, window `periods` periods of `f0` long (2048 to 24000 samples),
zero-padded 2×, frames every `hop` seconds whose window lies wholly between `onset` and
`stop`. The amplitude of partial `i` is the interpolated peak within ± `f0`/4 of
`freqs[i]`, scaled so a sinusoid of amplitude `a` reads `a`. Its floor is the 20th
percentile over frames of the same peak measure taken halfway to the neighbouring partials
(± `f0`/8 around the midpoints), the louder of the two sides.
"""
function partial_envelopes(x::AbstractVector, fs, onset, freqs, f0; hop = 0.01, periods = 12,
                           stop = length(x))
    L = clamp(round(Int, periods * fs / f0), 2048, 24000)
    w = blackman_harris(L)
    gain = sum(w) / 2
    nfft = nextpow(2, 2L)
    H = max(1, round(Int, hop * fs))
    starts = onset:H:(stop - L + 1)
    np = length(freqs)
    amp = zeros(length(starts), np)
    side = zeros(length(starts), np)
    buf = zeros(nfft)
    plan = FFTW.plan_rfft(buf)
    binhz = fs / nfft
    tobin(f) = clamp(round(Int, f / binhz) + 1, 1, nfft ÷ 2 + 1)
    half = max(2, round(Int, f0 / 4 / binhz))
    eighth = max(1, round(Int, f0 / 8 / binhz))
    for (j, s) in enumerate(starts)
        @inbounds for k in 1:L
            buf[k] = x[s+k-1] * w[k]
        end
        mag = log.(abs.(plan * buf) .+ 1e-300) .- log(gain)
        for i in 1:np
            c = tobin(freqs[i])
            amp[j, i] = peak_in(mag, max(1, c - half), min(length(mag), c + half))
            lo = i > 1 ? (freqs[i-1] + freqs[i]) / 2 : freqs[i] - f0 / 2
            hi = i < np ? (freqs[i] + freqs[i+1]) / 2 : freqs[i] + f0 / 2
            sl = peak_in(mag, max(1, tobin(lo) - eighth), max(1, tobin(lo) + eighth))
            sh = peak_in(mag, min(length(mag), tobin(hi) - eighth), min(length(mag), tobin(hi) + eighth))
            side[j, i] = max(sl, sh)
        end
    end
    t = [(s - onset + L / 2) / fs for s in starts]
    fl = [isempty(starts) ? NaN : quantile(view(side, :, i), 0.2) for i in 1:np]
    return Envelopes(t, amp, fl, L)
end

# ---------------------------------------------------------------------------------------
# 4. Decay fits

"""
Decay of one partial: up to three components of one partial, a prompt one `p` and a slow
pair `s`, `b` with one rate, the second `beat_hz` away in frequency (the sign is not
observable):

    amplitude(t)^2 = |a_p e^{-σ_p t} e^{iφ} + a_s e^{-σ_s t} + a_b e^{-σ_s t} e^{i(2π beat_hz t + φ_b)}|^2
                     (+ floor^2)

`kind`: 0 = not fitted (too short or too close to the floor); 1 = one slope (`a_s`,
`sigma_s` only); 2 = two slopes, prompt and slow at one frequency with relative phase
`phase` (`a_b = 0`); 3 = all three, i.e. beating either between the slow pair (the
out-of-phase modes of a unison: late beats) or, with `a_s ≈ 0`, between prompt and slow.
Rates in 1/s (T60 = 3 ln 10 / σ), amplitudes linear, `t` from the onset. `rms_db` is the
fit's RMS error over `npoints` frames up to `t_end`; `knee` is where the prompt component
and the slow pair are equally loud (NaN without one: kinds 0, 1, and when `σ_p < 1.5 σ_s`).
"""
Base.@kwdef struct DecayFit
    kind::Int = 0
    a_p::Float64 = NaN
    sigma_p::Float64 = NaN
    phase::Float64 = NaN
    a_s::Float64 = NaN
    sigma_s::Float64 = NaN
    a_b::Float64 = NaN
    beat_hz::Float64 = NaN
    phase_b::Float64 = NaN
    rms_db::Float64 = NaN
    t_end::Float64 = NaN
    npoints::Int = 0
    knee::Float64 = NaN
end

"Model level in dB at time `t` (see [`DecayFit`](@ref)); `floor` adds as power."
function decay_model_db(t, a_p, σp, φ, a_s, σs, a_b, beat, φb, floor)
    P = a_p * exp(-σp * t)
    S = a_s * exp(-σs * t)
    Q = a_b * exp(-σs * t)
    θ = 2π * beat * t + φb
    pw = P^2 + S^2 + Q^2 + 2P * S * cos(φ) + 2P * Q * cos(θ - φ) + 2S * Q * cos(θ)
    return 10 * log10(max(pw, 0.0) + floor^2)
end
decay_model_db(t, d::DecayFit, floor) =
    d.kind == 0 ? NaN : d.kind == 1 ? decay_model_db(t, 0.0, 0.0, 0.0, d.a_s, d.sigma_s, 0.0, 0.0, 0.0, floor) :
    decay_model_db(t, d.a_p, d.sigma_p, d.phase, d.a_s, d.sigma_s, d.a_b, d.beat_hz, d.phase_b, floor)

# Levenberg–Marquardt with a forward-difference Jacobian. `r(p)` returns the residual
# vector; parameters beyond ±60 (logs: e^60) count as infinitely bad.
function levenberg_marquardt(r0, p0; iters = 100, λ = 1e-2, tol = 1e-10)
    p = copy(p0)
    res = r0(p)
    m, k = length(res), length(p)
    r(q) = all(isfinite, q) && maximum(abs, q) < 60 ? r0(q) : fill(Inf, m)
    cost = sum(abs2, res)
    J = zeros(m, k)
    for _ in 1:iters
        for j in 1:k
            h = 1e-6 * max(1.0, abs(p[j]))
            q = copy(p); q[j] += h
            J[:, j] .= (r(q) .- res) ./ h
        end
        all(isfinite, J) || break
        A = J' * J
        g = J' * res
        improved = false
        for _ in 1:12
            δ = -((A + λ * Diagonal(max.(diag(A), 1e-12))) \ g)
            q = p .+ δ
            rq = r(q)
            cq = sum(abs2, rq)
            if isfinite(cq) && cq < cost
                converged = cost - cq < tol * (cost + tol)
                p, res, cost = q, rq, cq
                λ = max(λ / 3, 1e-9)
                improved = true
                converged && return p, cost
                break
            end
            λ *= 4
        end
        improved || break
    end
    return p, cost
end

linfit(x, y) = (X = [ones(length(x)) x]; X \ y)   # intercept, slope

# Parameter vector of the multi-component models:
# [log a_p, log a_s, log σ_s, log(σ_p - σ_s), φ, log a_b, log beat, φ_b]  (kind 2: first five)
function components(p, kind, tend, npts, cost)
    ap, as = exp(p[1]), exp(p[2])
    σs = exp(p[3]); σp = σs + exp(p[4])
    ab = kind == 3 ? exp(p[6]) : 0.0
    knee = σp >= 1.5σs ? log(ap / sqrt(as^2 + ab^2)) / (σp - σs) : NaN
    return DecayFit(; kind, a_p = ap, sigma_p = σp, phase = mod2pi(p[5]), a_s = as, sigma_s = σs, a_b = ab,
                    beat_hz = kind == 3 ? exp(p[7]) : 0.0, phase_b = kind == 3 ? mod2pi(p[8]) : 0.0,
                    rms_db = sqrt(cost / npts), t_end = tend, npoints = npts, knee)
end

"""
    fit_decay(t, amp, floor; margin_db = 6, min_points = 10, min_range_db = 6,
              gain = 0.8, max_beat = nothing) -> DecayFit

Fit the envelope `amp(t)` (linear) in dB up to the last frame more than `margin_db` above
`floor` (see [`DecayFit`](@ref)). Tries one slope; two slopes (starts from line fits to
the early and the late part, three relative phases); and three components (beat frequency
from the two strongest lines, up to `max_beat` Hz, default a quarter of the frame rate, in
the periodogram of the simpler model's residual; starts from a grid over the beat phase
and either the slow pair's balance or the prompt's rate and level). A richer model is kept only if it cuts the RMS error to `gain` × that of the
model kept so far; two slopes also need the knee inside the data and `σ_p ≥ 1.5 σ_s`;
beating needs at least one period inside the data.
"""
function fit_decay(t::AbstractVector, amp::AbstractVector, floor; margin_db = 6, min_points = 10,
                   min_range_db = 6, gain = 0.8, max_beat = nothing)
    lv = db.(max.(amp, 1e-300))
    fl = isfinite(floor) && floor > 0 ? floor : 1e-12
    above = findall(>(db(fl) + margin_db), lv)
    isempty(above) && return DecayFit()
    last = above[end]
    last >= min_points || return DecayFit()
    tt = t[1:last]; yy = lv[1:last]
    maximum(yy) - db(fl) >= min_range_db || return DecayFit()
    npts = length(tt)
    span = tt[end] - tt[1]

    # one slope: p = [log a, log σ]
    c0 = linfit(tt, yy)
    σ0 = max(-c0[2] * log(10) / 20, 1e-3)
    r1(p) = [decay_model_db(tt[i], 0.0, 0.0, 0.0, exp(p[1]), exp(p[2]), 0.0, 0.0, 0.0, fl) - yy[i] for i in 1:npts]
    p1, cost1 = levenberg_marquardt(r1, [c0[1] * log(10) / 20, log(σ0)])
    best = DecayFit(; kind = 1, a_p = 0.0, sigma_p = NaN, phase = 0.0, a_s = exp(p1[1]), sigma_s = exp(p1[2]),
                    a_b = 0.0, beat_hz = 0.0, phase_b = 0.0, rms_db = sqrt(cost1 / npts), t_end = tt[end],
                    npoints = npts)
    bestcost = cost1
    base = [p1[1] + log(1e-3), p1[1], p1[2], p1[2], π / 2]           # no prompt component

    model(p, i) = length(p) == 5 ?
        decay_model_db(tt[i], exp(p[1]), exp(p[3]) + exp(p[4]), p[5], exp(p[2]), exp(p[3]), 0.0, 0.0, 0.0, fl) :
        decay_model_db(tt[i], exp(p[1]), exp(p[3]) + exp(p[4]), p[5], exp(p[2]), exp(p[3]), exp(p[6]),
                       exp(p[7]), p[8], fl)
    resid(p) = [model(p, i) - yy[i] for i in 1:npts]

    # two slopes, prompt and slow at one frequency
    function lines(split, φ)                       # prompt and slow from line fits
        ne = max(3, round(Int, split * npts))
        ce = linfit(tt[1:ne], yy[1:ne])
        cl = linfit(tt[ne:end], yy[ne:end])
        σe = max(-ce[2] * log(10) / 20, 2e-3)
        σl = clamp(-cl[2] * log(10) / 20, 1e-3, σe / 1.5)
        as = 10^(cl[1] / 20)
        ap = max(10^(ce[1] / 20) - as, 0.1as)
        return [log(ap), log(as), log(σl), log(σe - σl), φ]
    end
    for split in (0.1, 0.2, 0.35), φ in (π / 2, 0.0, π)
        p, c = levenberg_marquardt(resid, lines(split, φ))
        if c < gain^2 * cost1 && c < bestcost
            d = components(p, 2, tt[end], npts, c)
            if tt[1] < d.knee < tt[end]
                best, bestcost, base = d, c, p
            end
        end
    end

    # three components, started from the model kept so far
    if npts >= 20 && span > 0
        fmax = max_beat === nothing ? 0.25 * (npts - 1) / span : max_beat
        fmin = 1 / span
        res = yy .- [model(base, i) for i in 1:npts]
        res .-= sum(res) / npts
        fgrid = range(fmin, fmax; length = max(50, round(Int, 4 * (fmax - fmin) * span)))
        dft(f) = sum(res[i] * cis(-2π * f * tt[i]) for i in 1:npts)
        pg = [abs(dft(f)) for f in fgrid]
        cands = Int[]
        for j in sortperm(pg; rev = true)
            all(abs(j - c) > 2 for c in cands) && push!(cands, j)
            length(cands) == 2 && break
        end
        # Starts: a grid search (cost only, no optimisation) per candidate beat frequency over
        # the beat phase and either the slow pair's balance, the prompt's rate and phase (from
        # `base`) or, for
        # prompt–slow beating, the prompt's rate and level (slow from the late line fit);
        # Levenberg–Marquardt from the three best grid points of each. The pair's balance goes
        # above 1 because the prompt is coherent with one member, so the mirror image fits too.
        cost(p) = sum(abs2, resid(p))
        late = lines(0.3, π / 2)
        φs = range(0, 2π; length = 13)[1:12]
        starts = Vector{Float64}[]
        for j in cands
            lf = log(fgrid[j])
            pair = [[base[1:3]; base[4] + dσ; φp; base[2] + log(r); lf; φ]
                    for r in (0.2, 0.4, 0.7, 1.0, 1.5, 2.5), dσ in (-log(2), 0.0, log(2)),
                        φp in (0.0, π / 2, π, -π / 2), φ in φs]
            for q in pair
                q[2] = base[2] - 0.5 * log1p(exp(2 * (q[6] - base[2])))   # keep the pair's power
            end
            ps = [[late[2] + log(ra); late[2] + log(0.01); late[3]; late[3] + log(rs); 0.0; late[2]; lf; φ]
                  for ra in (0.5, 1.0, 2.0, 4.0), rs in (0.5, 1, 2, 4, 8, 16), φ in φs]
            for g in (vec(pair), vec(ps))
                c = cost.(g)
                append!(starts, g[sortperm(c)[1:3]])
            end
        end
        level = cost3 = bestcost
        for p0 in starts
            p, c = levenberg_marquardt(resid, p0)
            if c < gain^2 * level && c < cost3 && exp(p[7]) * span >= 1
                best, cost3 = components(p, 3, tt[end], npts, c), c
            end
        end
    end
    return best
end

# ---------------------------------------------------------------------------------------
# One channel, end to end

"Everything measured on one channel of one note."
struct ChannelAnalysis
    onset::Int                         # sample index
    track::PartialTrack
    env::Envelopes
    decays::Vector{DecayFit}           # one per tracked partial
end

"""
    analyse_channel(x, fs, f0_guess; fade = 2.0, hop = 0.02) -> ChannelAnalysis

Onset, partials, envelopes (a frame every `hop` seconds) up to `fade` seconds (at most 30 %) before the end of `x` (the
Salamander samples are faded out), and a decay fit per partial.
"""
function analyse_channel(x::AbstractVector, fs, f0_guess; fade = 2.0, hop = 0.02)
    on = find_onset(x, fs)
    tr = track_partials(x, fs, on, f0_guess)
    stop = length(x) - round(Int, min(fade * fs, 0.3 * length(x)))
    freqs = isempty(tr.n) ? Float64[] : tr.f
    env = partial_envelopes(x, fs, on, freqs, isfinite(tr.f0) ? tr.f0 : f0_guess; hop, stop)
    decays = [fit_decay(env.t, view(env.amp, :, i), env.floor[i]) for i in eachindex(freqs)]
    return ChannelAnalysis(on, tr, env, decays)
end

# ---------------------------------------------------------------------------------------
# Step 2: smoothing across the keyboard

"""
    fit_piecewise(k, y; breaks = Float64[], degree = 2, w = ones, robust = true)
        -> segments::Vector{(lo, hi, coeffs)}

Weighted least-squares polynomials in ``x = (k - 60)/12`` (octaves from C4), one per
segment between `breaks` (a break `b` puts keys `< b` left of it). With `robust`, points
more than 3 robust standard deviations off are dropped and the fit repeated (up to 3 times).
Each segment's degree is lowered to fit the points it has.
"""
function fit_piecewise(k, y; breaks = Float64[], degree = 2, w = nothing, robust = true)
    w = w === nothing ? ones(length(k)) : w
    edges = [-Inf; sort(collect(breaks)); Inf]
    segs = Tuple{Float64,Float64,Vector{Float64}}[]
    for s in 1:length(edges)-1
        idx = findall(i -> edges[s] <= k[i] < edges[s+1] && isfinite(y[i]), eachindex(k))
        keep = trues(length(idx))
        c = Float64[]
        for _ in 1:4
            ii = idx[keep]
            isempty(ii) && break
            d = min(degree, length(ii) - 1)
            x = (k[ii] .- 60) ./ 12
            X = [xi^p for xi in x, p in 0:d]
            sw = sqrt.(w[ii])
            c = (X .* sw) \ (y[ii] .* sw)
            robust || break
            r = y[idx] .- [sum(c[p+1] * ((ki - 60) / 12)^p for p in 0:d) for ki in k[idx]]
            sd = 1.4826 * median(abs.(r[keep] .- median(r[keep])))
            newkeep = abs.(r) .<= max(3sd, 1e-12)
            (newkeep == keep || count(newkeep) <= d + 1) && break
            keep = newkeep
        end
        push!(segs, (edges[s], edges[s+1], c))
    end
    return segs
end

"Evaluate [`fit_piecewise`](@ref)'s segments at key `k`."
function eval_piecewise(segs, k)
    for (lo, hi, c) in segs
        if lo <= k < hi
            isempty(c) && return NaN
            x = (k - 60) / 12
            return sum(c[p+1] * x^p for p in 0:length(c)-1)
        end
    end
    return NaN
end

"""
    best_break(k, y; candidates, degree = 1) -> (break, rms)

The single break among `candidates` that minimises the RMS error (trimmed: the worst
10 % of points left out) of a robust piecewise polynomial fit (each side needs at least
`degree + 2` points); `(NaN, rms)` of the unbroken fit if no break lowers it by 30 %.
"""
function best_break(k, y; candidates, degree = 1)
    function err(br)
        segs = fit_piecewise(k, y; breaks = br, degree)
        r = sort([abs(y[i] - eval_piecewise(segs, k[i])) for i in eachindex(k) if isfinite(y[i])])
        r = r[1:max(1, floor(Int, 0.9 * length(r)))]            # trimmed: robust to outliers
        return sqrt(sum(abs2, r) / length(r))
    end
    e0 = err(Float64[])
    best = (NaN, e0)
    for b in candidates
        count(<(b), k) >= degree + 2 && count(>=(b), k) >= degree + 2 || continue
        e = err([b])
        e < best[2] && e < 0.7e0 && (best = (b, e))
    end
    return best
end

"""
    decay_law(f, σ; w = nothing, σmin = 1e-3) -> (α, β, rms)

``σ(f) = α + β f^2`` fitted in the log domain (weighted least squares of
``\\log σ - \\log(α + β f^2)``, so both ends of the range count alike), with robust
rejection: points 3 robust standard deviations off are dropped and the fit repeated. Rates
below `σmin` (T60 > 6900 s: components that do not decay within the recording) are left
out from the start. `rms` is the RMS log error of the kept points (≈ relative error).
"""
function decay_law(f, σ; w = nothing, σmin = 1e-3)
    ok = findall(i -> isfinite(σ[i]) && σ[i] >= σmin, eachindex(σ))
    length(ok) >= 2 || return (NaN, NaN, NaN)
    w = w === nothing ? ones(length(f)) : w
    keep = trues(length(ok))
    order = sortperm(f[ok])
    lo = ok[order[1:max(1, length(ok) ÷ 3)]]
    hi = ok[order[end-max(1, length(ok) ÷ 3)+1:end]]
    α0 = 0.7 * median(σ[lo])
    β0 = max(median(σ[hi]) - α0, 0.05α0) / median(f[hi])^2
    p = [log(α0), log(β0)]
    rms = NaN
    for _ in 1:5
        ii = ok[keep]
        sw = sqrt.(w[ii])
        r(q) = sw .* (log.(exp(q[1]) .+ exp(q[2]) .* f[ii] .^ 2) .- log.(σ[ii]))
        p, _ = levenberg_marquardt(r, p)
        res = log.(exp(p[1]) .+ exp(p[2]) .* f[ok] .^ 2) .- log.(σ[ok])
        rms = sqrt(sum(abs2, res[keep]) / count(keep))
        sd = 1.4826 * median(abs.(res[keep] .- median(res[keep])))
        newkeep = abs.(res) .<= max(3sd, 1e-9)
        (newkeep == keep || count(newkeep) < 3) && break
        keep = newkeep
    end
    α, β = exp(p[1]), exp(p[2])
    return (α < 1e-12 ? 0.0 : α, β < 1e-20 ? 0.0 : β, rms)
end

end # module
