"""
    NoteFit

Spike T-013: fit one piano note with a differentiable modal model.

The note is a sum of `npartials` partials. Partial `n` has the stiff-string frequency
``f_n = n f_0 \\sqrt{1 + B n^2}`` and a **two-slope** decay: two components with the same
frequency, a slow one with rate ``σ_s(f) = α_s + β_s f^2`` and a prompt one with
``σ_f = σ_s + α_d + β_d f^2``; a fraction `w` of the amplitude is in the slow one.

All parameters live in one unconstrained vector `θ` (logs and a logit, see [`pack`]):

    θ[1] 12 log2 f0 (semitones, so one Adam step of size lr moves f0 by lr × 100 cents)
    θ[2] log B
    θ[3] log α_s    θ[4] log β_s    θ[5] log α_d    θ[6] log β_d
    θ[7] logit w    θ[8:end] log a_n (initial amplitude of partial n)

Two renderers produce the same signal: [`render_closed!`](@ref) (sum of damped sinusoids)
and [`render_recurrence!`](@ref) (the complex one-pole in delta form of Piano 13, per sample).
Gradients: Enzyme through the renderer (reverse mode, seeded with ``∂L/∂y``); the
multi-resolution STFT loss has a hand-written adjoint with FFTW ([`stft_loss_grad!`](@ref)),
because Enzyme has no rules for FFTW calls.
"""
module NoteFit

using Enzyme: Enzyme, Reverse, Const, Duplicated, autodiff
using FFTW: FFTW
using LinearAlgebra: mul!
using Optimisers: Optimisers

export NoteParams, NoteConfig, pack, unpack, partial_freqs, render_closed!, render_recurrence!,
       STFTLoss, stft_loss, stft_loss_grad!, measure_partials, fit_f0_B, FitProblem,
       loss_and_grad!, fit!

const NGLOBAL = 7

"Physical parameters of one note (see the module docstring)."
Base.@kwdef struct NoteParams
    f0::Float64
    B::Float64
    alpha_s::Float64
    beta_s::Float64
    alpha_d::Float64
    beta_d::Float64
    w::Float64
    amps::Vector{Float64}
end

"Sample rate, length and the fixed initial phase of each partial (not fitted)."
struct NoteConfig
    fs::Float64
    nsamples::Int
    phases::Vector{Float64}
end
NoteConfig(fs, nsamples, npartials::Integer) = NoteConfig(fs, nsamples, zeros(npartials))
npartials(c::NoteConfig) = length(c.phases)

logit(p) = log(p / (1 - p))
sigmoid(x) = 1 / (1 + exp(-x))

pack(p::NoteParams) = [12 * log2(p.f0); log(p.B); log(p.alpha_s); log(p.beta_s); log(p.alpha_d);
                       log(p.beta_d); logit(p.w); log.(p.amps)]

unpack(θ) = NoteParams(; f0 = exp2(θ[1] / 12), B = exp(θ[2]), alpha_s = exp(θ[3]), beta_s = exp(θ[4]),
                       alpha_d = exp(θ[5]), beta_d = exp(θ[6]), w = sigmoid(θ[7]),
                       amps = exp.(θ[NGLOBAL+1:end]))

partial_freqs(f0, B, n) = [k * f0 * sqrt(1 + B * k^2) for k in 1:n]

# Per-partial quantities from θ, shared by both renderers (scalar code, Enzyme-friendly).
@inline function partial(θ, n)
    f0 = exp2(θ[1] / 12); B = exp(θ[2])
    fn = n * f0 * sqrt(1 + B * n * n)
    σs = exp(θ[3]) + exp(θ[4]) * fn * fn
    σf = σs + exp(θ[5]) + exp(θ[6]) * fn * fn
    w = 1 / (1 + exp(-θ[7]))
    a = exp(θ[NGLOBAL+n])
    return fn, σs, σf, a * w, a * (1 - w)
end

"""
    render_closed!(y, θ, cfg)

Sum of damped sinusoids: ``y_k = \\sum_n (a_s e^{-σ_s t} + a_f e^{-σ_f t}) \\cos(2π f_n t + φ_n)``,
``t = k/f_s``. Partials at or above Nyquist are skipped.
"""
function render_closed!(y, θ, cfg::NoteConfig)
    fill!(y, 0.0)
    fs = cfg.fs
    @inbounds for n in 1:npartials(cfg)
        fn, σs, σf, as, af = partial(θ, n)
        fn < fs / 2 || continue
        ω = 2π * fn / fs
        φ = cfg.phases[n]
        for k in 0:length(y)-1
            t = k / fs
            y[k+1] += (as * exp(-σs * t) + af * exp(-σf * t)) * cos(ω * k + φ)
        end
    end
    return nothing
end

# One complex one-pole in delta form (Piano 13): z ← z + c z, c = p − 1, y += Re z.
@inline function resonate!(y, a, φ, σ, ω, fs)
    # c = e^{(−σ + iω)/fs} − 1 without cancellation: expm1(x)·cos ω + (cos ω − 1) + i e^x sin ω
    x = -σ / fs
    e1 = expm1(x)
    cr = e1 * cos(ω) - 2 * sin(ω / 2)^2
    ci = (1 + e1) * sin(ω)
    zr = a * cos(φ); zi = a * sin(φ)
    @inbounds for k in eachindex(y)
        y[k] += zr
        dr = cr * zr - ci * zi
        di = cr * zi + ci * zr
        zr += dr
        zi += di
    end
    return nothing
end

"""
    render_recurrence!(y, θ, cfg)

The same note computed per sample with complex one-poles in delta form (two per partial),
as the Rust engine does. Equal to [`render_closed!`](@ref) up to rounding.
"""
function render_recurrence!(y, θ, cfg::NoteConfig)
    fill!(y, 0.0)
    fs = cfg.fs
    for n in 1:npartials(cfg)
        fn, σs, σf, as, af = partial(θ, n)
        fn < fs / 2 || continue
        ω = 2π * fn / fs
        φ = cfg.phases[n]
        resonate!(y, as, φ, σs, ω, fs)
        resonate!(y, af, φ, σf, ω, fs)
    end
    return nothing
end

# ---------------------------------------------------------------------------------------
# Multi-resolution STFT log-magnitude loss with a hand-written adjoint

struct Resolution{F,Bk}
    nfft::Int
    hop::Int
    window::Vector{Float64}
    fwd::F                       # FFTW rfft plan
    bwd::Bk                      # FFTW unnormalised inverse (bfft) plan
    target::Matrix{Float64}      # log(|T| + ε), bins × frames
    eps::Float64
    buf::Vector{Float64}         # scratch: windowed frame
    X::Vector{ComplexF64}        # scratch: its spectrum
    G::Vector{ComplexF64}        # scratch: ∂L/∂X, zero above N/2
    g::Vector{ComplexF64}        # scratch: inverse FFT of G
end

nframes(r::Resolution, len) = (len - r.nfft) ÷ r.hop + 1

"""
    STFTLoss(target; nffts = (512, 1024, 2048, 4096), floor_db = -80)

Mean over resolutions of the mean absolute difference of ``\\log(|X| + ε)``, Hann window,
hop `nfft/4`, frames fully inside the signal; ``ε`` is `floor_db` below the largest target
magnitude of that resolution (so the loss sees about 80 dB of dynamics, robust to phase).
"""
struct STFTLoss
    res::Vector{Resolution}
    len::Int
end

function STFTLoss(target::AbstractVector; nffts = (512, 1024, 2048, 4096), floor_db = -80)
    res = Resolution[]  # abstract element type: plans differ per FFTW version
    for nfft in nffts
        hop = nfft ÷ 4
        win = [0.5 - 0.5 * cos(2π * k / nfft) for k in 0:nfft-1]   # periodic Hann
        fwd = FFTW.plan_rfft(zeros(nfft); flags = FFTW.ESTIMATE)
        bwd = FFTW.plan_bfft(zeros(ComplexF64, nfft); flags = FFTW.ESTIMATE)
        mags = magnitudes(target, nfft, hop, win, fwd)
        eps = maximum(mags) * 10.0^(floor_db / 20)
        push!(res, Resolution(nfft, hop, win, fwd, bwd, log.(mags .+ eps), eps, zeros(nfft),
                              zeros(ComplexF64, nfft ÷ 2 + 1), zeros(ComplexF64, nfft),
                              zeros(ComplexF64, nfft)))
    end
    return STFTLoss(res, length(target))
end

function magnitudes(y, nfft, hop, win, fwd)
    m = (length(y) - nfft) ÷ hop + 1
    out = zeros(nfft ÷ 2 + 1, m)
    buf = zeros(nfft)
    for j in 1:m
        o = (j - 1) * hop
        @inbounds for t in 1:nfft
            buf[t] = win[t] * y[o+t]
        end
        out[:, j] .= abs.(fwd * buf)
    end
    return out
end

stft_loss(L::STFTLoss, y) = stft_loss_grad!(nothing, L, y)

"""
    stft_loss_grad!(dy, L, y) -> loss

Loss value; if `dy` is a vector, it is overwritten with ``∂L/∂y``. With
``X_k = \\sum_t w_t y_t e^{-2πikt/N}`` and ``G_k = ∂L/∂|X_k| \\cdot X_k/|X_k|`` the adjoint is
``∂L/∂y_t = w_t \\operatorname{Re} \\sum_{k=0}^{N/2} G_k e^{2πikt/N}``, one unnormalised
inverse FFT per frame (bins above ``N/2`` set to zero).
"""
function stft_loss_grad!(dy, L::STFTLoss, y)
    length(y) == L.len || throw(DimensionMismatch("signal length $(length(y)) ≠ $(L.len)"))
    dy === nothing || fill!(dy, 0.0)
    total = 0.0
    nres = length(L.res)
    for r in L.res
        m = nframes(r, length(y))
        nb = r.nfft ÷ 2 + 1
        scale = 1 / (m * nb * nres)
        buf, X, G, g = r.buf, r.X, r.G, r.g
        fill!(G, 0.0im)
        for j in 1:m
            o = (j - 1) * r.hop
            @inbounds for t in 1:r.nfft
                buf[t] = r.window[t] * y[o+t]
            end
            mul!(X, r.fwd, buf)
            @inbounds for k in 1:nb
                a = abs(X[k])
                d = log(a + r.eps) - r.target[k, j]
                total += abs(d) * scale
                if dy !== nothing
                    G[k] = a > 0 ? (sign(d) * scale / (a + r.eps)) * (X[k] / a) : 0.0im
                end
            end
            if dy !== nothing
                mul!(g, r.bwd, G)
                @inbounds for t in 1:r.nfft
                    dy[o+t] += r.window[t] * real(g[t])
                end
            end
        end
    end
    return total
end

# ---------------------------------------------------------------------------------------
# Partial analysis (Piano 12 step 1, minimal) for the frequency term and the initial f0, B

"""
    measure_partials(y, fs, f0_guess, npartials; pad = 8, search = 0.25, min_db = -60)

Track partial peaks in one long Hann-windowed spectrum: the first three around
`n * f0_guess`, then each next one around the prediction of [`fit_f0_B`](@ref) on the
partials found so far, ± `search` × f0. Parabolic interpolation on the log magnitude.
Returns `(n, f)` for the peaks at most `min_db` below the strongest one.
"""
function measure_partials(y, fs, f0_guess, npartials; pad = 8, search = 0.25, min_db = -60)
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
        k = lo - 1 + argmax(view(mag, lo:hi))
        (k == lo || k == hi) && continue                  # no peak inside the window
        a, b, c = mag[k-1], mag[k], mag[k+1]
        δ = 0.5 * (a - c) / (a - 2b + c)
        push!(ns, n); push!(fs_found, (k - 1 + δ) * binhz); push!(peaks, b - 0.25 * (a - c) * δ)
        if length(ns) >= 3
            f0, B = fit_f0_B(ns, fs_found)
        end
    end
    keep = peaks .>= maximum(peaks) + min_db / 20 * log(10)
    return ns[keep], fs_found[keep]
end

"""
    fit_f0_B(n, f) -> (f0, B)

Least squares on ``(f_n/n)^2 = f_0^2 + f_0^2 B\\, n^2`` (linear in ``n^2``).
"""
function fit_f0_B(n, f)
    x = Float64.(n) .^ 2
    yv = (f ./ n) .^ 2
    X = [ones(length(x)) x]
    c = X \ yv
    f0 = sqrt(c[1])
    return f0, max(c[2] / c[1], 0.0)
end

# ---------------------------------------------------------------------------------------
# The fit

"""
    FitProblem(target, cfg; renderer = render_closed!, freq_weight = 1e-2, peaks = nothing, kw...)

Loss = STFT loss + `freq_weight` × mean squared cent error between the model's ``f_n``
and the measured `peaks = (n, f)` (no frequency term if `peaks === nothing` or the weight is 0).
"""
struct FitProblem{R}
    cfg::NoteConfig
    stft::STFTLoss
    renderer::R
    freq_weight::Float64
    peak_n::Vector{Int}
    peak_f::Vector{Float64}
    y::Vector{Float64}
    dy::Vector{Float64}
end

function FitProblem(target, cfg::NoteConfig; renderer = render_closed!, freq_weight = 1e-2,
                    peaks = nothing, kw...)
    pn, pf = peaks === nothing ? (Int[], Float64[]) : peaks
    return FitProblem(cfg, STFTLoss(target; kw...), renderer, Float64(freq_weight),
                      collect(Int, pn), collect(Float64, pf),
                      zeros(cfg.nsamples), zeros(cfg.nsamples))
end

function freq_loss(θ, pn, pf)
    isempty(pn) && return 0.0
    f0 = exp2(θ[1] / 12); B = exp(θ[2])
    s = 0.0
    for i in eachindex(pn)
        n = pn[i]
        c = 1200 * log2(n * f0 * sqrt(1 + B * n * n) / pf[i])
        s += c * c
    end
    return s / length(pn)
end

"""
    loss_and_grad!(g, P, θ) -> (total, stft, freq)

Renders, evaluates the loss and writes its gradient into `g` (Enzyme for the renderer,
seeded with the STFT adjoint; Enzyme for the frequency term).
"""
function loss_and_grad!(g, P::FitProblem, θ)
    P.renderer(P.y, θ, P.cfg)
    ls = stft_loss_grad!(P.dy, P.stft, P.y)
    fill!(g, 0.0)
    autodiff(Reverse, P.renderer, Const, Duplicated(P.y, P.dy), Duplicated(θ, g), Const(P.cfg))
    lf = 0.0
    if P.freq_weight > 0 && !isempty(P.peak_n)
        lf = freq_loss(θ, P.peak_n, P.peak_f)
        gf = zero(θ)
        autodiff(Reverse, freq_loss, Duplicated(θ, gf), Const(P.peak_n), Const(P.peak_f))
        g .+= P.freq_weight .* gf
    end
    return ls + P.freq_weight * lf, ls, lf
end

function loss(P::FitProblem, θ)
    P.renderer(P.y, θ, P.cfg)
    ls = stft_loss(P.stft, P.y)
    lf = P.freq_weight > 0 ? freq_loss(θ, P.peak_n, P.peak_f) : 0.0
    return ls + P.freq_weight * lf
end

"""
    fit!(θ, P; iters = 300, lr = 0.03, callback = nothing) -> history

Adam (Optimisers.jl) with a cosine decay of the learning rate to `lr/20`. `history` is a
vector of `(total, stft, freq)` per iteration; `callback(i, θ, losses)` is called each step.
"""
function fit!(θ, P::FitProblem; iters = 300, lr = 0.03, callback = nothing)
    rule = Optimisers.Adam(lr)
    state = Optimisers.setup(rule, θ)
    g = zero(θ)
    hist = NTuple{3,Float64}[]
    for i in 1:iters
        ls = loss_and_grad!(g, P, θ)
        push!(hist, ls)
        callback === nothing || callback(i, θ, ls)
        η = lr / 20 + (lr - lr / 20) * (1 + cos(π * (i - 1) / iters)) / 2
        Optimisers.adjust!(state, η)
        state, θn = Optimisers.update!(state, θ, g)
        θ .= θn
    end
    return hist
end

end # module
