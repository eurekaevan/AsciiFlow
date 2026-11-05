# Video codecs and color processing

The [versioned production support contract](production-support.md) separates
measured qualification, architectural representability, unsupported behavior
and absent probe evidence. Its [corpus runner](compatibility-corpus.md) checks
complete scenarios; independent dimension rows are not a Cartesian-product
support promise. The qualified support record enables no additional codec path.

The [real-media qualification record](media-compatibility-results.md)
extends qualification only to exact source/request tuples, not arbitrary
containers or profiles. Ordinary, fast-start and fragmented MP4 cases exercise
real demux/mux with strict AAC packet/timestamp/language/default checks.
Matroska and MOV remain unqualified where the unchanged strict audio oracle
finds language/disposition or duration differences. FLAC is actually MP4-copy
eligible on this FFmpeg build, but its tested container metadata is unqualified;
Speex is explicitly copy-ineligible. No audio codec is transcoded.
Audio track display titles are copied using the muxer's semantic title/name
mapping and checked separately from the unchanged strict packet/audio oracle.

Native odd 4:2:0 dimensions, non-square SAR and non-identity display matrices
reject rather than silently pad, stretch or rotate. Midstream coded geometry,
native pixel format and color semantic changes fail before an incompatible
cached processing path is used. A benign same-geometry SPS level update drains
all frames, but timestamp-less elementary-stream timing remains unqualified.
Strict 10-bit missing primaries/transfer/matrix and SDR plus HDR static side
data fail closed. PQ outputs retain PQ/BT.2020 limited signal and deliberately
do not clone or recompute source mastering/CLL metadata. Subtitle streams,
video titles and container attachments are deliberately omitted, not preserved.

Retained software input qualification covers H.264 8-bit 4:2:0, HEVC Main
8-bit 4:2:0, and AV1 Main 8-bit 4:2:0. Additional software SDR regressions cover
MPEG-4 Part 2/MP3 AVI, VP8/Vorbis WebM and VP9/Opus WebM; their exact
[fixture and timing contract](../tests/fixtures/containers/README.md) does not
qualify other profiles, colors or hardware routes. Codec identity comes from
probing; no input-codec flag is needed. The output extension selects MP4 (`.mp4`)
or Matroska (`.mkv`);
both default to H.264 8-bit. Output container selection does not change the
video decode/render/re-encode pipeline. The GUI suggests MP4 by default.
Matroska output regression coverage is separate from the retained MP4 hardware
and HDR qualification; selecting `.mkv` does not qualify those combinations.
`--output-codec hevc` selects HEVC Main 8-bit 4:2:0 through VAAPI, and `--output-codec av1` selects AV1
Profile0 (Main) 8-bit 4:2:0 through VAAPI. Output codec and `--encode` backend
are independent. Software HEVC/AV1 encoding is explicitly unsupported, and
an unavailable AV1 encoder never changes the requested output codec.
`--output-codec hevc --output-bit-depth 10` explicitly selects HEVC Main10,
P010LE, 10-bit 4:2:0, BT.709 SDR VAAPI/MP4 output. The depth default is 8;
`--output-codec hevc` alone continues to select HEVC Main/NV12.
`--output-codec av1 --output-bit-depth 10` selects AV1 Profile0/Main,
P010LE, 10-bit 4:2:0 BT.709 SDR VAAPI/MP4 output. AV1 Profile0 is the
native profile for both 8- and 10-bit 4:2:0; bit depth is separate. H.264/10
remains unsupported. Ten-bit input with default 8-bit output is
rejected before staging: there is no implicit P010→NV12 conversion. Eight-bit
input to Main10 is likewise outside the production contract.
`--decode software|vaapi|auto` applies to the detected codec. Explicit VAAPI
never substitutes a software decoder.

The common FFmpeg decoder handles the admitted codecs, including display-order PTS,
delayed frames and EOF drain. Software selection uses codec-ID discovery; VAAPI
selection enumerates matching decoders and their hardware configurations (the
default AV1 software decoder need not support VAAPI). Every decoded frame is
checked for the supported processing format before conversion/import. Hardware
frames must actually be VAAPI with a hardware frames context. Internal software
decode qualification now accepts HEVC Main10 and AV1 Main 10-bit 4:2:0 with
explicit BT.709 SDR tags and yields P010LE; the production CLI accepts those
inputs only when HEVC Main10 or AV1 10-bit output is explicitly selected. Unsupported chroma,
HLG and BT.2020 SDR fail rather than convert silently. Canonical PQ has a
separate qualified full-hardware preservation plan,
never software production decode or implicit SDR conversion. Intel P010 VAAPI/DRM
interop is qualified internally on the observed Intel Arc host; see
[P010 processing and qualification](p010.md).

Capabilities retain Supported/Unsupported/NotProbed states. Native probing checks
FFmpeg configuration and driver profile + VLD for H.264, HEVC Main and AV1
Profile0 input, and matching EncSlice profiles for all three hardware output
codecs. HEVC Main10 encode is a separate fact: Main10/EncSlice, a 10-bit render
target, FFmpeg `hevc_vaapi` opening with a P010 frames context, and path-specific
host-upload/output-import checks.
AV1 10-bit is a distinct fact from AV1 Main8: AV1 Profile0/EncSlice and
10-bit render-target support must accompany FFmpeg `av1_vaapi` plus a P010
frames context and the actual encoder-owned import qualification. Native
probing dynamically loads system libva using the existing libloading stack;
software-only use does not require libva development headers. The selected stream
is additionally decoded and mapped: static profile support is not proof that an
arbitrary stream's surface can be imported. The actual DRM descriptor, modifier
and Vulkan external-memory check remain authoritative. Logical sw_format only
validates depth/chroma and never substitutes for the descriptor.

For SDR, input interop and initialization replan are scoped by codec/stream. Auto still
prefers software decode when input interop is unavailable, rather than automatic
VAAPI hwdownload. At most one initialization replan is allowed; runtime errors
remain terminal. Output replan facts are codec/profile/format-scoped: failure to
import a HEVC or AV1 10-bit P010 surface can replan to staged P010 without
disabling the other codec or either 8-bit fact.
FFmpeg manages
decoder and encoder reference surfaces; no new fixed DPB pool was added.

## Validation status

Software fixtures/tests and hardware opt-in tests are provided. Intel Arc Meteor
Lake qualification passed on 2026-09-16: byte-exact decode/import/ASCII parity,
FreeType plus AAC full conversion, and 3000-frame full-interop reuse per new
codec with zero validation errors and FD counts returning to baseline. This is
not a blanket guarantee for other devices, profiles or AV1 film grain. See
the [support contract](production-support.md) for the qualified scope.

Run regular tests with `cargo test --workspace`. On a qualified Intel host:

```bash
ASCIIFLOW_VULKAN_VALIDATION=1 cargo test -p asciiflow-interop --test hardware hevc_av1 -- --ignored --nocapture
cargo test -p asciiflow-media --test codec_decode hevc_av1_software_and_vaapi -- --ignored
```

Fixtures are synthetic, small and checked in with fixed generator version,
commands and SHA-256 under `tests/fixtures/codecs`. Normal tests need decoders,
not HEVC/AV1 encoders. AV1 baseline has no film grain; HEVC exercises B-frame
reordering. Film-grain equivalence is not claimed.

HEVC Main output is qualified via VAAPI only.
AV1 output is Profile0, NV12, 8-bit 4:2:0 and VAAPI-only. HEVC Main10
qualification is recorded in the retained hardware evidence.
AV1 Profile0/Main 10-bit P010 VAAPI output is qualified on the recorded Intel
stack. Both 10-bit outputs require
explicit `--output-bit-depth 10` and qualified VAAPI hardware; their codecs
remain independent of the 10-bit HEVC/AV1 input codec. There is no software
HEVC/AV1 encoder, generalized tone mapping, 4:2:2/4:4:4 output,
quality/preset/bitrate UI, AV1 tuning, or new GPU vendor/platform support.

## Color processing is separate from codec capability

The SDR pixel contract is **BT.709 limited-range SDR** for
both NV12 and P010. Color resolution classifies PQ and HLG by transfer function,
independent of codec or bit depth. The SDR assessment rejects them; the
PQ-preservation planner
separately admits resolved BT.2020 NCL/PQ/limited/left P010 only for an actually
probed Vulkan PQ + VAAPI decode/encode + both P010 DMA-BUF path, with explicit
HEVC/AV1 ten-bit output. Its qualified scope is recorded in the support contract.
For preservation, CPU, software decode/encode, staging, eight-bit output and
unavailable facts fail, even under `auto`; no HDR initialization fallback is permitted.
BT.2020 with an SDR transfer remains SDR, not HDR; wide-gamut SDR is rejected
because SDR-transfer BT.2020/P3 pixel math is not implemented. Unknown and conflicting
metadata also fail closed on the strict 10-bit path. Missing 8-bit fields keep
the documented legacy BT.709/limited default. Full-range SDR is detected but
currently rejected: the ASCII renderer emits limited-range code values.
Static mastering/CLL data is parsed but neither creates HDR classification nor
enables HDR output by itself. Source mastering-display/CLL is never propagated
or recomputed for ASCII output; PQ preserve is not HDR10 mastering validation.
Details and the hardware-validation gates are in
[color-semantics.md](color-semantics.md) and the [support contract](production-support.md).

[HDR-to-SDR conversion](hdr-to-sdr-validation.md) is **QUALIFIED** on the recorded
Intel scope. Default dynamic-range policy is `preserve`; explicit `sdr` admits
the same resolved PQ P010 input through actual VAAPI decode, Vulkan input
interop, unchanged HDR ASCII/Method A/BT.709 limiter, sealed SDR pack, output
interop and VAAPI encode. H.2648/HEVC8/AV18 use NV12; HEVC10/AV110 use P010 and
remain BT.709 limited SDR, not HDR by virtue of depth. H.26410 rejects.
The fixed domain is actual source 0–1000 nit, checked before averaging and glyph
coverage; mastering metadata cannot authorize a higher peak. CPU/software/
staged fallback, HLG, full range and unknown/wide SDR remain unsupported.
Existing SDR with `sdr` is a no-op; omitting the flag never chooses tone mapping.
Legacy 8-bit BT.601/170M limited-range SDR can still enter through software
decode, where libswscale normalizes it to BT.709 NV12; VAAPI direct decode is
not a legal candidate for that conversion.
