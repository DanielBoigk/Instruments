"""
    Wav

Minimal RIFF/WAVE reader and writer (T-006), so the training code needs no WAV package.

Reads PCM with 8, 16, 24 or 32 bits per sample and IEEE float with 32 or 64 bits, in the
plain `fmt ` layout and in `WAVE_FORMAT_EXTENSIBLE`; unknown chunks are skipped. Samples
come back as a `Float64` matrix of size (frames, channels), scaled to [-1, 1) (PCM: divided
by 2^(bits-1); 8 bit is unsigned with offset 128).
"""
module Wav

export read_wav, write_wav

const FORMAT_PCM = 0x0001
const FORMAT_FLOAT = 0x0003
const FORMAT_EXTENSIBLE = 0xfffe

u16(b, i) = UInt16(b[i]) | UInt16(b[i+1]) << 8
u32(b, i) = UInt32(b[i]) | UInt32(b[i+1]) << 8 | UInt32(b[i+2]) << 16 | UInt32(b[i+3]) << 24

"""
    read_wav(path) -> (x::Matrix{Float64}, fs::Float64)

`x[k, c]` is frame `k` of channel `c`. Throws `ArgumentError` for anything that is not a
supported RIFF/WAVE file.
"""
read_wav(path::AbstractString) = parse_wav(read(path))

function parse_wav(b::AbstractVector{UInt8})
    length(b) >= 12 && b[1:4] == b"RIFF" && b[9:12] == b"WAVE" ||
        throw(ArgumentError("not a RIFF/WAVE file"))
    fmt = nothing
    data = nothing
    i = 13
    while i + 7 <= length(b)
        id = b[i:i+3]
        n = Int(u32(b, i + 4))
        body = i + 8
        body + n - 1 <= length(b) || (id == b"data" ? (n = length(b) - body + 1) :
                                      throw(ArgumentError("truncated chunk $(String(copy(id)))")))
        if id == b"fmt "
            n >= 16 || throw(ArgumentError("fmt chunk too short"))
            tag = u16(b, body)
            if tag == FORMAT_EXTENSIBLE
                n >= 40 || throw(ArgumentError("extensible fmt chunk too short"))
                tag = u16(b, body + 24)        # first two bytes of the sub-format GUID
            end
            fmt = (tag = tag, channels = Int(u16(b, body + 2)), fs = Float64(u32(b, body + 4)),
                   align = Int(u16(b, body + 12)), bits = Int(u16(b, body + 14)))
        elseif id == b"data"
            data = body:body+n-1
        end
        i = body + n + isodd(n)                  # chunks are padded to even length
    end
    fmt === nothing && throw(ArgumentError("no fmt chunk"))
    data === nothing && throw(ArgumentError("no data chunk"))
    (; tag, channels, bits, align) = fmt
    channels >= 1 || throw(ArgumentError("no channels"))
    bytes = bits ÷ 8
    bits % 8 == 0 && align == bytes * channels ||
        throw(ArgumentError("unsupported layout: $bits bits, block align $align"))
    nframes = length(data) ÷ align
    x = Matrix{Float64}(undef, nframes, channels)
    raw = view(b, data)
    if tag == FORMAT_PCM && bits in (8, 16, 24, 32)
        scale = 1 / 2.0^(bits - 1)
        @inbounds for k in 1:nframes, c in 1:channels
            o = (k - 1) * align + (c - 1) * bytes
            v = UInt32(0)
            for j in 1:bytes
                v |= UInt32(raw[o+j]) << (8 * (j - 1))
            end
            s = bits == 8 ? Int(v) - 128 :
                Int(v) - (v >= UInt32(1) << (bits - 1) ? (Int(1) << bits) : 0)
            x[k, c] = s * scale
        end
    elseif tag == FORMAT_FLOAT && bits in (32, 64)
        T = bits == 32 ? Float32 : Float64
        vals = reinterpret(T, raw[1:nframes*align])
        @inbounds for k in 1:nframes, c in 1:channels
            x[k, c] = ltoh(vals[(k-1)*channels+c])
        end
    else
        throw(ArgumentError("unsupported format tag $tag with $bits bits"))
    end
    return x, fmt.fs
end

"""
    write_wav(path, x, fs; bits = 24, float = false)

Write `x` (frames × channels, or a vector for mono) as PCM with `bits` = 16, 24 or 32, or
as IEEE float (`float = true`, 32 or 64 bits). PCM values are clipped to [-1, 1).
"""
function write_wav(path::AbstractString, x::AbstractVecOrMat, fs; bits = 24, float = false)
    X = x isa AbstractVector ? reshape(x, :, 1) : x
    nframes, channels = size(X)
    float ? bits in (32, 64) || throw(ArgumentError("float: 32 or 64 bits")) :
            bits in (16, 24, 32) || throw(ArgumentError("PCM: 16, 24 or 32 bits"))
    bytes = bits ÷ 8
    io = IOBuffer()
    for k in 1:nframes, c in 1:channels
        v = Float64(X[k, c])
        if float
            write(io, htol(bits == 32 ? Float32(v) : v))
        else
            m = 2.0^(bits - 1)
            s = clamp(round(Int, v * m), -Int(m), Int(m) - 1)
            u = s < 0 ? s + (Int(1) << bits) : s
            for j in 1:bytes
                write(io, UInt8((u >> (8 * (j - 1))) & 0xff))
            end
        end
    end
    data = take!(io)
    open(path, "w") do f
        write(f, b"RIFF", htol(UInt32(4 + 24 + 8 + length(data) + isodd(length(data)))), b"WAVE")
        write(f, b"fmt ", htol(UInt32(16)), htol(float ? FORMAT_FLOAT : FORMAT_PCM),
              htol(UInt16(channels)), htol(UInt32(round(Int, fs))),
              htol(UInt32(round(Int, fs) * bytes * channels)), htol(UInt16(bytes * channels)),
              htol(UInt16(bits)))
        write(f, b"data", htol(UInt32(length(data))), data)
        isodd(length(data)) && write(f, 0x00)
    end
    return path
end

end # module
