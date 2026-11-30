"""
    PairFit

T-036: the differentiable note model of T-013 extended for real recordings.

Partial `n` (one of the partial numbers `cfg.ns`, gaps allowed) has the frequency
``f_n = n f_0 \\sqrt{1 + B n^2}`` and **three components** (T-006's decay model, D1 of T-036):

- a prompt one at ``f_n`` with rate ``σ_{p,n}``, amplitude ``a_p`` and phase ``φ_p``;
- a slow pair with one rate ``σ_{s,n}``: one at ``f_n`` (``a_s``, ``φ_s``) and one at
  ``f_n + f_b`` (``a_b``, ``φ_b``), whose beating is the aftersound's (Piano 07).

The rates follow the decay laws of T-013, each scaled by a per-partial factor:
``σ_{s,n} = (α_s + β_s f_n^2) e^{δ_{s,n}}``, ``σ_{p,n} = σ_{s,n} + (α_d + β_d f_n^2) e^{δ_{p,n}}``
(so the prompt rate is never below the slow one). With ``δ = 0`` held fixed
([`law_mask`](@ref)) the decays are the laws alone (D2 of T-036); freed, each partial has
its own rates, as in T-006's per-partial fits.

The note starts with an **onset gate** ``g(t) = 1 - e^{-(t - t_0)/τ}`` for ``t > t_0``, 0
before: ``t_0`` is the onset inside the window (the window starts a little before the onset
found in the recording), ``τ`` the rise time of the attack.

All parameters live in one unconstrained vector θ ([`pack`](@ref)):

    θ[1] 12 log2 f0      θ[2] log B
    θ[3] log α_s  θ[4] log β_s  θ[5] log α_d  θ[6] log β_d
    θ[7] t0 in ms        θ[8] log τ (τ in ms)
    then per partial i, 9 entries from NGLOBAL + 9(i-1) + 1:
      log a_p, log a_s, log a_b, φ_p, φ_s, φ_b, log f_b, δ_s, δ_p

`θ[1]` and `θ[2]` mean what they mean in `NoteFit`, so `NoteFit.FitProblem` (STFT loss with
noise floor, frequency term, Adam) fits this model unchanged. Two renderers give the same
signal: [`render_closed!`](@ref) (sum of damped sinusoids, the test oracle) and
[`render_recurrence!`](@ref) (complex one-poles in delta form, as the Rust engine).
"""
module PairFit

using ..NoteFit: NoteFit

export PairParams, PairConfig, pack, unpack, partial_freqs, render_closed!, render_recurrence!,
       law_mask, component_rates

const NGLOBAL = 8
const NPER = 9

"Physical parameters of one note (see the module docstring); times in seconds."
Base.@kwdef struct PairParams
    f0::Float64
    B::Float64
    alpha_s::Float64
    beta_s::Float64
    alpha_d::Float64
    beta_d::Float64
    t0::Float64
    tau::Float64
    a_p::Vector{Float64}
    a_s::Vector{Float64}
    a_b::Vector{Float64}
    phi_p::Vector{Float64}
    phi_s::Vector{Float64}
    phi_b::Vector{Float64}
    f_b::Vector{Float64}
    d_s::Vector{Float64} = zeros(length(a_p))
    d_p::Vector{Float64} = zeros(length(a_p))
end

"Sample rate and the partial numbers in the model (gaps allowed)."
struct PairConfig
    fs::Float64
    ns::Vector{Int}
end

function pack(p::PairParams)
    θ = [12 * log2(p.f0), log(p.B), log(p.alpha_s), log(p.beta_s), log(p.alpha_d), log(p.beta_d),
         1000 * p.t0, log(1000 * p.tau)]
    for i in eachindex(p.a_p)
        append!(θ, (log(p.a_p[i]), log(p.a_s[i]), log(p.a_b[i]), p.phi_p[i], p.phi_s[i],
                    p.phi_b[i], log(p.f_b[i]), p.d_s[i], p.d_p[i]))
    end
    return θ
end

function unpack(θ)
    np = (length(θ) - NGLOBAL) ÷ NPER
    col(j) = [θ[NGLOBAL+NPER*(i-1)+j] for i in 1:np]
    return PairParams(; f0 = exp2(θ[1] / 12), B = exp(θ[2]), alpha_s = exp(θ[3]), beta_s = exp(θ[4]),
                      alpha_d = exp(θ[5]), beta_d = exp(θ[6]), t0 = θ[7] / 1000, tau = exp(θ[8]) / 1000,
                      a_p = exp.(col(1)), a_s = exp.(col(2)), a_b = exp.(col(3)), phi_p = col(4),
                      phi_s = col(5), phi_b = col(6), f_b = exp.(col(7)), d_s = col(8), d_p = col(9))
end

partial_freqs(f0, B, ns) = [n * f0 * sqrt(1 + B * n^2) for n in ns]

"""
    law_mask(np) -> mask

A gradient mask for `NoteFit.FitProblem` that holds the per-partial rate factors
``δ_s, δ_p`` fixed, so the decays are the laws alone.
"""
function law_mask(np::Integer)
    m = ones(NGLOBAL + NPER * np)
    for i in 1:np
        m[NGLOBAL+NPER*(i-1)+8] = 0
        m[NGLOBAL+NPER*(i-1)+9] = 0
    end
    return m
end

# Per-partial quantities from θ, shared by both renderers (scalar code, Enzyme-friendly).
@inline function partial(θ, i, n)
    f0 = exp2(θ[1] / 12); B = exp(θ[2])
    fn = n * f0 * sqrt(1 + B * n * n)
    o = NGLOBAL + NPER * (i - 1)
    σs = (exp(θ[3]) + exp(θ[4]) * fn * fn) * exp(θ[o+8])
    σp = σs + (exp(θ[5]) + exp(θ[6]) * fn * fn) * exp(θ[o+9])
    return fn, σp, σs, exp(θ[o+1]), exp(θ[o+2]), exp(θ[o+3]), θ[o+4], θ[o+5], θ[o+6], exp(θ[o+7])
end

"`(f_n, σ_p, σ_s)` per partial of the model θ (for reports)."
function component_rates(θ, cfg::PairConfig)
    out = NTuple{3,Float64}[]
    for (i, n) in enumerate(cfg.ns)
        fn, σp, σs = partial(θ, i, n)
        push!(out, (fn, σp, σs))
    end
    return out
end

# The onset gate, applied in place.
function gate!(y, θ, fs)
    t0 = θ[7] / 1000
    τ = exp(θ[8]) / 1000
    @inbounds for k in eachindex(y)
        t = (k - 1) / fs
        y[k] *= t > t0 ? -expm1(-(t - t0) / τ) : 0.0
    end
    return nothing
end

@inline function damped!(y, a, σ, ω, φ, fs)
    @inbounds for k in 0:length(y)-1
        y[k+1] += a * exp(-σ * k / fs) * cos(ω * k + φ)
    end
    return nothing
end

"""
    render_closed!(y, θ, cfg)

Sum of damped sinusoids times the onset gate; components at or above Nyquist are skipped.
"""
function render_closed!(y, θ, cfg::PairConfig)
    fill!(y, 0.0)
    fs = cfg.fs
    for (i, n) in enumerate(cfg.ns)
        fn, σp, σs, ap, as, ab, φp, φs, φb, fb = partial(θ, i, n)
        fn < fs / 2 || continue
        ω = 2π * fn / fs
        damped!(y, ap, σp, ω, φp, fs)
        damped!(y, as, σs, ω, φs, fs)
        fn + fb < fs / 2 && damped!(y, ab, σs, 2π * (fn + fb) / fs, φb, fs)
    end
    gate!(y, θ, fs)
    return nothing
end

"""
    render_recurrence!(y, θ, cfg)

The same note with complex one-poles in delta form (three per partial), as the Rust engine
computes it; equal to [`render_closed!`](@ref) up to rounding.
"""
function render_recurrence!(y, θ, cfg::PairConfig)
    fill!(y, 0.0)
    fs = cfg.fs
    for (i, n) in enumerate(cfg.ns)
        fn, σp, σs, ap, as, ab, φp, φs, φb, fb = partial(θ, i, n)
        fn < fs / 2 || continue
        ω = 2π * fn / fs
        NoteFit.resonate!(y, ap, φp, σp, ω, fs)
        NoteFit.resonate!(y, as, φs, σs, ω, fs)
        fn + fb < fs / 2 && NoteFit.resonate!(y, ab, φb, σs, 2π * (fn + fb) / fs, fs)
    end
    gate!(y, θ, fs)
    return nothing
end

end # module
