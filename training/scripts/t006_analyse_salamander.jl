# T-006: per-note analysis of Salamander Grand Piano V3 (Piano 12, step 1 items 1–3, step 2).
#
#   julia --project=training -t 4 training/scripts/t006_analyse_salamander.jl          # all
#   julia --project=training training/scripts/t006_analyse_salamander.jl C4v8 A0v8   # look
#
# With no arguments: analyses all 30 keys × 16 velocities × 2 channels, writes the tables
# of training/results/salamander/ (CC BY 4.0, ADR-0007) and prints the summary tables of
# docs/backlog/piano/t-006-per-note-analysis-of-salamander.md. With sample names: prints the
# per-partial results of those samples and writes nothing.

using InstrumentsTraining.Wav
using InstrumentsTraining.NoteAnalysis
using Printf: @printf, @sprintf
using TOML: TOML

const ROOT = dirname(dirname(@__DIR__))
const SAMPLES = joinpath(ROOT, "data", "salamander", "samples", "SalamanderGrandPianoV3_48khz24bit",
                         "48khz24bit")
const OUT = joinpath(ROOT, "training", "results", "salamander")
const NAMES = [n * string(o) for o in 0:8 for n in ("C", "D#", "F#", "A")
               if 21 <= note_midi(n * string(o)) <= 108]

t60(σ) = 3log(10) / σ
dbs(x) = 20log10(x)
fmt(x; d = 4) = isfinite(x) ? @sprintf("%.*g", d, x) : ""

struct Result
    note::String
    key::Int
    vel::Int
    ch::Int
    a::ChannelAnalysis
end

function analyse_file(note, vel)
    x, fs = read_wav(joinpath(SAMPLES, "$(note)v$(vel).wav"))
    k = note_midi(note)
    return [Result(note, k, vel, c, analyse_channel(view(x, :, c), fs, et_frequency(k)))
            for c in 1:size(x, 2)]
end

function show_result(r::Result)
    t = r.a.track
    @printf("\n%sv%d ch%d: onset %.1f ms, f0 %.3f Hz (%+.2f cent vs ET), B %.3e, %d partials, dropped %s\n",
            r.note, r.vel, r.ch, 1000(r.a.onset - 1) / 48_000, t.f0, cents(t.f0, et_frequency(r.key)), t.B,
            length(t.n), string(t.dropped))
    println("  n  f/Hz      res/c  floor/dB kind  a_p/dB T60p/s  a_s/dB T60s/s  a_b/dB beat/Hz knee/s t_end/s rms/dB")
    for (i, n) in enumerate(t.n)
        d = r.a.decays[i]
        @printf("%3d %9.2f %6.2f %7.1f %4d %7.1f %6.2f %7.1f %6.2f %7.1f %7.3f %6.2f %6.2f %6.2f\n", n, t.f[i],
                t.resid_cents[i], dbs(r.a.env.floor[i]), d.kind, dbs(d.a_p), t60(d.sigma_p), dbs(d.a_s),
                t60(d.sigma_s), dbs(d.a_b), d.beat_hz, d.knee, d.t_end, d.rms_db)
    end
end

function main(args)
    isdir(SAMPLES) || error("Salamander not found in $SAMPLES; run training/scripts/download.jl salamander")
    if !isempty(args)
        for a in args
            m = match(r"^(.+)v(\d+)$", a)
            m === nothing && error("sample names look like C4v8")
            foreach(show_result, analyse_file(m[1], parse(Int, m[2])))
        end
        return
    end
    jobs = [(n, v) for n in NAMES for v in 1:16]
    results = Vector{Vector{Result}}(undef, length(jobs))
    t0 = time()
    Threads.@threads :greedy for j in eachindex(jobs)          # one job at a time: bass notes are slow
        results[j] = analyse_file(jobs[j]...)
    end
    res = reduce(vcat, results)
    @printf("analysed %d channels of %d samples in %.0f s on %d threads\n", length(res), length(jobs),
            time() - t0, Threads.nthreads())
    mkpath(OUT)
    write_tables(res)
    keys = per_key(res)
    curves = smooth(keys)
    write_keys(keys)
    write_curves(curves, keys)
    write_licence()
    report(res, keys, curves)
end

# ---------------------------------------------------------------------------------------
# Raw tables

function write_tables(res)
    open(joinpath(OUT, "notes.csv"), "w") do io
        println(io, "note,key,velocity,channel,onset_s,f0_hz,cents_et,B,npartials,dropped,resid_rms_cents")
        for r in res
            t = r.a.track
            rr = isempty(t.resid_cents) ? NaN : sqrt(sum(abs2, t.resid_cents) / length(t.resid_cents))
            println(io, join([r.note, r.key, r.vel, r.ch, fmt((r.a.onset - 1) / 48_000), fmt(t.f0; d = 8),
                              fmt(cents(t.f0, et_frequency(r.key))), fmt(t.B), length(t.n),
                              join(t.dropped, ' '), fmt(rr; d = 3)], ','))
        end
    end
    open(joinpath(OUT, "partials.csv"), "w") do io
        println(io, "note,velocity,channel,n,f_hz,resid_cents,floor_db,kind,a_p_db,sigma_p,a_s_db,sigma_s," *
                    "phase,a_b_db,beat_hz,phase_b,knee_s,t_end_s,rms_db")
        for r in res, (i, n) in enumerate(r.a.track.n)
            d = r.a.decays[i]
            println(io, join([r.note, r.vel, r.ch, n, fmt(r.a.track.f[i]; d = 7), fmt(r.a.track.resid_cents[i]; d = 3),
                              fmt(dbs(r.a.env.floor[i])), d.kind, fmt(dbs(d.a_p)), fmt(d.sigma_p),
                              fmt(dbs(d.a_s)), fmt(d.sigma_s), fmt(d.phase; d = 3), fmt(dbs(d.a_b)),
                              fmt(d.beat_hz; d = 3), fmt(d.phase_b; d = 3),
                              fmt(d.knee; d = 3), fmt(d.t_end; d = 3), fmt(d.rms_db; d = 2)], ','))
        end
    end
end

# ---------------------------------------------------------------------------------------
# Per key: medians over channels and velocities, decay laws

spread(v) = isempty(v) ? NaN : quantile(v, 0.75) - quantile(v, 0.25)

function per_key(res)
    out = []
    for note in NAMES
        rs = filter(r -> r.note == note, res)
        k = note_midi(note)
        ok = filter(r -> r.a.track.B > 0, rs)
        c = [cents(r.a.track.f0, et_frequency(k)) for r in ok]
        B = [r.a.track.B for r in ok]
        # channel difference per velocity (same strings, two mics)
        dch = Float64[]
        dBch = Float64[]
        for v in 1:16
            p = filter(r -> r.vel == v, ok)
            length(p) == 2 || continue
            push!(dch, abs(cents(p[1].a.track.f0, p[2].a.track.f0)))
            push!(dBch, abs(log(p[1].a.track.B / p[2].a.track.B)))
        end
        # per partial: median rates over channels and velocities (two-component fits only)
        maxn = maximum((isempty(r.a.track.n) ? 0 : maximum(r.a.track.n) for r in rs); init = 0)
        fn = Float64[]; σp = Float64[]; σs = Float64[]; wn = Float64[]; nn = Int[]
        beats = Float64[]; kinds = zeros(Int, 4)
        for n in 1:maxn
            f = Float64[]; p = Float64[]; s = Float64[]
            for r in rs
                i = findfirst(==(n), r.a.track.n)
                i === nothing && continue
                d = r.a.decays[i]
                kinds[d.kind+1] += 1
                push!(f, r.a.track.f[i])
                if d.kind >= 2 && isfinite(d.knee)
                    push!(p, d.sigma_p); push!(s, d.sigma_s)
                end
                d.kind == 3 && push!(beats, d.beat_hz)
            end
            length(s) >= 3 || continue
            push!(nn, n); push!(fn, median(f)); push!(σp, median(p)); push!(σs, median(s))
            push!(wn, length(s))
        end
        αp, βp, ep = decay_law(fn, σp; w = wn)
        αs, βs, es = decay_law(fn, σs; w = wn)
        push!(out, (; note, key = k, f0 = median([r.a.track.f0 for r in ok]), cents = median(c),
                    cents_vel_iqr = spread(c), cents_ch = median(dch), B = median(B),
                    B_vel_iqr = spread(log.(B)), B_ch = median(dBch),
                    npartials = median([length(r.a.track.n) for r in rs]),
                    resid = median([isempty(r.a.track.resid_cents) ? NaN :
                                    sqrt(sum(abs2, r.a.track.resid_cents) / length(r.a.track.resid_cents))
                                    for r in ok]),
                    kinds, beat = isempty(beats) ? NaN : median(beats), nlaw = length(nn),
                    alpha_p = αp, beta_p = βp, err_p = ep, alpha_s = αs, beta_s = βs, err_s = es,
                    fn, sp = σp, ss = σs))
    end
    return out
end

function write_keys(keys)
    open(joinpath(OUT, "keys.csv"), "w") do io
        println(io, "note,key,f0_hz,cents_et,cents_vel_iqr,cents_channel_diff,B,logB_vel_iqr,logB_channel_diff," *
                    "npartials,resid_rms_cents,fits_none,fits_one,fits_two,fits_beat,beat_hz_median," *
                    "law_partials,alpha_p,beta_p,law_err_p,alpha_s,beta_s,law_err_s")
        for q in keys
            println(io, join([q.note, q.key, fmt(q.f0; d = 8), fmt(q.cents), fmt(q.cents_vel_iqr; d = 3),
                              fmt(q.cents_ch; d = 3), fmt(q.B), fmt(q.B_vel_iqr; d = 3), fmt(q.B_ch; d = 3),
                              fmt(q.npartials; d = 3), fmt(q.resid; d = 3), q.kinds..., fmt(q.beat; d = 3),
                              q.nlaw, fmt(q.alpha_p), fmt(q.beta_p), fmt(q.err_p; d = 3), fmt(q.alpha_s),
                              fmt(q.beta_s), fmt(q.err_s; d = 3)], ','))
        end
    end
end

# ---------------------------------------------------------------------------------------
# Step 2: curves over key number

function smooth(keys)
    k = Float64[q.key for q in keys]
    curve(y; breaks, degree) = (segs = fit_piecewise(k, y; breaks, degree); (; breaks, degree, segs))
    logB = [log10(q.B) for q in keys]
    brk, _ = best_break(k, logB; candidates = 27:3:72, degree = 1)
    br = isfinite(brk) ? [brk] : Float64[]
    lg(v) = [x > 0 ? log10(x) : NaN for x in v]
    return Dict(
        "cents_et" => curve([q.cents for q in keys]; breaks = Float64[], degree = 3),
        "log10_B" => curve(logB; breaks = br, degree = 2),
        "log10_alpha_s" => curve(lg([q.alpha_s for q in keys]); breaks = br, degree = 2),
        "log10_beta_s" => curve(lg([q.beta_s for q in keys]); breaks = br, degree = 2),
        "log10_alpha_p" => curve(lg([q.alpha_p for q in keys]); breaks = br, degree = 2),
        "log10_beta_p" => curve(lg([q.beta_p for q in keys]); breaks = br, degree = 2),
    )
end

function write_curves(curves, keys)
    d = Dict{String,Any}(
        "about" => "Smoothed per-key curves of T-006 (Piano 12 step 2), fitted to keys.csv. " *
                   "Each curve: polynomial segments in x = (key - 60)/12, coefficients from x^0 up; " *
                   "a segment covers lo <= key < hi; 'values' evaluates the curve at keys 21..108.",
        "keys" => collect(21:108))
    for (name, c) in curves
        d[name] = Dict{String,Any}(
            "breaks" => c.breaks, "degree" => c.degree,
            "segments" => [Dict("lo" => isfinite(lo) ? lo : 0.0, "hi" => isfinite(hi) ? hi : 128.0,
                                "coeffs" => co) for (lo, hi, co) in c.segs],
            "values" => [round(eval_piecewise(c.segs, kk); sigdigits = 6) for kk in 21:108])
    end
    open(io -> TOML.print(io, d; sorted = true), joinpath(OUT, "curves.toml"), "w")
end

function write_licence()
    write(joinpath(OUT, "LICENSE"), """
        The tables in this directory are licensed under CC-BY-4.0.
        Licence text: https://creativecommons.org/licenses/by/4.0/

        They were measured from the Salamander Grand Piano V3 recordings (see ATTRIBUTION.md);
        their licence is the most restrictive among their sources (ADR-0007).
        """)
    write(joinpath(OUT, "ATTRIBUTION.md"), """
        # Attribution

        Licence of these tables: CC-BY-4.0.

        Measured from:

        - **Salamander Grand Piano** V3 (48 kHz / 24 bit) by Alexander Holm (CC-BY-3.0),
          <https://sfzinstruments.github.io/pianos/salamander>
          Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0)
        """)
end

# ---------------------------------------------------------------------------------------
# Summary for the task page

function report(res, keys, curves)
    println("\n### Per key (medians over 16 velocities × 2 channels)\n")
    println("| key | f0 / Hz | vs ET / cent | curve / cent | B | curve B | partials | resid / cent | T60 slow @ f0 / s | T60 prompt @ f0 / s | two-slope fits | beat fits | median beat / Hz |")
    println("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for q in keys
        cc = eval_piecewise(curves["cents_et"].segs, q.key)
        cB = 10^eval_piecewise(curves["log10_B"].segs, q.key)
        tot = sum(q.kinds)
        @printf("| %s | %.2f | %+.1f | %+.1f | %.2e | %.2e | %.0f | %.2f | %s | %s | %d %% | %d %% | %s |\n", q.note,
                q.f0, q.cents, cc, q.B, cB, q.npartials, q.resid,
                fmt(t60(q.alpha_s + q.beta_s * q.f0^2); d = 3), fmt(t60(q.alpha_p + q.beta_p * q.f0^2); d = 3),
                round(Int, 100 * (q.kinds[3] + q.kinds[4]) / max(tot, 1)), round(Int, 100 * q.kinds[4] / max(tot, 1)),
                fmt(q.beat; d = 2))
    end
    println("\n### Consistency\n")
    fin(v) = filter(isfinite, collect(v))
    worst(f) = (v = [f(q) for q in keys]; v[.!isfinite.(v)] .= -Inf; keys[argmax(v)])
    @printf("- f0, channel difference (median over velocities, per key): median %.3f cent, max %.3f (%s)\n",
            median(fin(q.cents_ch for q in keys)), maximum(fin(q.cents_ch for q in keys)), worst(q -> q.cents_ch).note)
    @printf("- f0, velocity IQR: median %.3f cent, max %.3f (%s)\n", median(fin(q.cents_vel_iqr for q in keys)),
            maximum(fin(q.cents_vel_iqr for q in keys)), worst(q -> q.cents_vel_iqr).note)
    @printf("- B, channel difference: median %.2f %%, max %.2f %% (%s)\n", 100median(fin(q.B_ch for q in keys)),
            100maximum(fin(q.B_ch for q in keys)), worst(q -> q.B_ch).note)
    @printf("- B, velocity IQR: median %.2f %%, max %.2f %% (%s)\n", 100median(fin(q.B_vel_iqr for q in keys)),
            100maximum(fin(q.B_vel_iqr for q in keys)), worst(q -> q.B_vel_iqr).note)
    @printf("- channels with B = 0 (fewer than 3 partials or a negative fit): %d of %d\n",
            count(r -> r.a.track.B == 0, res), length(res))
    @printf("- log10 B break: %s\n", string(curves["log10_B"].breaks))
    still = count(d -> d.kind >= 2 && d.sigma_s < 1e-3, (d for r in res for d in r.a.decays))
    @printf("- two-component fits whose slow part does not decay (σ_s < 1e-3): %d\n", still)
    kinds = sum(q.kinds for q in keys)
    @printf("- decay fits over all partials: none %d, one slope %d, two slopes %d, two + beat %d\n", kinds...)
    rms = [d.rms_db for r in res for d in r.a.decays if d.kind > 0]
    @printf("- decay fit RMS error: median %.2f dB, 90th percentile %.2f dB\n", median(rms), quantile(rms, 0.9))
    println("\n### Decay laws per key (σ = α + β f²)\n")
    println("| key | partials | α_s | β_s | rel. err slow | α_p | β_p | rel. err prompt |")
    println("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for q in keys
        @printf("| %s | %d | %s | %s | %s | %s | %s | %s |\n", q.note, q.nlaw, fmt(q.alpha_s; d = 3), fmt(q.beta_s; d = 3),
                fmt(q.err_s; d = 2), fmt(q.alpha_p; d = 3), fmt(q.beta_p; d = 3), fmt(q.err_p; d = 2))
    end
end

main(ARGS)
