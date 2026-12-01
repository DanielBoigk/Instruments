# T-007: the modal reference piano (Piano M2). Decisions H1–H7 (maintainer, Dec 2026) on
# docs/backlog/t-007-modal-reference-piano.md.
#
#   julia --project=training -t 4 training/scripts/t007_reference_piano.jl export  # T-038 stage EB → t038_partials.csv
#   julia --project=training -t 4 training/scripts/t007_reference_piano.jl build   # tables, model directory, golden, renders
#   julia --project=training -t 4 training/scripts/t007_reference_piano.jl check   # against the recordings, leave-one-key-out
#
# `export` needs T-038's checkpoints (data/t038/env_b.csv); `build` only the committed results
# (t038_partials.csv, curves.toml, t038_curves.toml); `check` the Salamander samples.
# Output: training/results/salamander/t038_partials.csv, t007_check.csv (CC BY 4.0),
# models/piano/salamander-c5/<MODEL_VERSION>/, renders in data/t007/.

include(joinpath(@__DIR__, "t038_slow_tail.jl"))

using InstrumentsTraining: write_model, read_model
using InstrumentsTraining.ReferencePiano
using InstrumentsTraining.ReferencePiano: Curves, PianoTables, onset_s, NCOMP, FIRST_KEY
using InstrumentsTraining.Wav: write_wav
using SHA: sha256

const OUT7 = joinpath(ROOT, "data", "t007")
const PARTIALS38 = joinpath(T006, "t038_partials.csv")
const MODEL_VERSION = "2026-12-01"
const MODEL_DIR = joinpath(ROOT, "models", "piano", "salamander-c5", MODEL_VERSION)
const LAYER_VEL = [40.0, 60.5, 92.5, 124.0]        # H3: middle of each layer's MIDI range (SFZ)
const FS = 48000
const GOLDEN_SECONDS = 2.0
const LOO_KEYS = ["F#1", "D#3", "C4", "A4", "F#5"]  # leave-one-key-out (What 4)

curves() = Curves(TOML.parsefile(joinpath(T006, "curves.toml")), TOML.parsefile(joinpath(T006, "t038_curves.toml")))
layer_vel(L) = LAYER_VEL[findfirst(==(L), LAYERS)]

# ---------------------------------------------------------------------------------------
# export: stage EB's per-sample parameters, amplitudes and phases at the onset (H4)

function export_partials()
    d = load_thetas(joinpath(OUT38, "env_b.csv"))
    ks = sort(collect(keys(d)); by = k -> (note_midi(k[1]), k[2]))
    open(PARTIALS38, "w") do io
        println(io, "note,velocity,channel,n,f_hz,t_on_ms,a_p_db,sigma_p,phi_p,a_s_db,sigma_s,phi_s,a_b_db,beat_hz,phi_b")
        for (note, vel) in ks
            θ = d[(note, vel)]
            A, fb = sample_amplitudes(θ)
            t = onset_s(θ)
            for n in 1:size(A, 3), c in 1:2
                fn, σp, σs = KeyboardFit.joint_partial(θ, 2, n, n, c)
                q(z) = (20log10(abs(z)), angle(z))
                ap, φp = q(A[c, 1, n]); as, φs = q(A[c, 2, n]); ab, φb = q(A[c, 3, n])
                println(io, join((note, vel, c, n, repr(fn), repr(1000t), repr(ap), repr(σp), repr(φp), repr(as),
                                  repr(σs), repr(φs), repr(ab), repr(fb[n]), repr(φb)), ","))
            end
        end
    end
    println("wrote $(PARTIALS38): $(length(ks)) samples")
end

"The fitted samples from `t038_partials.csv`."
function load_samples38()
    rows = read_csv(PARTIALS38)
    groups = Dict{Tuple{String,Int},Vector{Dict{SubString{String},SubString{String}}}}()
    for r in rows
        push!(get!(groups, (r["note"], parse(Int, r["velocity"])), []), r)
    end
    out = SampleFit[]
    for ((note, vel), rs) in sort(collect(groups); by = g -> (note_midi(g[1][1]), g[1][2]))
        m = maximum(parse(Int, r["n"]) for r in rs)
        A = zeros(ComplexF64, 2, NCOMP, m); fb = zeros(m)
        for r in rs
            n = parse(Int, r["n"]); c = parse(Int, r["channel"])
            A[c, 1, n] = exp10(num(r, "a_p_db") / 20) * cis(num(r, "phi_p"))
            A[c, 2, n] = exp10(num(r, "a_s_db") / 20) * cis(num(r, "phi_s"))
            A[c, 3, n] = exp10(num(r, "a_b_db") / 20) * cis(num(r, "phi_b"))
            fb[n] = num(r, "beat_hz")
        end
        push!(out, SampleFit(note_midi(note), vel, A, fb))
    end
    return out
end

build_tables(samples = load_samples38(), C = curves()) = expand(samples, C; layers = LAYERS, layer_vel = LAYER_VEL, fs_ref = FS)

# ---------------------------------------------------------------------------------------
# build: tables, model directory with golden vectors (H6, H7), renders for listening

function residual_table(resid)
    println("\n### Factorisation A = E(velocity) · G(mic): residuals (dB)\n")
    println("| register | components | median abs | p90 abs | within 30 dB of the sample's peak: components, median, p90 |")
    println("| --- | --- | --- | --- | --- |")
    for (name, lo, hi) in REGISTERS
        rl = vcat([v for (k, v) in resid if lo <= k <= hi]...)
        isempty(rl) && continue
        r = abs.(first.(rl)); r30 = abs.([x for (x, l) in rl if l > -30])
        @printf("| %s | %d | %.2f | %.2f | %d, %.2f, %.2f |\n", name, length(r), quantile(r, 0.5), quantile(r, 0.9),
                length(r30), quantile(r30, 0.5), quantile(r30, 0.9))
    end
end

function golden_tensors(T)
    ev = golden_events(FS)
    y = render_events(T, ev, round(Int, GOLDEN_SECONDS * FS))
    E = Float32[getfield(e, f) for e in ev, f in (:t, :kind, :key, :vel)]
    return Dict{String,Array}("events" => E, "output" => Float32.(y)), y
end

git_commit() = strip(read(`git -C $ROOT rev-parse HEAD`, String))
file_sha(p) = bytes2hex(open(sha256, p))

function manifest(T)
    return Dict{String,Any}(
        "format" => "piano-modal",
        "format_version" => 0,
        "status" => "draft (T-007): stage-1 measured modal reference; format v1 is T-015",
        "name" => "salamander-c5",
        "model_version" => MODEL_VERSION,
        "keys" => Dict("first_midi" => FIRST_KEY, "count" => 88),
        "max_strings" => NCOMP,
        "components" => ["prompt", "slow", "slow_partner"],
        "polarisations" => 1,
        "max_partials" => size(T.freq, 3),
        "channels" => 2,
        "channel_names" => ["Salamander mic 1", "Salamander mic 2"],
        "units" => "SI",
        "reference_rate_hz" => FS,
        "excitation" => "impulse",
        "excitation_rule" => "note-on adds 10^(E/20) (real) to each mode's state; E = partial.excite_db interpolated in dB linearly in MIDI velocity between velocity.layers, held above the last, E(first) + 40 log10(vel / first) below the first",
        "output_rule" => "channel c = sum over modes of Re(out_gain[c] * z); z advanced per sample in delta form, z += (exp((-decay + 2 pi i freq) / fs) - 1) z",
        "damper" => Dict("damped_t60_s" => DAMPED_T60, "placeholder" => true,
                         "rule" => "a key with a damper that is not held, with the sustain pedal up, uses partial.damped_decay"),
        "license" => "CC-BY-4.0",
        "sources" => [Dict("name" => "Salamander Grand Piano V3", "author" => "Alexander Holm", "license" => "CC-BY-3.0",
                           "url" => "https://sfzinstruments.github.io/pianos/salamander",
                           "sha256" => "ae30854d2cb686f81dbfae3c0475173838b0053454feb28df0ec425fdc64ad1e",
                           "attribution" => "Salamander Grand Piano V3 by Alexander Holm (CC BY 3.0)")],
        "fit" => Dict("commit" => git_commit(), "tasks" => ["T-006", "T-037", "T-038", "T-007"],
                      "julia_manifest_sha256" => file_sha(joinpath(ROOT, "training", "Manifest.toml"))),
        "golden" => Dict("rate_hz" => FS, "seconds" => GOLDEN_SECONDS, "max_abs_error_rel_peak" => 1e-4,
                         "block_sizes" => [1, 64, 513],
                         "events" => "rows [sample (0-based), kind (1 note-on, 2 note-off, 3 pedal down, 4 pedal up), MIDI key, MIDI velocity]; events at a sample apply before its output",
                         "output" => "[samples, channels]"),
    )
end

function render_wav(T, name, events, seconds)
    y = render_events(T, events, round(Int, seconds * FS))
    pk = maximum(abs, y)
    write_wav(joinpath(OUT7, name), y ./ max(pk / 0.5, 1.0), FS)
    return pk
end

function listening(T)
    mkpath(OUT7)
    s(t) = round(Int, t * FS)
    on(t, k, v) = Event(s(t), ON, k, v); off(t, k) = Event(s(t), OFF, k)
    ev = vcat([[on(0.3(k - 21), k, 80.0), off(0.3(k - 21) + 0.25, k)] for k in 21:108]...)
    t = @elapsed render_wav(T, "scale.wav", ev, 0.3 * 88 + 2)
    @printf("scale (28 s): rendered in %.1f s\n", t)
    render_wav(T, "velocities_C4.wav", vcat([[on(2.5j, 60, v), off(2.5j + 2.2, 60)] for (j, v) in enumerate((20, 40, 60, 80, 100, 127))]...), 17)
    render_wav(T, "repeated_C4.wav", [on(0.15j, 60, 90.0) for j in 0:7], 4)
    chords = Event[]
    for (j, root) in enumerate((36, 48, 60, 72))
        for k in (root, root + 4, root + 7, root + 12)
            push!(chords, on(3(j - 1), k, 85.0), off(3(j - 1) + 2.5, k))
        end
    end
    render_wav(T, "chords.wav", chords, 13)
    arp = Event[Event(0, PEDAL_DOWN)]
    for (j, k) in enumerate((36, 43, 48, 52, 55, 60, 64, 67, 72, 76, 79, 84))
        push!(arp, on(0.18(j - 1), k, 70.0 + 2j), off(0.18(j - 1) + 0.15, k))
    end
    push!(arp, Event(s(5.0), PEDAL_UP))
    t = @elapsed render_wav(T, "pedalled.wav", arp, 7)
    @printf("pedalled arpeggio (7 s, 12 keys): rendered in %.1f s\n", t)
    # recording, then the reference, for a few sampled notes (v8, 6 s)
    for note in ("C2", "C4", "A4")
        x, fs48 = read_wav(joinpath(SAMPLES, "$(note)v8.wav"))
        ons = minimum(find_onset(view(x, :, c), fs48) for c in 1:2)
        rec = Float64.(x[ons:ons+6FS-1, :])
        y = render_events(T, [Event(0, ON, note_midi(note), layer_vel(8))], 6FS)
        write_wav(joinpath(OUT7, "compare_$(note)v8.wav"), vcat(rec, zeros(FS ÷ 2, 2), y), FS)
    end
    println("renders in $(OUT7)")
end

function build()
    t = @elapsed (T, resid) = build_tables()
    @printf("tables: %d keys, up to %d partials × %d components, %.1f s\n", 88, size(T.freq, 3), NCOMP, t)
    residual_table(resid)
    C = curves()
    golden, y = golden_tensors(T)
    @printf("\ngolden: %d events, %.1f s, peak %.4f\n", size(golden["events"], 1), GOLDEN_SECONDS, maximum(abs, y))
    rm(MODEL_DIR; recursive = true, force = true)
    write_model(MODEL_DIR; tensors = piano_tensors(T, C), manifest = manifest(T), golden)
    r = read_model(MODEL_DIR)
    @assert r.golden["output"] == golden["output"]
    for f in readdir(MODEL_DIR)
        @printf("  %-20s %8.0f kB\n", f, filesize(joinpath(MODEL_DIR, f)) / 1000)
    end
    println("wrote $(MODEL_DIR)")
    listening(T)
end

# ---------------------------------------------------------------------------------------
# check: the reference against the recordings and against T-038's per-sample fits (What 4)

struct CheckRow
    note::String
    key::Int
    vel::Int
    env38::NTuple{2,Float64}     # envelope RMS dB, 0.3–6 s and 6 s–end, T-038 per sample
    envref::NTuple{2,Float64}    # the same for the reference
    envloo::NTuple{2,Float64}    # the reference without this key (NaN unless a LOO key)
    stft37::Float64              # STFT loss (6 s, mean over mics): T-037 stage B
    stft38::Float64              # T-038 per sample
    stftref::Float64             # reference
    stftloo::Float64
end

envpair(P, θ) = (med(x for x in vcat(envelope_rms(P, θ; from = 0.3, to = TAIL_FROM)...)),
                 med(x for x in vcat(envelope_rms(P, θ; from = TAIL_FROM)...)))
stftmean(P, θ) = sum(channel_losses(P, θ)) / 2

function check()
    d38 = load_thetas(joinpath(OUT38, "env_b.csv"))
    d37 = load_thetas(joinpath(OUT37, "stage_b.csv"))
    C = curves()
    samples = load_samples38()
    T, _ = build_tables(samples, C)
    loo = Dict(note => first(build_tables(filter(s -> s.key != note_midi(note), samples), C)) for note in LOO_KEYS)
    ks = sort(collect(keys(d38)); by = k -> (note_midi(k[1]), k[2]))
    rows = Vector{CheckRow}(undef, length(ks))
    tables()                                       # loaded once, before the threads
    t0 = time()
    Threads.@threads :greedy for j in eachindex(ks)
        note, vel = ks[j]
        θ38 = d38[(note, vel)]
        k = note_midi(note)
        ton = onset_s(θ38)
        v = layer_vel(vel)
        m = nparts(θ38)
        ts = prepare_tail(note, vel, θ38)
        θr, _ = joint_theta(T, C, k, v, ton; m)
        e38 = envpair(ts.P, θ38); er = envpair(ts.P, θr)
        el = (NaN, NaN); sl = NaN
        s = prepare(note, vel)                     # T-037's 6 s windows
        P = s.P
        θra, _ = joint_theta(T, C, k, v, ton; m, fs = P.cfg.fs)
        if haskey(loo, note)
            θl, _ = joint_theta(loo[note], C, k, v, ton; m)
            el = envpair(ts.P, θl)
            θla, _ = joint_theta(loo[note], C, k, v, ton; m, fs = P.cfg.fs)
            sl = stftmean(P, θla)
        end
        rows[j] = CheckRow(note, k, vel, e38, er, el, stftmean(P, d37[(note, vel)]), stftmean(P, θ38), stftmean(P, θra), sl)
    end
    @printf("check: %d samples in %.0f s\n", length(rows), time() - t0)
    mkpath(OUT7)
    open(joinpath(OUT7, "t007_check.csv"), "w") do io
        println(io, "note,velocity,env_early_t038,env_tail_t038,env_early_ref,env_tail_ref,env_early_loo,env_tail_loo,stft_t037,stft_t038,stft_ref,stft_loo")
        for r in rows
            @printf(io, "%s,%d,%.3f,%.3f,%.3f,%.3f,%.3f,%.3f,%.5f,%.5f,%.5f,%.5f\n", r.note, r.vel, r.env38..., r.envref...,
                    r.envloo..., r.stft37, r.stft38, r.stftref, r.stftloo)
        end
    end
    println("\n### Per key (medians over layers): envelope RMS dB 0.3–6 s / 6 s–end, STFT loss (6 s)\n")
    println("| key | T-038 per sample | reference | STFT T-037 | STFT T-038 | STFT reference |")
    println("| --- | --- | --- | --- | --- | --- |")
    for k in sort(unique(r.key for r in rows))
        rs = filter(r -> r.key == k, rows)
        @printf("| %s | %.1f / %.1f | %.1f / %.1f | %.4f | %.4f | %.4f |\n", rs[1].note,
                med(r.env38[1] for r in rs), med(r.env38[2] for r in rs), med(r.envref[1] for r in rs),
                med(r.envref[2] for r in rs), med(r.stft37 for r in rs), med(r.stft38 for r in rs), med(r.stftref for r in rs))
    end
    println("\n### Leave one key out: the key rendered from its neighbours only\n")
    println("| key | envelope 0.3–6 s: reference / LOO | 6 s–end: reference / LOO | STFT: reference / LOO |")
    println("| --- | --- | --- | --- |")
    for note in LOO_KEYS
        rs = filter(r -> r.note == note, rows)
        @printf("| %s | %.1f / %.1f | %.1f / %.1f | %.4f / %.4f |\n", note, med(r.envref[1] for r in rs), med(r.envloo[1] for r in rs),
                med(r.envref[2] for r in rs), med(r.envloo[2] for r in rs), med(r.stftref for r in rs), med(r.stftloo for r in rs))
    end
end

function main7(args)
    mode = isempty(args) ? "build" : args[1]
    mode == "export" ? export_partials() : mode == "build" ? build() : mode == "check" ? check() :
        error("unknown mode $mode (export, build, check)")
end

if abspath(PROGRAM_FILE) == @__FILE__
    main7(ARGS)
end
