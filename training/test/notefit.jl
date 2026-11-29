# Tests of the T-013 spike code (InstrumentsTraining.NoteFit), on small configurations.
using InstrumentsTraining.NoteFit
using Random: Xoshiro

small_truth(np) = NoteParams(; f0 = 220.0, B = 4e-4, alpha_s = 0.5, beta_s = 2e-7,
    alpha_d = 4.0, beta_d = 5e-7, w = 0.3, amps = [1 / n for n in 1:np])

@testset "NoteFit" begin
    @testset "pack/unpack" begin
        p = small_truth(5)
        q = unpack(pack(p))
        for f in (:f0, :B, :alpha_s, :beta_s, :alpha_d, :beta_d, :w)
            @test getfield(q, f) ≈ getfield(p, f)
        end
        @test q.amps ≈ p.amps
    end

    @testset "closed form = recurrence (delta form)" begin
        cfg = NoteConfig(48_000.0, 48_000, collect(range(0, 2π; length = 12)))
        θ = pack(small_truth(12))
        y1 = zeros(cfg.nsamples); y2 = zeros(cfg.nsamples)
        render_closed!(y1, θ, cfg)
        render_recurrence!(y2, θ, cfg)
        @test maximum(abs.(y1 .- y2)) < 1e-9 * maximum(abs.(y1))
        # partials above Nyquist are skipped by both
        cfg2 = NoteConfig(2_000.0, 500, 12)
        render_closed!(view(y1, 1:500), θ, cfg2)
        render_recurrence!(view(y2, 1:500), θ, cfg2)
        @test y1[1:500] ≈ y2[1:500]
    end

    @testset "STFT adjoint matches finite differences" begin
        rng = Xoshiro(1)
        target = randn(rng, 600)
        y = target .+ 0.3 .* randn(rng, 600)
        L = STFTLoss(target; nffts = (64, 128))
        dy = zeros(600)
        l0 = stft_loss_grad!(dy, L, y)
        @test l0 ≈ stft_loss(L, y)
        @test stft_loss(L, target) == 0
        h = 1e-6
        for t in (1, 50, 77, 300, 599)
            e = zeros(600); e[t] = h
            fd = (stft_loss(L, y .+ e) - stft_loss(L, y .- e)) / 2h
            @test dy[t] ≈ fd rtol = 1e-4 atol = 1e-9
        end
        @test_throws DimensionMismatch stft_loss(L, zeros(10))
    end

    @testset "Enzyme gradient matches finite differences ($r)" for r in
            (render_closed!, render_recurrence!)
        cfg = NoteConfig(8_000.0, 2_000, 6)
        truth = small_truth(6)
        target = zeros(cfg.nsamples); render_closed!(target, pack(truth), cfg)
        p = small_truth(6)
        θ = pack(p) .+ 0.05 .* sin.(1:length(pack(p)))     # off the optimum
        n, f = measure_partials(target, cfg.fs, 225.0, 6)
        P = FitProblem(target, cfg; renderer = r, nffts = (128, 256), peaks = (n, f))
        g = zero(θ)
        loss_and_grad!(g, P, θ)
        h = 1e-6
        for i in eachindex(θ)
            e = zero(θ); e[i] = h
            fd = (NoteFit.loss(P, θ .+ e) - NoteFit.loss(P, θ .- e)) / 2h
            @test g[i] ≈ fd rtol = 1e-3 atol = 1e-7
        end
    end

    @testset "partial analysis recovers f0 and B" begin
        cfg = NoteConfig(16_000.0, 16_000, 20)
        truth = small_truth(20)
        y = zeros(cfg.nsamples); render_closed!(y, pack(truth), cfg)
        n, f = measure_partials(y, cfg.fs, 215.0, 20)
        @test length(n) >= 18
        f0, B = fit_f0_B(n, f)
        @test abs(1200 * log2(f0 / truth.f0)) < 0.2
        @test B ≈ truth.B rtol = 0.01
    end

    @testset "synthetic recovery (small)" begin
        np = 8
        cfg = NoteConfig(8_000.0, 4_000, np)
        truth = small_truth(np)
        target = zeros(cfg.nsamples); render_closed!(target, pack(truth), cfg)
        n, f = measure_partials(target, cfg.fs, 225.0, np)
        P = FitProblem(target, cfg; renderer = render_recurrence!, nffts = (128, 256, 512),
                       peaks = (n, f), freq_weight = 1e-2)
        θ = pack(truth)
        θ[1] += 0.3                       # +30 cents
        θ[2] += log(2.0)                  # B × 2
        θ[3:6] .+= log(1.5)               # decays × 1.5
        θ[NoteFit.NGLOBAL+1:end] .+= 0.5 .* sin.(1:np)   # amplitudes ± 4 dB
        hist = fit!(θ, P; iters = 200, lr = 0.05)
        q = unpack(θ)
        @test hist[end][1] < 0.2 * hist[1][1]
        @test abs(1200 * log2(q.f0 / truth.f0)) < 0.5
        @test q.B ≈ truth.B rtol = 0.05
        @test maximum(abs.(20 .* log10.(q.amps ./ truth.amps))) < 1.0
    end
end
