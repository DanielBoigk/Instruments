# Spike T-013: fit one synthetic piano note (C4) end to end and compare the two renderers.
# Prints the result tables of docs/backlog/piano/t-013-spike-differentiable-fit-of-one-note.md.
#
#   julia --project=training -t 4 training/scripts/t013_fit_one_note.jl [iters]   (0: renderer comparison only)
#
# Real data (Salamander C4) needs T-014; this script only uses a synthetic target.
using InstrumentsTraining
using InstrumentsTraining.NoteFit
using Printf: @printf, @sprintf
using Random: Xoshiro, randn, rand

const NF = InstrumentsTraining.NoteFit
const ITERS = isempty(ARGS) ? 400 : parse(Int, ARGS[1])
const FS = 48_000.0
const DUR = 1.5
const NP = 30

# A plausible C4: B from Piano 04's range, strike position 0.13 (comb notches near n = 8, 15, 23),
# decay laws σ = α + β f² (slow T60 ≈ 20 s at the fundamental, prompt T60 ≈ 3.5 s).
truth = NoteParams(; f0 = 261.63, B = 3.8e-4, alpha_s = 0.33, beta_s = 3e-8,
    alpha_d = 1.6, beta_d = 6e-8, w = 0.25,
    amps = [abs(sin(n * π * 0.13)) / n^0.9 for n in 1:NP])

rng = Xoshiro(13)
cfg = NoteConfig(FS, round(Int, DUR * FS), 2π .* rand(rng, NP))   # random phases in the target
target = zeros(cfg.nsamples)
render_closed!(target, pack(truth), cfg)
target .+= maximum(abs.(target)) * 10^(-70 / 20) .* randn(rng, cfg.nsamples)   # −70 dB noise
mcfg = NoteConfig(FS, cfg.nsamples, NP)                            # the model: zero phases

cents(a, b) = 1200 * log2(a / b)
dbr(a, b) = 20 * log10(a / b)

# --- Step 1 (minimal): partial tracking from a guess 40 cents off -------------------------
t_an = @elapsed (pn, pf) = measure_partials(target, FS, truth.f0 * 2^(40 / 1200), NP)
f0a, Ba = fit_f0_B(pn, pf)
println("## Analysis\n")
@printf("%d of %d partials tracked in %.2f s; f0 %+.4f cent, B %+.3f %% (from the peaks alone)\n\n",
        length(pn), NP, t_an, cents(f0a, truth.f0), 100 * (Ba / truth.B - 1))

# --- Start: deliberately worse than the analysis -----------------------------------------
function initial(cents_off = 30, bfac = 2.0; seed = 7)
    r = Xoshiro(seed)
    θ = pack(truth)
    θ[1] += cents_off / 100                          # f0 +30 cents (θ[1] is in semitones)
    θ[2] += log(bfac)                                # B × 2
    θ[3:6] .+= log(1.5)                              # every decay-law coefficient × 1.5
    θ[7] = 0.0                                       # w = 0.5
    θ[NF.NGLOBAL+1:end] .+= log(10^(6 / 20)) .* (2 .* rand(r, NP) .- 1)   # amplitudes ±6 dB
    return θ
end

function run(name, renderer, freq_weight; iters = ITERS, start = ())
    P = FitProblem(target, mcfg; renderer, freq_weight, peaks = (pn, pf))
    θ = initial(start...)
    loss_and_grad!(zero(θ), P, θ)                     # compile outside the timing
    θ = initial(start...)
    stats = @timed fit!(θ, P; iters, lr = 0.03)
    return (; name, θ, hist = stats.value, time = stats.time, P)
end

runs = ITERS == 0 ? [] : [run("closed form, STFT + f", render_closed!, 1e-2),
        run("recurrence, STFT + f", render_recurrence!, 1e-2),
        run("recurrence, STFT only", render_recurrence!, 0.0)]

ITERS == 0 || begin
println("## Recovered parameters ($ITERS Adam steps, lr 0.03 cosine)\n")
θ0 = unpack(initial())
cols = ["start"; [r.name for r in runs]]
println("| Parameter | true | ", join(cols, " | "), " |")
println("| --- | --- |", repeat(" --- |", length(cols)))
qs = [θ0; [unpack(r.θ) for r in runs]]
row(label, tv, f) = println("| $label | $tv | ", join([f(q) for q in qs], " | "), " |")
row("f0 (cent off)", "261.63 Hz", q -> @sprintf("%+.3f", cents(q.f0, truth.f0)))
row("B (rel. error)", "3.8e-4", q -> @sprintf("%+.2f %%", 100 * (q.B / truth.B - 1)))
for (s, lbl) in ((:alpha_s, "α_s"), (:beta_s, "β_s"), (:alpha_d, "α_d"), (:beta_d, "β_d"))
    row("$lbl (ratio)", string(getfield(truth, s)), q -> @sprintf("%.3f", getfield(q, s) / getfield(truth, s)))
end
row("w (slow fraction)", "0.25", q -> @sprintf("%.3f", q.w))
row("amplitudes, max error (partial n, its level)", "—", q -> begin
    e = abs.(dbr.(q.amps, truth.amps)); n = argmax(e)
    @sprintf("%.2f dB (n = %d, %.0f dB)", e[n], n, dbr(truth.amps[n], maximum(truth.amps)))
end)
row("amplitudes, median error", "—", q -> begin
    e = sort(abs.(dbr.(q.amps, truth.amps))); @sprintf("%.2f dB", e[length(e)÷2])
end)
# Decay times the fit sees: T60 of slow and prompt components at the fundamental and at 3 kHz
t60(σ) = 3 * log(10) / σ
for f in (261.63, 3000.0)
    row(@sprintf("T60 slow @ %.0f Hz", f), @sprintf("%.1f s", t60(truth.alpha_s + truth.beta_s * f^2)),
        q -> @sprintf("%.1f s", t60(q.alpha_s + q.beta_s * f^2)))
    row(@sprintf("T60 prompt @ %.0f Hz", f),
        @sprintf("%.2f s", t60(truth.alpha_s + truth.beta_s * f^2 + truth.alpha_d + truth.beta_d * f^2)),
        q -> @sprintf("%.2f s", t60(q.alpha_s + q.beta_s * f^2 + q.alpha_d + q.beta_d * f^2)))
end
println("| wall time | — | — | ", join([@sprintf("%.0f s", r.time) for r in runs], " | "), " |")

println("\n## Loss curves (total loss: STFT + 0.01 × mean squared cent error; STFT part in brackets)\n")
marks = unique([1; 10; 25; 50; 100; 200; ITERS ÷ 2; ITERS])
marks = sort(filter(<=(ITERS), marks))
println("| step | ", join([r.name for r in runs], " | "), " |")
println("| --- |", repeat(" --- |", length(runs)))
for i in marks
    println("| $i | ", join([@sprintf("%.4f (%.4f)", r.hist[i][1], r.hist[i][2]) for r in runs], " | "), " |")
end

end

# --- Sweep over starts: is the frequency term needed? ------------------------------------
if ITERS > 0
    starts = [(c, b) for c in (10, 30, 60, 100, -30, -60) for b in (2.0, 0.5)]
    jobs = [(st, fw) for st in starts for fw in (1e-2, 0.0)]
    res = Vector{Any}(undef, length(jobs))
    Threads.@threads for j in eachindex(jobs)
        st, fw = jobs[j]
        r = run("", render_recurrence!, fw; iters = 200, start = st)
        q = unpack(r.θ)
        res[j] = (cents(q.f0, truth.f0), 100 * (q.B / truth.B - 1),
                  maximum(abs.(dbr.(q.amps, truth.amps))), r.hist[end][2])
    end
    ok(x) = abs(x[1]) < 0.1 && abs(x[2]) < 1
    println("\n## Sweep: 200 steps from other starts (recurrence; decays × 1.5, amplitudes ±6 dB as above)\n")
    println("| start f0 | start B | STFT + f: f0 error, B error, max amp. error | STFT only: f0 error, B error, max amp. error |")
    println("| --- | --- | --- | --- |")
    fmt(x) = @sprintf("%s %+.3f cent, %+.2f %%, %.1f dB", ok(x) ? "✓" : "✗", x[1], x[2], x[3])
    for (i, st) in enumerate(starts)
        println(@sprintf("| %+d cent | × %.1f | ", st[1], st[2]), fmt(res[2i-1]), " | ", fmt(res[2i]), " |")
    end
    @printf("\nConverged (|f0| < 0.1 cent, |B| < 1 %%): with f %d of %d, STFT only %d of %d\n",
            count(ok, res[1:2:end]), length(starts), count(ok, res[2:2:end]), length(starts))
end

# --- Renderer comparison ------------------------------------------------------------------
println("\n## Closed form vs recurrence (forward, and loss + gradient; best of 3)\n")
println("| Signal | Renderer | forward | Enzyme reverse of the renderer | allocated by it | loss + gradient (incl. STFT) | max rel. gradient difference |")
println("| --- | --- | --- | --- | --- | --- | --- |")
for dur in (1.5, 3.0, 10.0)
    n = round(Int, dur * FS)
    c = NoteConfig(FS, n, NP)
    tg = zeros(n); render_closed!(tg, pack(truth), c)
    θ = initial()
    grads = Dict{String,Vector{Float64}}()
    for (name, r) in (("closed form", render_closed!), ("recurrence", render_recurrence!))
        P = FitProblem(tg, c; renderer = r, peaks = (pn, pf))
        g = zero(θ)
        loss_and_grad!(g, P, θ)
        tf = minimum(@elapsed(r(P.y, θ, c)) for _ in 1:3)
        dθ = zero(θ)
        rev = [@timed(NF.autodiff(NF.Reverse, r, NF.Const, NF.Duplicated(P.y, ones(n)),
                                  NF.Duplicated(θ, dθ), NF.Const(c))) for _ in 1:3]
        st = [@timed(loss_and_grad!(g, P, θ)) for _ in 1:3]
        tgr = minimum(s.time for s in st)
        bytes = minimum(s.bytes for s in st)
        grads[name] = copy(g)
        d = name == "recurrence" ?
            @sprintf("%.1e", maximum(abs.(g .- grads["closed form"])) / maximum(abs.(grads["closed form"]))) : "—"
        @printf("| %.1f s | %s | %.1f ms | %.0f ms | %.0f MB | %.0f ms | %s |\n", dur, name, 1e3 * tf,
                1e3 * minimum(x.time for x in rev), minimum(x.bytes for x in rev) / 2^20, 1e3 * tgr, d)
    end
end
println("\n(the STFT loss and its adjoint alone: ",
        @sprintf("%.0f ms", 1e3 * minimum(@elapsed(stft_loss_grad!(zeros(cfg.nsamples), STFTLoss(target), target)) for _ in 1:3)),
        " for 1.5 s)")
