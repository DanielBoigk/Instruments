# T-050 step 1: the attack level of all 16 Salamander velocity layers, in T-048's feature
# (harmonic bands 1–6 below 5 kHz, 10–110 ms after the onset), relative to layer v4 (the model's
# first layer, MIDI 40); and the law below the model's first layer fitted on v1–v3 (D1).
#
#   julia --project=training -t 8 training/scripts/t050_layers.jl measure   # ~1 min, needs the samples
#   julia --project=training training/scripts/t050_layers.jl fit            # reads the CSV
#
# Salamander is CC BY 4.0, so the results may go into the model (ADR-0007).

include(joinpath(@__DIR__, "t048_velocity.jl"))

using InstrumentsTraining.NoteAnalysis: find_onset, note_midi

const SAMPLES50 = joinpath(ROOT, "data", "salamander", "samples", "SalamanderGrandPianoV3_48khz24bit")
const RES50 = joinpath(ROOT, "training", "results", "salamander")
const NLAYER50 = 16
const NAMES50 = [n * string(o) for o in 0:8 for n in ("C", "D#", "F#", "A") if note_midi(n * string(o)) in KEYS48]

"MIDI velocity of each layer: the middle of its SFZ range (T-007 H3), checked equal for every key."
function layer_vel50()
    sfz = read(joinpath(SAMPLES50, "SalamanderGrandPianoV3Retuned.sfz"), String)
    vel = Dict{Int,Set{Float64}}()
    for m in eachmatch(r"v(\d+)\.wav[^\n]*?lovel=(\d+)(?:\s+hivel=(\d+))?", sfz)
        lo = parse(Int, m[2]); hi = m[3] === nothing ? 127 : parse(Int, m[3])
        push!(get!(vel, parse(Int, m[1]), Set{Float64}()), (lo + hi) / 2)
    end
    all(length(vel[v]) == 1 for v in 1:NLAYER50) || error("layer ranges differ between keys")
    v = [only(vel[l]) for l in 1:NLAYER50]
    v[end] = 124.0                       # the last layer's range is open (121–127); H3 takes 124
    return v
end

function measure50()
    F = partials48(build_tables()[1])
    rows = Vector{Vector{String}}(undef, length(NAMES50))
    @threads for j in eachindex(NAMES50)
        name = NAMES50[j]
        key = note_midi(name)
        c = bands48(F, key); hw = hw48(c[1])
        out = String[]
        for l in 1:NLAYER50
            x, fs = read_wav(joinpath(SAMPLES50, "48khz24bit", "$(name)v$l.wav"))
            t = (find_onset(vec(sum(x; dims = 2)), fs) - 1) / fs
            P = sum(band_power(view(x, :, ch), fs, (t .+ POST48)..., c, hw) for ch in axes(x, 2)) ./ size(x, 2)
            push!(out, join((name, key, l, repr(10log10(sum(P)))), ","))
        end
        rows[j] = out
    end
    mkpath(RES50)
    open(joinpath(RES50, "t050_layers.csv"), "w") do io
        println(io, "note,key,layer,level_db")
        foreach(r -> foreach(l -> println(io, l), r), rows)
    end
    println("wrote t050_layers.csv ($(length(NAMES50)) keys × $NLAYER50 layers)")
end

"Levels relative to layer `ref`, as key → vector over layers."
function read_layers50(; ref = 4)
    L = Dict{Int,Vector{Float64}}()
    for r in csv48(joinpath(RES50, "t050_layers.csv"))
        v = get!(L, parse(Int, r.key), fill(NaN, NLAYER50))
        v[parse(Int, r.layer)] = parse(Float64, r.level_db)
    end
    return Dict(k => v .- v[ref] for (k, v) in L)
end

function fit50()
    lv = layer_vel50()
    L = read_layers50()
    ks = sort(collect(keys(L)))
    bad = [k for k in ks if any(isnan, L[k])]
    isempty(bad) || error("layers missing in t050_layers.csv for keys $(bad): rerun `measure`")
    soft = 1:3
    vel = [lv[l] for k in ks for l in soft]
    rel = [L[k][l] for k in ks for l in soft]
    f = fit_below_first(vel, rel, lv[4])
    println("### T-050: layer levels relative to v4 (dB), harmonic bands 1–6 below 5 kHz, 10–110 ms\n")
    println("| key | " * join(["v$l ($(lv[l]))" for l in 1:NLAYER50], " | ") * " |")
    println("|" * " --- |"^(NLAYER50 + 1))
    for k in ks
        println("| $(k) | " * join(fmt48.(L[k]; d = 1), " | ") * " |")
    end
    mean_l = [sum(L[k][l] for k in ks) / length(ks) for l in 1:NLAYER50]
    println("| mean | " * join(fmt48.(mean_l; d = 1), " | ") * " |")
    model_dec(v) = 40.0 * log10(v / lv[4])
    println("\nBelow v4 ($(length(ks)) keys, layers v1–v3):")
    println("- guess 40 dB/decade: model at v1–v3 = ", join(fmt48.(model_dec.(lv[soft]); d = 1), ", "),
            " dB; RMS ", fmt48(sqrt(sum(abs2, rel .- model_dec.(vel)) / length(rel))))
    println("- (a) fitted per decade: $(fmt48(f.per_decade)) dB/decade, RMS $(fmt48(f.rms_decade)) dB")
    println("- (b) fitted per velocity: $(fmt48(f.per_velocity; d = 3)) dB per MIDI step, RMS $(fmt48(f.rms_velocity)) dB")
    open(joinpath(RES50, "t050_below_first.toml"), "w") do io
        println(io, "# T-050 (D1): the law below the model's first layer, fitted on Salamander v1–v3 (CC BY 4.0)")
        println(io, "below_first_layer_db_per_velocity = $(repr(round(f.per_velocity; digits = 4)))")
        println(io, "rms_db = $(repr(round(f.rms_velocity; digits = 3)))")
        println(io, "db_per_decade_alternative = $(repr(round(f.per_decade; digits = 2)))")
        println(io, "rms_db_per_decade_alternative = $(repr(round(f.rms_decade; digits = 3)))")
        println(io, "keys = $(length(ks))")
    end
    println("\nwrote t050_below_first.toml")
end

function main50(args)
    isempty(args) && (println(stderr, "usage: t050_layers.jl measure | fit"); exit(2))
    args[1] == "measure" ? measure50() : args[1] == "fit" ? fit50() : (println(stderr, "unknown mode $(args[1])"); exit(2))
end

if abspath(PROGRAM_FILE) == @__FILE__
    main50(ARGS)
end
