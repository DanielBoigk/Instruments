"""
    InstrumentsTraining.Datasets

Fetching the recordings the piano is fitted to (ADR-0007: they are never committed).
Every dataset is described in `training/data-sources.toml` — official URL, licence,
attribution, size and the SHA-256 of every file — and lands in the gitignored
`data/<dataset>/`. Three methods:

- `"download"`: plain files from the official URL (resumable), verified, optionally
  extracted (`extract = "tar.xz"`).
- `"zip-subset"`: selected members of one large remote zip, read with HTTP range
  requests (central directory, zip64 included, then each member's compressed bytes),
  inflated, checked against the zip's CRC-32 and the recorded SHA-256. Small companion
  files (`files`) are downloaded whole.
- `"manual"`: the source needs a browser (registration, licence form); the maintainer
  places the files under `data/<dataset>/`, the script only verifies them.

`record` prints the `[[<dataset>.files]]` / `[[<dataset>.members]]` tables (size and
SHA-256) for what is on disk, for pasting into `data-sources.toml` on a machine that
could download. The CLI is `training/scripts/download.jl`.
"""
module Datasets

using CodecXz: XzDecompressorStream
using CodecZlib: DeflateDecompressor
using Downloads: Downloads
using SHA: SHA
using Tar: Tar
using TOML: TOML
using TranscodingStreams: TranscodingStream
using Zlib_jll: libz

export load_sources, sha256_file, crc32_file, ZipEntry, zip_entries, extract_zip_entry,
    http_range_reader, http_size, file_range_reader, fetch_dataset, verify_dataset,
    record_dataset

const METHODS = ("download", "zip-subset", "manual")
const REQUIRED_KEYS = ("name", "license", "license_url", "attribution", "homepage", "method")

# ---------------------------------------------------------------------------- sources

"""
    load_sources(path) -> Dict{String,Any}

Read and validate `data-sources.toml`: every dataset has the [`REQUIRED_KEYS`](@ref), a
known `method`, and every listed file or zip member has a relative `path`, a `size` and a
64-hex `sha256` (a missing `sha256` marks a checksum still to be recorded; `size` may
then be missing too).
"""
function load_sources(path::AbstractString)
    srcs = TOML.parsefile(path)
    for (id, ds) in srcs
        ds isa Dict || error("$id: not a table")
        for k in REQUIRED_KEYS
            haskey(ds, k) || error("$id: missing key `$k`")
        end
        ds["method"] in METHODS || error("$id: unknown method `$(ds["method"])`")
        if ds["method"] == "zip-subset"
            for k in ("zip_url", "zip_size", "zip_prefix")
                haskey(ds, k) || error("$id: zip-subset needs `$k`")
            end
        end
        for kind in ("files", "members"), f in get(ds, kind, [])
            p = get(f, "path", "")
            (isempty(p) || isabspath(p) || occursin("..", p)) &&
                error("$id: bad $kind path `$p`")
            h = get(f, "sha256", "")
            (isempty(h) || occursin(r"^[0-9a-f]{64}$", h)) || error("$id: $p: bad sha256")
            isempty(h) || get(f, "size", nothing) isa Integer ||
                error("$id: $p has a sha256 but no size")
            kind == "files" && ds["method"] != "manual" && !haskey(f, "url") &&
                error("$id: $p has no url")
            ex = get(f, "extract", "")
            isempty(ex) || (ex == "tar.xz" && !isempty(get(f, "extract_to", ""))) ||
                error("$id: $p: `extract` must be \"tar.xz\" with an `extract_to` directory")
        end
    end
    return srcs
end

# ------------------------------------------------------------------------- checksums

"SHA-256 of a file as lowercase hex, read in chunks."
sha256_file(path::AbstractString) = open(io -> bytes2hex(SHA.sha256(io)), path)

"CRC-32 (zip/zlib polynomial) of a file."
function crc32_file(path::AbstractString)
    crc = UInt(0)
    buf = Vector{UInt8}(undef, 1 << 20)
    open(path) do io
        while !eof(io)
            n = readbytes!(io, buf)
            crc = ccall((:crc32, libz), Culong, (Culong, Ptr{UInt8}, Cuint), crc, buf, n)
        end
    end
    return UInt32(crc)
end

# ------------------------------------------------------------------- range readers
#
# A range reader is a function `(first, last) -> Vector{UInt8}` returning the bytes
# `first:last` (0-based, inclusive, as in an HTTP Range header).

"Range reader over a local file (tests, or a zip already on disk)."
function file_range_reader(path::AbstractString)
    return (a, b) -> open(io -> (seek(io, a); read(io, b - a + 1)), path)
end

"Range reader over HTTP(S) with `Range` requests; insists on a 206 of the right length."
function http_range_reader(url::AbstractString; retries = 4)
    return function (a, b)
        for attempt in 1:retries
            buf = IOBuffer()
            try
                r = Downloads.request(url; output = buf, throw = false,
                    headers = ["Range" => "bytes=$a-$b"])
                r isa Downloads.Response && r.status == 206 ||
                    error("range request: $(r isa Downloads.Response ? r.status : r)")
                data = take!(buf)
                length(data) == b - a + 1 || error("range request: short read")
                return data
            catch e
                attempt == retries && rethrow()
                @warn "range $a-$b of $url failed, retrying" exception = e
                sleep(2.0^attempt)
            end
        end
    end
end

"Content length of a URL from a HEAD request."
function http_size(url::AbstractString)
    r = Downloads.request(url; method = "HEAD")
    r.status == 200 || error("$url: HTTP $(r.status)")
    for (k, v) in r.headers
        lowercase(k) == "content-length" && return parse(Int, v)
    end
    error("$url: no content-length")
end

# ------------------------------------------------------------------------------ zip

"One member of a zip archive, from its central-directory record."
struct ZipEntry
    name::String
    method::UInt16          # 0 stored, 8 deflate
    crc32::UInt32
    csize::Int              # compressed size
    usize::Int              # uncompressed size
    offset::Int             # of the local file header
end

le(T, b, i) = ltoh(reinterpret(T, b[i:i+sizeof(T)-1])[1])

"""
    zip_entries(read_range, total_size) -> Vector{ZipEntry}

Parse a zip's central directory with two or three range reads: the tail (end of central
directory, zip64 locator and record), then the directory itself. Handles zip64 sizes and
offsets.
"""
function zip_entries(read_range, total_size::Integer)
    tail_len = min(total_size, 65_557 + 20 + 56)
    tail = read_range(total_size - tail_len, total_size - 1)
    i = findlast(b"PK\x05\x06", tail)
    i === nothing && error("zip: no end-of-central-directory record")
    e = first(i)
    n_entries = Int(le(UInt16, tail, e + 10))
    cd_size = Int(le(UInt32, tail, e + 12))
    cd_off = Int(le(UInt32, tail, e + 16))
    if n_entries == 0xffff || cd_size == 0xffffffff || cd_off == 0xffffffff
        loc = e - 20                                   # zip64 end-of-CD locator
        loc >= 1 && tail[loc:loc+3] == b"PK\x06\x07" || error("zip: zip64 locator missing")
        rec_off = Int(le(UInt64, tail, loc + 8))
        rec = read_range(rec_off, rec_off + 55)
        rec[1:4] == b"PK\x06\x06" || error("zip: zip64 record missing")
        n_entries = Int(le(UInt64, rec, 33))
        cd_size = Int(le(UInt64, rec, 41))
        cd_off = Int(le(UInt64, rec, 49))
    end
    cd = read_range(cd_off, cd_off + cd_size - 1)
    entries = ZipEntry[]
    p = 1
    for _ in 1:n_entries
        cd[p:p+3] == b"PK\x01\x02" || error("zip: bad central-directory record")
        method = le(UInt16, cd, p + 10)
        crc = le(UInt32, cd, p + 16)
        csize = Int(le(UInt32, cd, p + 20))
        usize = Int(le(UInt32, cd, p + 24))
        nl = Int(le(UInt16, cd, p + 28))
        el = Int(le(UInt16, cd, p + 30))
        cl = Int(le(UInt16, cd, p + 32))
        off = Int(le(UInt32, cd, p + 42))
        name = String(cd[p+46:p+45+nl])
        # zip64 extended information: only the fields that are 0xffffffff, in this order
        x = p + 46 + nl
        xend = x + el
        while x + 3 < xend
            id = le(UInt16, cd, x)
            len = Int(le(UInt16, cd, x + 2))
            if id == 0x0001
                q = x + 4
                usize == 0xffffffff && (usize = Int(le(UInt64, cd, q)); q += 8)
                csize == 0xffffffff && (csize = Int(le(UInt64, cd, q)); q += 8)
                off == 0xffffffff && (off = Int(le(UInt64, cd, q)); q += 8)
            end
            x += 4 + len
        end
        push!(entries, ZipEntry(name, method, crc, csize, usize, off))
        p += 46 + nl + el + cl
    end
    return entries
end

"""
    extract_zip_entry(read_range, entry, dest; chunk = 16 MiB)

Read one member's local header and compressed bytes (in chunks of range reads), inflate
into `dest`, and check size and CRC-32 against the central directory. Writes `dest.part`
first and renames on success.
"""
function extract_zip_entry(read_range, e::ZipEntry, dest::AbstractString; chunk = 16 << 20)
    h = read_range(e.offset, e.offset + 29)
    h[1:4] == b"PK\x03\x04" || error("zip: bad local header for $(e.name)")
    data_off = e.offset + 30 + Int(le(UInt16, h, 27)) + Int(le(UInt16, h, 29))
    e.method in (0, 8) || error("zip: $(e.name): unsupported method $(e.method)")
    mkpath(dirname(dest))
    part = dest * ".part"
    open(part, "w") do f
        out = e.method == 8 ? TranscodingStream(DeflateDecompressor(), f) : f
        pos = 0
        while pos < e.csize
            n = min(chunk, e.csize - pos)
            write(out, read_range(data_off + pos, data_off + pos + n - 1))
            pos += n
        end
        e.method == 8 && close(out)              # flushes; also closes f
    end
    filesize(part) == e.usize || error("zip: $(e.name): size $(filesize(part)) ≠ $(e.usize)")
    crc32_file(part) == e.crc32 || error("zip: $(e.name): CRC-32 mismatch")
    mv(part, dest; force = true)
    return dest
end

# ------------------------------------------------------------------------ download

"Download `url` to `dest`, resuming a `dest.part` left by an interrupted run."
function download_resumable(url::AbstractString, dest::AbstractString; size = nothing)
    mkpath(dirname(dest))
    part = dest * ".part"
    have = isfile(part) ? filesize(part) : 0
    if size !== nothing && have > size
        rm(part); have = 0
    end
    if size === nothing || have < size
        headers = have > 0 ? ["Range" => "bytes=$have-"] : Pair{String,String}[]
        @info "downloading $url" * (have > 0 ? " (resuming at $have bytes)" : "")
        r = open(io -> Downloads.request(url; output = io, headers = headers), part,
            have > 0 ? "a" : "w")
        ok = have > 0 ? r.status == 206 : r.status == 200
        if !ok                                   # drop an error page written after `have`
            open(io -> truncate(io, have), part, "r+")
            error("$url: HTTP $(r.status)" * (have > 0 ? " (resume refused)" : ""))
        end
    end
    mv(part, dest; force = true)
    return dest
end

# ------------------------------------------------------------------ verify / fetch

"""
A file is `:ok` (size and SHA-256 match), `:missing`, `:mismatch`, or `:unrecorded`
(present, but no checksum in `data-sources.toml` yet).
"""
function check_file(path, f)
    isfile(path) || return :missing
    isempty(get(f, "sha256", "")) && return :unrecorded
    filesize(path) == f["size"] || return :mismatch
    return sha256_file(path) == f["sha256"] ? :ok : :mismatch
end

listed(ds) = vcat(get(ds, "files", Any[]), get(ds, "members", Any[]))

"""
    verify_dataset(ds, dir) -> Vector{Pair{String,Symbol}}

Check every listed file and member of a dataset under `dir` (see [`check_file`](@ref)).
"""
verify_dataset(ds, dir) = [f["path"] => check_file(joinpath(dir, f["path"]), f) for f in listed(ds)]

"""
    fetch_dataset(ds, dir; read_range = nothing, download = download_resumable)

Bring `dir` to the state `ds` describes: download what is missing, extract archives,
pull zip members; then verify everything. A file that fails its checksum is an error and
is left as `<path>.bad` for inspection. `manual` datasets are only verified. The
`read_range` and `download` hooks let the tests run without the network.
"""
function fetch_dataset(ds, dir; read_range = nothing, download = download_resumable)
    method = ds["method"]
    mkpath(dir)
    if method != "manual"
        for f in get(ds, "files", Any[])
            dest = joinpath(dir, f["path"])
            check_file(dest, f) in (:ok, :unrecorded) || begin
                isfile(dest) && mv(dest, dest * ".bad"; force = true)
                download(f["url"], dest; size = get(f, "size", nothing))
            end
            must_match(dest, f)
            ex = get(f, "extract", "")
            isempty(ex) || extract(dest, joinpath(dir, f["extract_to"]), ex)
        end
    end
    if method == "zip-subset"
        todo = [m for m in ds["members"] if check_file(joinpath(dir, m["path"]), m) ∉ (:ok, :unrecorded)]
        if !isempty(todo)
            rr = read_range === nothing ? http_range_reader(ds["zip_url"]) : read_range
            index = Dict(e.name => e for e in zip_entries(rr, ds["zip_size"]))
            for m in todo
                name = ds["zip_prefix"] * m["path"]
                haskey(index, name) || error("$name: not in the remote zip")
                @info "extracting $name ($(round(index[name].csize / 2^20; digits = 1)) MiB compressed)"
                extract_zip_entry(rr, index[name], joinpath(dir, m["path"]))
            end
        end
        foreach(m -> must_match(joinpath(dir, m["path"]), m), ds["members"])
    end
    report = verify_dataset(ds, dir)
    bad = [p for (p, s) in report if s ∉ (:ok, :unrecorded)]
    isempty(bad) || error("not verified: " * join(bad, ", "))
    return report
end

function must_match(path, f)
    s = check_file(path, f)
    s == :missing && error("$path: missing")
    if s == :mismatch
        mv(path, path * ".bad"; force = true)
        error("$path: size or SHA-256 does not match data-sources.toml (kept as .bad)")
    end
    s == :unrecorded && @warn "$path: no checksum recorded yet; run `record` and commit it"
    return s
end

"Extract an archive once: skipped when the target directory exists."
function extract(archive, target, kind)
    isdir(target) && return target
    kind == "tar.xz" || error("unknown archive kind $kind")
    tmp = target * ".tmp"
    rm(tmp; force = true, recursive = true)
    @info "extracting $archive"
    open(archive) do io
        Tar.extract(XzDecompressorStream(io), tmp)
    end
    mv(tmp, target)
    return target
end

# ------------------------------------------------------------------------- record

"""
    record_dataset(io, id, ds, dir)

Print, as TOML for `data-sources.toml`, size and SHA-256 of every listed file and member
present under `dir`. For a `manual` dataset that lists nothing yet, every regular file
under `dir` is recorded (sorted), so the first verified placement can be committed.
"""
function record_dataset(io::IO, id, ds, dir)
    entries = listed(ds)
    members = get(ds, "members", Any[])
    kind = f -> any(m -> m === f, members) ? "members" : "files"
    if isempty(entries) && ds["method"] == "manual"
        paths = String[]
        for (root, _, files) in walkdir(dir), fn in files
            endswith(fn, ".part") || endswith(fn, ".bad") ||
                push!(paths, relpath(joinpath(root, fn), dir))
        end
        entries = [Dict{String,Any}("path" => p) for p in sort!(paths)]
        kind = _ -> "files"
    end
    for f in entries
        path = joinpath(dir, f["path"])
        isfile(path) || (println(io, "# missing: ", f["path"]); continue)
        g = Dict{String,Any}(k => v for (k, v) in f if k ∉ ("size", "sha256"))
        g["size"] = filesize(path)
        g["sha256"] = sha256_file(path)
        println(io, "[[", id, ".", kind(f), "]]")
        TOML.print(io, g; sorted = true)
        println(io)
    end
end

end # module
