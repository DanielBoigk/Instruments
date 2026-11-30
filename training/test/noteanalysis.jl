# Tests of T-006's analysis (InstrumentsTraining.Wav, InstrumentsTraining.NoteAnalysis) on
# synthetic notes with known parameters.
using InstrumentsTraining.Wav
using InstrumentsTraining.NoteAnalysis
using Random: Xoshiro

# A note of `np` partials, each with a prompt component, a slow one `beat` Hz higher and an
# optional second slow one (`ab`) another `beat2` Hz higher; random phases, white noise at `noise` (amplitude), `pre` seconds of noise before the onset.
function synth_note(; fs = 48_000.0, dur = 4.0, f0 = 220.0, B = 4e-4, np = 12, σp = n -> 3.0 + 0.1n,
                    σs = n -> 0.4 + 0.02n, ap = n -> 0.6 / n, as = n -> 0.2 / n, beat = n -> 0.0,
                    ab = n -> 0.0, beat2 = n -> 0.0, noise = 1e-5, pre = 0.05, seed = 1)
    rng = Xoshiro(seed)
    N = round(Int, (dur + pre) * fs)
    y = noise .* randn(rng, N)
    k0 = round(Int, pre * fs)
    for n in 1:np
        fn = n * f0 * sqrt(1 + B * n^2)
        fn < 0.45fs || break
        φ1, φ2, φ3 = 2π * rand(rng), 2π * rand(rng), 2π * rand(rng)
        for k in k0+1:N
            t = (k - k0 - 1) / fs
            y[k] += ap(n) * exp(-σp(n) * t) * cos(2π * fn * t + φ1) +
                    as(n) * exp(-σs(n) * t) * cos(2π * (fn + beat(n)) * t + φ2) +
                    ab(n) * exp(-σs(n) * t) * cos(2π * (fn + beat(n) + beat2(n)) * t + φ3)
        end
    end
    return y, k0 + 1
end

@testset "NoteAnalysis" begin
    @testset "WAV round trip: PCM 16/24/32, float 32/64, mono and stereo" begin
        x = [0.5 -0.25; -1.0 0.999; 0.0 1e-4; 0.125 -0.5]
        mktempdir() do dir
            for (bits, float) in ((16, false), (24, false), (32, false), (32, true), (64, true))
                p = joinpath(dir, "a$bits$float.wav")
                write_wav(p, x, 48_000; bits, float)
                y, fs = read_wav(p)
                @test fs == 48_000
                @test size(y) == size(x)
                @test maximum(abs.(y .- x)) <= (float ? 1e-7 : 2.0^-(bits - 1))
            end
            p = joinpath(dir, "mono.wav")
            write_wav(p, x[:, 1], 44_100; bits = 16)
            y, fs = read_wav(p)
            @test size(y) == (4, 1) && fs == 44_100
        end
    end

    @testset "WAV: hand-built 24-bit extensible file with an extra chunk" begin
        le16(v) = reinterpret(UInt8, [htol(UInt16(v))])
        le32(v) = reinterpret(UInt8, [htol(UInt32(v))])
        # two stereo frames: (1, -1), (2^23 - 1, -2^23) in 24-bit two's complement
        data = UInt8[0x01, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f, 0x00, 0x00, 0x80]
        fmt = vcat(le16(0xfffe), le16(2), le32(96_000), le32(96_000 * 6), le16(6), le16(24),
                   le16(22), le16(24), le32(3), le16(1), UInt8[0x00, 0x00, 0x00, 0x00, 0x10, 0x00,
                   0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71])
        body = vcat(b"WAVE", b"fmt ", le32(length(fmt)), fmt, b"LIST", le32(3), b"abc", 0x00,
                    b"data", le32(length(data)), data)
        bytes = vcat(b"RIFF", le32(length(body)), body)
        mktempdir() do dir
            p = joinpath(dir, "ext.wav")
            write(p, bytes)
            y, fs = read_wav(p)
            @test fs == 96_000
            @test y ≈ [1 -1; 2^23-1 -2^23] ./ 2.0^23
        end
        mktempdir() do dir
            p = joinpath(dir, "bad.wav"); write(p, b"RIFX0000WAVE")
            @test_throws ArgumentError read_wav(p)
        end
    end

    @testset "note names" begin
        @test note_midi("C4") == 60
        @test note_midi("A0") == 21
        @test note_midi("C8") == 108
        @test note_midi("D#1") == 27
        @test note_midi("F#7") == 102
        @test et_frequency(69) == 440.0
        @test_throws ArgumentError note_midi("H2")
    end

    @testset "onset within a millisecond" begin
        y, k0 = synth_note(; pre = 0.123, dur = 0.5)
        @test abs(find_onset(y, 48_000.0) - k0) <= 48
    end

    @testset "f0 and B from partial tracking, guess 40 cents off" begin
        f0 = 261.63; B = 3.8e-4
        y, k0 = synth_note(; f0, B, np = 30, dur = 2.0, beat = n -> 0.3)
        tr = track_partials(y, 48_000.0, k0, f0 * exp2(40 / 1200))
        @test length(tr.n) >= 28
        # the slow components sit 0.3 Hz higher, which pulls the peaks by up to ~0.3 cents
        @test abs(cents(tr.f0, f0)) < 0.5
        @test abs(tr.B / B - 1) < 0.01
        @test maximum(abs.(tr.resid_cents)) < 1.0
        y, k0 = synth_note(; f0, B, np = 30, dur = 2.0)           # no detune: exact
        tr = track_partials(y, 48_000.0, k0, f0 * exp2(-40 / 1200))
        @test length(tr.n) >= 28
        # two components of one frequency with different decays and phases make the line
        # asymmetric: its peak moves by tenths of a cent (inherent to peak picking)
        @test abs(cents(tr.f0, f0)) < 0.5
        @test abs(tr.B / B - 1) < 0.005
    end

    @testset "missing fundamental and second partial: not derailed" begin
        f0 = 55.0; B = 9e-5
        y, k0 = synth_note(; f0, B, np = 40, dur = 2.0, noise = 1e-4,
                           ap = n -> n <= 2 ? 0.0 : 0.3 / n, as = n -> n <= 2 ? 0.0 : 0.1 / n)
        tr = track_partials(y, 48_000.0, k0, f0)
        @test length(tr.n) >= 35
        @test 1 ∉ tr.n && 2 ∉ tr.n
        @test abs(cents(tr.f0, f0)) < 0.5
        @test abs(tr.B / B - 1) < 0.02
    end

    @testset "two-slope decay, no beating" begin
        fs = 48_000.0
        y, k0 = synth_note(; np = 6, dur = 6.0, noise = 1e-6)
        tr = track_partials(y, fs, k0, 220.0)
        env = partial_envelopes(y, fs, k0, tr.f, tr.f0)
        for (i, n) in enumerate(tr.n)
            d = fit_decay(env.t, view(env.amp, :, i), env.floor[i])
            @test d.kind == 2
            @test abs(d.sigma_p / (3.0 + 0.1n) - 1) < 0.05
            @test abs(d.sigma_s / (0.4 + 0.02n) - 1) < 0.03
            @test abs(d.a_s / (0.2 / n) - 1) < 0.1
            @test d.rms_db < 0.5
        end
    end

    @testset "prompt–slow beating" begin
        fs = 48_000.0
        y, k0 = synth_note(; np = 4, dur = 8.0, noise = 1e-6, ap = n -> 0.5 / n, as = n -> 0.3 / n,
                           σp = n -> 1.5, σs = n -> 0.3, beat = n -> 0.6 + 0.1n)
        tr = track_partials(y, fs, k0, 220.0)
        env = partial_envelopes(y, fs, k0, tr.f, tr.f0)
        for (i, n) in enumerate(tr.n)
            d = fit_decay(env.t, view(env.amp, :, i), env.floor[i])
            @test d.kind == 3
            @test d.a_s < 0.1d.a_b                      # the beat is with the prompt component
            @test abs(d.beat_hz / (0.6 + 0.1n) - 1) < 0.03
            @test abs(d.sigma_s / 0.3 - 1) < 0.1
            @test abs(d.sigma_p / 1.5 - 1) < 0.15
        end
    end

    @testset "beating slow pair after a prompt decay" begin
        fs = 48_000.0
        y, k0 = synth_note(; np = 4, dur = 10.0, noise = 1e-6, ap = n -> 0.6 / n, as = n -> 0.1 / n,
                           ab = n -> 0.05 / n, σp = n -> 3.0, σs = n -> 0.25, beat2 = n -> 0.3 + 0.05n)
        tr = track_partials(y, fs, k0, 220.0)
        env = partial_envelopes(y, fs, k0, tr.f, tr.f0; hop = 0.02)
        for (i, n) in enumerate(tr.n)
            d = fit_decay(env.t, view(env.amp, :, i), env.floor[i])
            @test d.kind == 3
            @test abs(d.beat_hz / (0.3 + 0.05n) - 1) < 0.03
            @test abs(d.sigma_s / 0.25 - 1) < 0.05
            @test abs(d.sigma_p / 3.0 - 1) < 0.2     # prompt seen only in the first second; the pair can mirror
            @test abs(min(d.a_b, d.a_s) / max(d.a_b, d.a_s) - 0.5) < 0.05   # the pair is symmetric
            @test d.rms_db < 0.5
        end
    end

    @testset "one slope; noise floor respected" begin
        fs = 48_000.0
        y, k0 = synth_note(; np = 3, dur = 5.0, noise = 1e-4, ap = n -> 0.0, as = n -> 0.5,
                           σs = n -> 1.0 + n)
        tr = track_partials(y, fs, k0, 220.0)
        env = partial_envelopes(y, fs, k0, tr.f, tr.f0)
        for (i, n) in enumerate(tr.n)
            d = fit_decay(env.t, view(env.amp, :, i), env.floor[i])
            @test d.kind == 1
            @test abs(d.sigma_s / (1.0 + n) - 1) < 0.03
            @test d.t_end < 5.0                   # stopped at the floor, not at the end
        end
        @test fit_decay(env.t, fill(1e-6, length(env.t)), 1e-6).kind == 0
    end

    @testset "analyse_channel end to end" begin
        y, k0 = synth_note(; np = 10, dur = 5.0, noise = 1e-6)
        a = analyse_channel(y, 48_000.0, 220.0 * exp2(-20 / 1200); fade = 0.5)
        @test abs(a.onset - k0) <= 48
        @test abs(cents(a.track.f0, 220.0)) < 0.5
        @test length(a.decays) == length(a.track.n) == 10
        @test all(d -> d.kind == 2, a.decays)
    end

    @testset "smoothing: piecewise fit, break, decay law" begin
        k = collect(21.0:3:108)
        truth(x) = x < 45 ? -9.0 + 0.2 * ((x - 60) / 12) : -8.0 + 0.9 * ((x - 60) / 12) + 0.1 * ((x - 60) / 12)^2
        y = truth.(k) .+ 0.01 .* sin.(k)
        y[10] += 3.0                                    # one outlier
        b, _ = best_break(k, y; candidates = 30:3:90, degree = 2)
        @test b == 45
        segs = fit_piecewise(k, y; breaks = [b], degree = 2)
        @test maximum(abs(eval_piecewise(segs, x) - truth(x)) for x in 21:108) < 0.05
        f = [100.0 * n for n in 1:20]
        σ = 0.3 .+ 2e-7 .* f .^ 2
        σ[5] *= 3
        α, β, r = decay_law(f, σ)
        @test abs(α / 0.3 - 1) < 1e-4 && abs(β / 2e-7 - 1) < 1e-4 && r < 1e-4
        σ[9] = 1e-15                                    # a component that does not decay
        α, β, r = decay_law(f, σ)
        @test abs(α / 0.3 - 1) < 1e-4 && abs(β / 2e-7 - 1) < 1e-4
        α, β, _ = decay_law(f, fill(2.0, 20))
        @test abs(α / 2.0 - 1) < 1e-4 && β < 1e-10
        @test quantile([1, 2, 3, 4], 0.5) == 2.5 && median([3, 1, 2]) == 2
    end
end
