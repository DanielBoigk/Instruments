# Tests of the T-036 model (InstrumentsTraining.PairFit) and the noise floor of the STFT loss.
using InstrumentsTraining.NoteFit: NoteFit, STFTLoss, stft_loss, stft_loss_grad!, noise_floor,
    measure_partials, FitProblem, loss_and_grad!, fit!
using InstrumentsTraining.PairFit: PairFit, PairParams, PairConfig, law_mask
# NoteFit exports pack/unpack/render_*! too: always qualify PairFit's
using Random: Xoshiro

# A note with a beating slow pair on every partial, random phases, an onset after 5 ms.
function pair_truth(np; rng = Xoshiro(7))
    return PairParams(; f0 = 220.0, B = 4e-4, alpha_s = 0.6, beta_s = 2e-7, alpha_d = 5.0,
                      beta_d = 4e-7, t0 = 0.005, tau = 0.002,
                      a_p = [0.6 / n for n in 1:np], a_s = [0.3 / n for n in 1:np],
                      a_b = [0.15 / n for n in 1:np],
                      phi_p = 2π .* rand(rng, np), phi_s = 2π .* rand(rng, np),
                      phi_b = 2π .* rand(rng, np), f_b = [0.8 + 0.35n for n in 1:np])
end

@testset "PairFit" begin
    @testset "pack/unpack" begin
        p = pair_truth(4)
        q = PairFit.unpack(PairFit.pack(p))
        for f in fieldnames(PairParams)
            @test getfield(q, f) ≈ getfield(p, f)
        end
        @test length(PairFit.pack(p)) == PairFit.NGLOBAL + PairFit.NPER * 4
        m = law_mask(4)
        @test sum(m) == length(m) - 8
    end

    @testset "closed form = recurrence, gate" begin
        cfg = PairConfig(16_000.0, [1, 2, 3, 5, 8])
        p = pair_truth(5)
        θ = PairFit.pack(p)
        y1 = zeros(8_000); y2 = zeros(8_000)
        PairFit.render_closed!(y1, θ, cfg)
        PairFit.render_recurrence!(y2, θ, cfg)
        @test maximum(abs.(y1 .- y2)) < 1e-9 * maximum(abs.(y1))
        @test all(iszero, y1[1:80])                    # before t0 = 5 ms
        @test maximum(abs.(y1[200:end])) > 0.1
        # partial numbers with gaps: partial 8 is at 8 f0 √(1 + 64 B)
        @test PairFit.partial_freqs(220.0, 4e-4, cfg.ns)[end] ≈ 8 * 220 * sqrt(1 + 64 * 4e-4)
        # a vanishing beat partner and equal laws give one decaying sinusoid per partial
        q = pair_truth(1)
        q = PairParams(; (f => getfield(q, f) for f in fieldnames(PairParams))...,
                       a_b = [1e-300], a_p = [1e-300], tau = 1e-9, t0 = -1.0)
        y = zeros(4_000); PairFit.render_closed!(y, PairFit.pack(q), PairConfig(16_000.0, [1]))
        f1 = 220 * sqrt(1 + 4e-4); σ = 0.6 + 2e-7 * f1^2
        ref = [q.a_s[1] * exp(-σ * k / 16_000) * cos(2π * f1 * k / 16_000 + q.phi_s[1]) for k in 0:3_999]
        @test y ≈ ref rtol = 1e-9
    end

    @testset "noise floor: measured, and its adjoint" begin
        rng = Xoshiro(3)
        fs = 8_000.0
        n = 8_000
        noise = 1e-3 .* randn(rng, n)
        tone = [0.5 * exp(-2k / fs) * cos(2π * 1000 * k / fs) for k in 0:n-1]
        L = STFTLoss(tone .+ noise; nffts = (256, 512), fs, noise_halfwidth = 200)
        for r in L.res
            # white noise of RMS s through a Hann window of N: |X| ≈ s √(3N/8)
            expect = 1e-3 * sqrt(3 * r.nfft / 8)
            k1000 = round(Int, 1000 * r.nfft / fs) + 1
            @test 0.7 < r.floor[k1000] / expect < 1.0          # at the tone: the noise beside it
            @test 0.7 < r.floor[10] / expect < 1.0             # Rayleigh median: 0.83
        end
        @test_throws ArgumentError STFTLoss(tone; noise_halfwidth = 100)
        # the floored loss sees a clean tone as matching the noisy target better than the raw one
        L0 = STFTLoss(tone .+ noise; nffts = (256, 512))
        @test stft_loss(L, tone) < 0.5 * stft_loss(L0, tone)
        y = tone .+ 0.3 .* noise
        dy = zeros(n)
        l = stft_loss_grad!(dy, L, y)
        @test l ≈ stft_loss(L, y)
        h = 1e-7
        for t in (1, 333, 4_000, 7_999)
            e = zeros(n); e[t] = h
            fd = (stft_loss(L, y .+ e) - stft_loss(L, y .- e)) / 2h
            @test dy[t] ≈ fd rtol = 1e-3 atol = 1e-9
        end
        @test noise_floor([1.0 2 3; 10 20 30; 4 5 6], 0) == [2.0, 20, 5]
        @test noise_floor([1.0 2 3; 10 20 30; 4 5 6], 1) == [11.0, 5, 12.5]
    end

    @testset "Enzyme gradient matches finite differences ($r)" for r in
            (PairFit.render_closed!, PairFit.render_recurrence!)
        cfg = PairConfig(8_000.0, [1, 2, 4])
        truth = pair_truth(3)
        target = zeros(3_000); PairFit.render_closed!(target, PairFit.pack(truth), cfg)
        θ = PairFit.pack(truth) .+ 0.05 .* sin.(1:length(PairFit.pack(truth)))
        n, f = measure_partials(target, cfg.fs, 222.0, 4)
        mask = law_mask(3)
        P = FitProblem(target, cfg; renderer = r, nffts = (128, 256), peaks = (n, f),
                       fs = cfg.fs, noise_halfwidth = 50, mask)
        g = zero(θ)
        loss_and_grad!(g, P, θ)
        h = 1e-6
        for i in eachindex(θ)
            e = zero(θ); e[i] = h
            fd = (NoteFit.loss(P, θ .+ e) - NoteFit.loss(P, θ .- e)) / 2h
            @test g[i] ≈ mask[i] * fd rtol = 1e-3 atol = 1e-7
        end
    end

    @testset "synthetic recovery: beating pair, phases, onset, floor" begin
        np = 6
        fs = 8_000.0
        cfg = PairConfig(fs, collect(1:np))
        truth = pair_truth(np)
        target = zeros(round(Int, 2.5fs)); PairFit.render_closed!(target, PairFit.pack(truth), cfg)
        target .+= 1e-4 .* randn(Xoshiro(11), length(target))       # -70 dB re the peak
        n, f = measure_partials(target, fs, 222.0, np)
        P = FitProblem(target, cfg; renderer = PairFit.render_recurrence!, nffts = (128, 256, 512, 1024, 2048),
                       peaks = (n, f), fs, noise_halfwidth = 60, mask = law_mask(np))
        p = pair_truth(np)
        start = PairParams(; f0 = p.f0 * 2^(10 / 1200), B = 1.5p.B, alpha_s = 1.3p.alpha_s,
                           beta_s = 1.3p.beta_s, alpha_d = 1.3p.alpha_d, beta_d = 1.3p.beta_d,
                           t0 = p.t0 + 0.001, tau = 2p.tau, a_p = p.a_p .* 10 .^ (3 .* sin.(1:np) ./ 20),
                           a_s = p.a_s .* 10 .^ (3 .* cos.(1:np) ./ 20), a_b = p.a_b .* 0.7,
                           phi_p = p.phi_p .+ 0.4, phi_s = p.phi_s .- 0.3, phi_b = p.phi_b .+ 0.5,
                           f_b = p.f_b .* 1.05)    # 20 % off is outside the basin (T-036)
        θ = PairFit.pack(start)
        hist = fit!(θ, P; iters = 300, lr = 0.03)
        q = PairFit.unpack(θ)
        @test hist[end][1] < 0.3 * hist[1][1]
        @test abs(1200 * log2(q.f0 / p.f0)) < 0.5
        @test q.B ≈ p.B rtol = 0.05
        @test abs(q.t0 - p.t0) < 1.5e-3       # weakly identified: it stays, it does not converge
        @test maximum(abs.(q.f_b ./ p.f_b .- 1)) < 0.01
        σs(x, f) = x.alpha_s + x.beta_s * f^2
        σp(x, f) = σs(x, f) + x.alpha_d + x.beta_d * f^2
        for fr in (220.0, 1300.0)
            @test σs(q, fr) ≈ σs(p, fr) rtol = 0.1
            @test σp(q, fr) ≈ σp(p, fr) rtol = 0.1
        end
        for a in (:a_p, :a_s, :a_b)
            @test maximum(abs.(20 .* log10.(getfield(q, a) ./ getfield(p, a)))) < 1.0
        end
        rel(x, y) = abs(rem2pi(x - y, RoundNearest))
        @test maximum(rel.(q.phi_b .- q.phi_s, p.phi_b .- p.phi_s)) < 0.2
    end
end
