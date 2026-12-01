# Tests of the T-038 code (InstrumentsTraining.TailFit): the envelope-domain fit of decay-law
# curves, its time weighting, and the STFT loss's span weights.
using InstrumentsTraining.NoteFit: NoteFit, STFTLoss, stft_loss, stft_loss_grad!, fit!
using InstrumentsTraining.KeyboardFit
using InstrumentsTraining.KeyboardFit: KeyboardFit, coef_index
using InstrumentsTraining.NoteAnalysis: NoteAnalysis, Envelopes, et_frequency
using InstrumentsTraining.TailFit
using Random: Xoshiro

# Truth per note: shared rates from the laws, a beating slow pair, per-channel amplitudes.
function tail_truth(cfg, f0, laws; rng)
    θ = zeros(KeyboardFit.nparams(cfg))
    θ[1] = 12log2(f0); θ[2] = log(3e-4); θ[3:6] .= laws
    for c in 1:cfg.nch
        θ[joint_index(cfg, 0, :t0; ch = c)] = 2.0
        θ[joint_index(cfg, 0, :tau; ch = c)] = log(1.0)
    end
    for (i, n) in enumerate(cfg.ns)
        θ[joint_index(cfg, i, :fb)] = log(0.4 + 0.25n)
        for c in 1:cfg.nch
            g = c == 1 ? 0.0 : 0.5 * sin(2n)
            θ[joint_index(cfg, i, :ap; ch = c)] = log(0.3 / n) + g
            θ[joint_index(cfg, i, :as; ch = c)] = log(0.12 / n) - g
            θ[joint_index(cfg, i, :ab; ch = c)] = log(0.05 / n)
            for w in (:phip, :phis, :phib)
                θ[joint_index(cfg, i, w; ch = c)] = 2π * rand(rng)
            end
        end
    end
    return θ
end

law_curve(Θ, k) = curve_laws(Θ, k)
t60s(l, f) = (σs = exp(l[1]) + exp(l[2]) * f^2; σp = σs + exp(l[3]) + exp(l[4]) * f^2; (6.9078 / σs, 6.9078 / σp))

@testset "TailFit" begin
    @testset "span weights" begin
        t = collect(0.01:0.02:9.99)
        w = span_weights(t)
        @test sum(w) ≈ 1
        @test sum(w[t .< 2]) ≈ 1 / 3 && sum(w[2 .<= t .< 6]) ≈ 1 / 3 && sum(w[t .>= 6]) ≈ 1 / 3
        @test sum(span_weights(t[t .< 4])[t[t .< 4] .< 2]) ≈ 1 / 2       # two spans present
        @test all(span_weights(t; edges = ()) .≈ 1 / length(t))
    end

    @testset "STFT loss with span weights: spans count alike, gradient checks" begin
        fs = 4000.0
        n = 4 * 4000
        rng = Xoshiro(2)
        tgt = [exp(-0.5k / fs) * cos(2π * 300k / fs) + 1e-3randn(rng) for k in 0:n-1]
        L = STFTLoss(tgt; nffts = (256, 512), fs, span_edges = (1.0, 3.0))
        for r in L.res
            m = size(r.target, 2)
            tc = [((j - 1) * r.hop + r.nfft / 2) / fs for j in 1:m]
            @test sum(r.frame_w) ≈ m
            @test sum(r.frame_w[tc .< 1]) ≈ sum(r.frame_w[tc .>= 3]) ≈ m / 3
        end
        y = [0.8exp(-0.7k / fs) * cos(2π * 300k / fs) for k in 0:n-1]
        dy = zero(y)
        stft_loss_grad!(dy, L, y)
        v = randn(Xoshiro(3), n)
        h = 1e-6
        fd = (stft_loss(L, y .+ h .* v) - stft_loss(L, y .- h .* v)) / 2h
        @test isapprox(sum(dy .* v), fd; rtol = 1e-2)
    end

    @testset "envelope fit recovers curves: beating slow pair, noise floor, non-decaying line" begin
        fs = 8000.0
        dur = 10.0
        keys = [50, 57, 64, 71]
        rng = Xoshiro(11)
        # true curves (segment 2): slow T60 ~ 14…25 s, prompt ~ 3…6 s at f0
        Θt = zeros(KeyboardFit.NCURVE)
        for (l, c) in enumerate(((log(0.25), -0.15, 0.0), (log(6e-8), 0.0, 0.0), (log(1.2), 0.0, 0.0), (log(1e-6), -0.2, 0.0)))
            for p in 0:2
                Θt[coef_index(l, 2, p)] = c[p+1]
            end
        end
        notes = EnvelopeProblem[]
        θts = Vector{Float64}[]
        for k in keys
            f0 = et_frequency(k)
            cfg = JointConfig(fs, [1, 2, 3], 2)
            θ = tail_truth(cfg, f0, law_curve(Θt, k); rng)
            push!(θts, θ)
            envs = map(1:2) do c
                y = zeros(round(Int, dur * fs)); render_joint_closed!(y, θ, cfg, c)
                y .+= 2e-5 .* randn(rng, length(y))                              # noise floor
                fl = (f0 * sqrt(1 + 3e-4) + 2 * f0 * sqrt(1 + 12e-4)) / 2            # halfway, partials 1–2
                y .+= [2e-4 * cos(2π * fl * j / fs + 1.0) for j in 0:length(y)-1]   # does not decay
                on = round(Int, 2e-3 * fs) + 1
                fr = [n * f0 * sqrt(1 + 3e-4 * n^2) for n in cfg.ns]
                measured_envelopes(y, fs, on, fr, f0)
            end
            push!(notes, EnvelopeProblem(cfg, envs, [2e-3, 2e-3]))
        end
        # start: curves off by 40 % in every law, amplitudes off by up to ±30 % (beat rates and
        # phases as found: in use they come from T-037's audio-domain fit)
        amps = [joint_index(JointConfig(fs, [1, 2, 3], 2), i, w; ch = c) for i in 1:3, w in (:ap, :as, :ab), c in 1:2]
        Θ = vcat(Θt .+ [p == 0 ? log(1.4) * (iseven(l) ? 1 : -1) : 0.0 for l in 1:4 for s in 1:2 for p in 0:2],
                 [θ .+ [0.3 * sin(7j) * (j in amps) for j in eachindex(θ)] for θ in θts]...)
        C = CurveProblem(notes, keys)
        l0 = NoteFit.loss(C, Θ)
        fit!(Θ, C; iters = 400, lr = 0.03)
        l1 = NoteFit.loss(C, Θ)
        @test l1 < 0.05l0
        for (j, k) in enumerate(keys)
            f0 = et_frequency(k)
            ts, tp = t60s(curve_laws(Θ, k), f0)
            rs, rp = t60s(curve_laws(Θt, k), f0)
            @test abs(ts / rs - 1) < 0.05
            @test abs(tp / rp - 1) < 0.10
            # the excess after 6 s is near zero at the truth and at the fit
            ex = filter(isfinite, vcat(partial_tail_excess(notes[j], note_view(C, Θ, j))...))
            @test all(abs.(ex) .< 1.0)
        end
    end

    @testset "time weighting: the attack keeps its say against a long tail" begin
        # one partial whose tail holds a third, slower decay the model cannot follow
        fs = 8000.0
        cfg = JointConfig(fs, [1], 1)
        f0 = 100.0
        t = collect(0.02:0.02:24.0)
        amp = @. sqrt((0.5exp(-3.0t))^2 + (0.1exp(-0.3t))^2 + (0.01exp(-0.06t))^2)
        env = Envelopes(t, reshape(amp, :, 1), [1e-6], 2048)
        θ0 = zeros(KeyboardFit.nparams(cfg))
        θ0[1] = 12log2(f0); θ0[2] = log(1e-4)
        θ0[3:6] .= (log(0.2), log(1e-6), log(1.0), log(1e-6))
        θ0[joint_index(cfg, 1, :fb)] = log(0.3)
        θ0[joint_index(cfg, 1, :ap)] = log(0.4); θ0[joint_index(cfg, 1, :as)] = log(0.2)
        θ0[joint_index(cfg, 1, :ab)] = log(1e-3)
        Pw = EnvelopeProblem(cfg, [env], [0.0])
        Pu = EnvelopeProblem(cfg, [env], [0.0]; edges = ())
        θw = copy(θ0); fit!(θw, Pw; iters = 600, lr = 0.03)
        θu = copy(θ0); fit!(θu, Pu; iters = 600, lr = 0.03)
        early(P, θ) = envelope_rms(P, θ; to = 2.0)[1][1]
        late(P, θ) = envelope_rms(P, θ; from = 6.0)[1][1]
        @test early(Pw, θw) < 0.5early(Pu, θu)            # unweighted gives up the attack
        @test late(Pu, θu) < late(Pw, θw)
    end
end
