# AsciiFlow architecture

AsciiFlow is a Rust video processor with a permanent CPU reference backend,
a Vulkan 1.3 compute backend, optional Linux VAAPI media, and qualified Intel
DMA-BUF bridges in both pixel directions. Input interop avoids decode-side
Host copies; output interop fills encoder-owned VAAPI surfaces from Vulkan.
Windows uses hardware-only Media Foundation H.264 encoding of host NV12 frames,
with software decoding and CPU or Vulkan processing. Linux VAAPI/DRM interop
remains platform-specific; see [release profiles](releases.md) for Windows limits.
The default output is 8-bit H.264. The former C# implementation is outside the
active tree; its distinct features are tracked in
[legacy-feature-parity.md](legacy-feature-parity.md).

This document describes the current mechanisms and constraints. Release
identity uses date tags; support claims remain scoped to the reviewed hardware,
libraries and artifacts in the [support contract](production-support.md) and
[qualified-stack registry](../tests/portability/qualified-stacks.json).
Runtime probe facts apply to the current input/device and do not independently
qualify a new stack. Native loaded-library evidence is captured during
initialization with loader diagnostics and a scoped child environment;
isolated toolchains do not replace host installations. Portability qualification
and reliability qualification are separate claims.

## Color and media admission

Native decoded dimensions, pixel format, SAR and display matrices are admitted
before cached scaler or interop use. Independent stream codec parameters retain
first-frame color conflict evidence. Static HDR metadata with SDR transfer is
conflicting input. Corrupt compressed audio fails before mux enqueue.
Passthrough preserves display labels across container title/name spellings,
language and disposition; payload and timestamps are not transcoded or
regenerated. See [structured diagnostics and corpus runner](compatibility-corpus.md)
and [real-media compatibility results](media-compatibility-results.md).

```text
codec parameters / decoded AVFrame metadata
  -> portable raw stream and frame color facts
  -> resolved semantics + provenance + dynamic-range class
  -> color support decision
  -> pipeline planner
  -> NV12/P010 pixel pipeline
  -> canonical output metadata for the selected processing mode
```

See [color semantics](color-semantics.md). Video-only output starts at zero and
uses sequential CFR encoder frame indices, one per decoded input frame.
With copied audio, source video must remain on its original CFR grid; mux
restores the video origin and preserves compressed audio timestamps.
Video-only VFR is retimed, and VFR/discontinuous audio-copy input rejects.
Display-transform, subtitle-transcode and audio-transcode paths are unsupported.

## HDR preservation and SDR conversion

`HdrPqPreserve` requires actual PQ compute, decoded-stream and encoder-owned
P010 import probes. The planner must select Vulkan, VAAPI decode/encode and
both interop directions. CPU, software media and staged HDR paths are
unqualified. Default eight-bit output fails for PQ; explicit HEVC/AV1 ten-bit
output is mandatory. The encoder descriptor comes from the plan and assigns
BT.2020/PQ/NCL/limited fields before codec opening and on every frame; source
mastering/CLL side data is removed. HDR initialization failure does not replan,
even under `auto`, and runtime failures remain terminal. Native P010 geometry
and effective color/static metadata changes fail rather than crop or relabel.

```text
PQ processing:
limited BT.2020/PQ P010 -> BT.2020 NCL -> per-channel PQ EOTF
  -> absolute linear RGB -> linear cell average / R8 coverage blend
  -> inverse PQ -> BT.2020 NCL -> limited P010
production preserve: VAAPI P010 -> Vulkan PQ -> encoder-owned P010 -> VAAPI Main10
production unsupported: HLG, wide-gamut SDR, full/unknown/conflicting color,
                       software/staged HDR, implicit HDR/SDR or depth conversion
```

Independent CPU f64 and feature-gated Vulkan f32 references verify
[HDR PQ pixel semantics](hdr-pq-semantics.md). The Vulkan reference reuses packed
P010 device buffers, DMA-BUF transfers and bounded slot ownership. Its diagnostic
decoder bypasses only `UnsupportedHdrPq`, never conflicting or unknown metadata,
and still enforces codec/depth/layout/siting stability. Diagnostic VAAPI surfaces
retain PQ descriptor tags but are not HDR encoders.

Explicit `--output-dynamic-range sdr` selects `HdrPqToSdrBt709`: actual VAAPI
P010 input -> resident Vulkan HDR ASCII/Method A/BT.709 limiting -> NV12/P010
pack -> encoder-owned output interop -> VAAPI SDR encode/mux.
Per-source-pixel domain rejection precedes averaging/coverage. This path uses
no full RGB/pixel host readback, software fallback or source HDR metadata clone.
Its hardware scope is recorded in [HDR-to-SDR validation](hdr-to-sdr-validation.md).
Default `preserve` retains the PQ-preserve behavior.

The [tone mapper](tone-mapping.md) consumes post-blend linear BT.2020 RGB in
absolute nits. Fixed 1000→100 Method A produces a raw f64 SDR BT.2020 intermediate;
it cannot feed back into glyph selection and has no metadata/temporal
adaptation. Input above 1000 nits rejects qualification. Negative or above-one
output excursions remain observable at this intermediate boundary.

[Gamut conversion](gamut-mapping.md) uses primary conversion plus explicit
target-volume limiting; the previously proposed Annex5 method is rejected.
`core::sdr_target_volume` separates nonlinear input, display-linear BT.2020,
XYZ, unbounded/bounded BT.709 and nonlinear BT.709 types. Display power is
extended as sign(v)|v|^2.4 (zero maps to +0). Precise D65-derived matrices
preserve unbounded results before each target-linear component is clipped to
[0,1], where 1=100 cd/m². The inverse power 1/2.4 represents the display signal,
not BT.709's camera OETF. `cpu::target_volume` consumes the tone-mapper result
immutably after HDR ASCII rendering. There is no source preclip, CAT (both
primaries use D65) or Y restoration. Preclip XYZ/Y is preserved within f64
error; limiting can change Y/hue and is many-to-one. This is a measured project
policy, not an optimality or luminance-preservation claim.

The Vulkan f32 path uses common-scale/compensated arithmetic under the
[N3 precision contract](numerical-qualification.md), with full-frame parity,
dual-codec stress/resource and performance evidence. That contract separates
reference-space error, full-scale RGB diagnostics and hypothetical limited
8/10-bit BT.709 YUV codes. These projections are distinct from the packed-code
oracle and do not choose the production format. The qualification-only surface
consumer packs nonlinear BT.709 RGB into limited NV12/P010 without native
metadata assignment or encoding. Production integration supplies those missing
encoder/mux responsibilities. CPU references remain qualification-only;
`hdr-to-sdr-fp64-experiment` modules and explicit experimental devices also
remain qualification-only. Ordinary contexts never request shaderFloat64.
Historical failed precision checks remain failed diagnostics rather than
being reclassified by the current contract.

## Reliability and measurement

Worker unwind publishes root failure/cancellation before ordered joins. Owned
worker objects are destroyed inside the guard lifetime; native decoder/encoder
contexts outlive interop teardown. Mux panic is latched before channel
disconnect. The [reliability contract](reliability-testing.md) specifies bounded
queues, single mux ownership, no runtime fallback and same-directory atomic
output commit. Recorded single-job and long-run workloads are qualified;
the audio-enabled Path C residual is classified as bounded allocator retention.
Persistent multi-job memory remains unqualified.

Opt-in `reliability-measurement` provides process-scoped ownership observations
and is compiled out of default builds. Tokens release only after native
release; abandoned resources stay active. Buffer bindings/imports/AVFrame
references are not a driver-memory or surface-pool census. Queue capacity is
a hard bound, sampled depth is an observation, and 64 packets/8 MiB triggers
mux flushing rather than limiting total mux memory. Reports cannot alias
media/diagnostic paths; diagnostic failures never remove committed output or
mask a primary media/cancellation failure.

## Workspace and dependency direction

```text
apps/asciiflow-cli
  ├── crates/asciiflow-core
  ├── crates/asciiflow-media ──> asciiflow-core
  ├── crates/asciiflow-cpu    ──> asciiflow-core + asciiflow-font
  ├── crates/asciiflow-vulkan ──> asciiflow-core + asciiflow-font + ash
  └── crates/asciiflow-interop ─> media + vulkan + core
```

`asciiflow-core` owns configuration, frame metadata/storage, backend and media
traits, the bounded pipeline, planning, metrics, and shared errors. It has no
FFmpeg, font, graphics, or platform dependency. The CLI is the composition
root; keeping implementation crates as siblings avoids a dependency cycle and
is the concrete form of the intended Core/Media/backend boundary.

`asciiflow-media` owns ordinary FFmpeg decode/encode. `asciiflow-interop` is
the only crate that relates its opaque retained VAAPI frame to FFmpeg DRM PRIME
and Vulkan external memory. `asciiflow-cpu`
implements the permanent CPU reference backend. `asciiflow-font` owns the R8
glyph atlas independently of either video backend. `asciiflow-vulkan` contains
all Vulkan types and calls; Core does not depend on `ash` or `gpu-allocator`.

## Native and unsafe boundary

Core defines portable HEVC/AV1 codec and Main-profile identities. Native codec
discovery, actual decoded format validation and libva profile/VLD probing stay
in media. Decode capability and stream input-interop qualification are keyed
by codec; initialization replan changes only the failing codec's fact. The DRM
importer is codec-independent. Portable output requirements are separate from
the encoder backend. HEVC Main and AV1 Profile0
VAAPI encoder-owned surfaces are qualified through the same output interop as
H.264 on Intel Arc Meteor Lake. Device-specific support and evidence are linked
from [production support](production-support.md).

The output selection boundary is:

```text
OutputVideoRequirements (codec/profile/bit depth/pixel format/color/geometry/rate)
  -> codec-specific software/VAAPI capability and policy
  -> codec-specific encoder configuration (H.264 software/VAAPI, HEVC or AV1 VAAPI)
  -> generic VAAPI hardware-frame lifecycle when selected
  -> generic encoder-owned Vulkan/VAAPI output interop when selected
  -> H.264 / HEVC Main / HEVC Main10 / AV1 Profile0 Main 8/10-bit encoder
  -> MP4 mux
```

Core contains portable identities only. FFmpeg codec IDs, named encoder lookup,
VAProfileHEVCMain, VAProfileHEVCMain10 and VAProfileAV1Profile0 EncSlice qualification, CQP options
and AVHWFramesContext stay
in media. The interop crate receives an encoder-owned NV12 or P010 frames context;
it contains no H.264/HEVC/AV1 branch. See the codec qualification boundaries in
[production support](production-support.md) and [testing](testing.md).

Font setup is initialization-only: `Font specification -> FreeType -> GlyphAtlas`.
The CLI builds one owned atlas before staging/mux initialization and passes
identical pixels to CPU/Vulkan. FreeType objects never enter core, frames or
workers; atlas data has no native types. Vulkan forks preserve atlas identity
and initialize their own static upload and coordinate LUT. Font validity is
render configuration, not a hardware capability or a replan opportunity.
See [fonts](fonts.md).

The media crate uses the raw `ffmpeg-sys-next` binding and wraps it in internal
RAII types for `AVFrame`, `AVPacket`, decoder/format/scaler state, and
encoder/muxer state. FFmpeg `unsafe` is confined to
`crates/asciiflow-media/src/ffmpeg` plus the narrowly scoped DRM PRIME bridge,
and Vulkan `unsafe` to `crates/asciiflow-vulkan`. A documented unsafe pointer
borrow exists solely for the sibling interop crate; no native pointer or Linux
graphics type enters Core or the CLI.

The binding is generated from the FFmpeg headers selected by `pkg-config`, or
from `FFMPEG_DIR/include` when `FFMPEG_DIR` points at a fixed installation. The
matching libraries are linked dynamically. For a reproducible Fedora x86_64
build, `third_party/ffmpeg/version.toml` pins the upstream archive, checksum,
and configure flags, while `third_party/ffmpeg/scripts` fetches and builds into
an ignored local installation. At runtime its `lib` directory must be visible
to the dynamic loader.

The pinned build enables `libx264` and therefore GPL components. This changes
distribution obligations even though AsciiFlow's own source remains MIT.

## Frame model and ownership

`FrameDesc` describes even-sized NV12 or P010LE 4:2:0 video, portable color
metadata, and the `Host` memory domain. `HostFrame` owns tightly packed bytes:
NV12 uses one byte per sample, while P010LE uses little-endian 16-bit words
with 10 signal bits in bits 15..6. `VideoFrame` owns a `HostFrame`; byte slices
are borrowed and the backing allocation cannot be shared mutably. A frame moves
through the traits:

```text
FrameSource -> bounded channel -> AsciiBackend -> bounded channel -> FrameSink
```

There is no `Arc<Mutex<VideoFrame>>`. Once a stage sends a frame, that stage no
longer owns it. The Core memory-domain enum intentionally contains only `Host`.
The planner's `FrameDomain` is a separate, non-owning vocabulary for describing
hardware transitions; it does not make native hardware frames part of the Core
storage contract.

Compressed audio never becomes a Core frame. Core contains only portable audio
stream facts, policy, plan, and counters. The media crate retains native codec
parameters, moves reference-counted `AVPacket` ownership out of the demux
scratch packet, and sends selected packets through a bounded queue to the mux
owner. Selected audio uses an independent demux reader of the same immutable
local input; video decoding cannot be blocked by audio waiting for a video head.
Explicit Host downloads/uploads stay within `asciiflow-media`. Input interop
uses a specialized Media/Interop pipeline carrying `VaapiDecodedFrame` outside Core, then returns
the processed result through the selected Host NV12 or P010LE contract. The
qualified 10-bit decoder and interop paths preserve P010LE through processing.

## CPU data flow

The decoder converts decoded software frames directly to host NV12 with
libswscale, normalizing color metadata to BT.709 limited range. The mapper
reduces the Y plane per ASCII cell, applies smoothstep contrast, and selects a
glyph index. It aggregates interleaved UV samples separately for colored
glyphs. The intermediate `CellGrid` contains compact `AsciiCell` values rather
than strings.

The font crate creates an owned R8 atlas during initialization: built-in 8x8 by
default, or cell-sized FreeType tiles for a selected scalable font file/face.
Proportional faces use individual horizontal centering in a fixed grid, with
one size and baseline; monospaced faces retain the common horizontal origin.
The renderer composites that atlas directly into a new NV12 frame.
It does not create RGB24 frames and does not rasterize glyphs per video frame.
The CPU backend is the permanent correctness/reference backend, not temporary
legacy code. FreeType is never called in the per-frame renderer.

SDR cells use floor-defined pixel intervals, and rendering scales glyph coverage
within each actual cell interval. The CPU renderer, NV12 Vulkan variants and
P010 coordinate LUT use the same boundaries even for non-divisible dimensions.
See [P010 and SDR rendering semantics](p010.md#cpu-and-vulkan-semantics).

## Capability, policy, plan, and execution

Planning keeps four concepts separate:

* `CapabilitySnapshot` records facts observed from FFmpeg, VAAPI, Media Foundation, Vulkan, and
  DRM PRIME. Each fact is `Supported`, `Unsupported(reason)`, or
  `NotProbed(reason)`; native handles and pointers never enter Core.
* `PipelinePolicy` records user intent. `auto`, `software`, `hardware`,
  `cpu`, `vulkan`, and interop `auto|off|on` are policy values, not capability
  claims.
  Windows `--encode mf` requires the actual hardware-only encoder probe to pass;
  automatic planning also considers this route. MF initialization, encoding and
  destruction stay on the pipeline caller's thread to balance COM ownership,
  while decoding and processing retain their bounded worker queues.
* `PipelinePlan` is the selected, printable sequence of logical nodes and
  frame domains. It includes transfer nodes, pixel-path classification,
  preference cost, and human-readable reasons.
* The CLI composition root is the execution factory. Only after a plan is
  selected does it construct concrete FFmpeg, Vulkan, CPU, and interop
  resources. The planner itself creates no native resources.

`AudioPolicy` and `AudioPlan` are deliberately parallel to, not embedded in,
the video candidate graph. The `.mp4` or `.mkv` destination selects the output
container, and audio compatibility is queried from that FFmpeg muxer. Therefore choosing, rejecting, or disabling audio cannot change the
selected `PixelPath`, decoder, processor, interop mode, or encoder.

The normal startup flow is:

```text
probe input requirements and runtime capabilities once
  -> validate policy
  -> enumerate finite candidates
  -> retain rejection reasons
  -> stable preference score and tie-break
  -> select PipelinePlan
  -> build concrete execution resources
  -> run the bounded pipeline and commit the output
```

The current logical nodes are `SoftwareDecode`, `VaapiDecode`,
`HardwareDownload`, `InputHardwareInterop`, `CpuAscii`, `VulkanAscii`,
`HostReadback`, `HardwareUpload`, `OutputHardwareInterop`,
`SoftwareEncode`, and `VaapiEncode`. The portable frame domains are
`HostNv12`, `HardwareNv12`, and `VulkanNv12Buffer`; native `VASurfaceID`,
`VkImage`, and DMA-BUF handles remain implementation details.

The default automatic preference is evidence-based and qualitative rather
than a machine-learning model or portable millisecond table:

1. Full VAAPI decode → input interop → Vulkan → output interop → VAAPI encode.
2. Input interop → Vulkan → Host → VAAPI encode when output interop is absent.
3. Input interop → Vulkan → software encode when VAAPI encode is absent.
4. Software decode → Vulkan → output interop → VAAPI encode when only output
   interop is available.
5. Software decode → Vulkan → software encode.
6. Software decode → CPU → software or VAAPI encode, when Vulkan is unavailable
   or not eligible for automatic use.

Automatic planning does not choose staged VAAPI decode plus `hwdownload` merely
because a VAAPI device exists. That path remains available for an explicit
`--decode vaapi` request. CPU Vulkan implementations such as llvmpipe/lavapipe
are excluded from automatic processing, although explicit diagnostic use may
be enabled through the existing Vulkan test hook.

Every capability-ineligible candidate that matches the current policy retains
its reason, for example an unavailable H.264
profile, an unsupported 10-bit input, an unqualified DRM modifier, or a Vulkan
device that is not eligible for automatic processing. This makes
`--explain-plan` diagnostic rather than a second, divergent planner.

Explicit policy is strict: an explicitly requested unavailable decoder,
encoder, backend, or interop direction is an error. Only `auto` may select a
different legal candidate. Contradictions such as software encode with output
interop, software decode with input interop, or CPU processing with hardware
interop fail during centralized policy validation.

Capability probing is per process invocation, not a persistent hardware cache.
The input probe opens the media once, obtains codec/profile/format/size/frame
rate requirements, and qualifies the actual VAAPI/Vulkan interop surfaces when
possible. `--capabilities` prints this snapshot; `--explain-plan` prints it,
the rejected candidates, the selected plan, and planning time. Neither mode
creates an output staging file.

Initialization fallback is deliberately bounded: if a selected plan that
contains `auto` fails during concrete resource initialization, the execution
factory may mark the exact failed capability, re-plan once, and retry. An
explicit plan fails immediately. Once processing has started there is no
mid-stream fallback; codec state, timestamps, and output determinism remain
owned by one plan. The CLI preflights the known VAAPI/DRM/Vulkan requirements
and classifies factory failures before execution. The diagnostic preserves the
initial plan, first failure, replanned plan, and any terminal retry failure.

## Pipeline, failure, and metrics

The selected plan is executed through one of the existing bounded pipelines:

```text
VAAPI or software decode
  -> explicit plan transfer/interop nodes
  -> CPU or Vulkan ASCII
  -> explicit plan transfer/interop nodes
  -> software H.264, VAAPI H.264/HEVC Main/HEVC Main10/AV1 Main 8/10-bit encode
```

Two capacity-three crossbeam channels provide bounded backpressure and ordered
single-consumer delivery. The backend contract explicitly separates `submit`
from `drain`: synchronous CPU backends return immediately from `submit`, while
the production Vulkan backend may retain at most two frames and returns only
the oldest completed frame. End-of-input drains those frames before the
processed channel closes. Each stage owns its input. A stage error sets the
shared cancellation flag, stops sends/receives through short bounded waits,
closes the channels, and is returned with the failing stage name. This avoids
an upstream producer blocking forever after a downstream failure. Cancellation
does not emit buffered frames; dropping the Vulkan backend joins both slot
workers after their pending device work is safe to destroy.

Metrics are independent of backend implementation. CPU reports mapping and
render wall time. Vulkan timestamps the upload copy, Pass 1, Pass 2, download
copy, and the whole upload-begin to download-end GPU busy span on the device.
Separate CPU wall clocks cover the mapped upload, queue submission, fence
waiting, mapped readback, and submit-to-completion per-frame latency.
With two slots the busy span can include another frame's interleaved queue
work; it is an elapsed device timeline span, not exclusive execution cost.
Fence wait overlaps the timestamped GPU work by definition, so these values are
diagnostic scopes rather than additive pipeline slices. VAAPI packet submit,
frame receive, DRM PRIME mapping, external-image create/import/bind/destroy,
download, upload, and encode submit/receive are CPU-wall scopes. The external
image→buffer copy is measured with Vulkan timestamps. Pipeline latency runs
from the decode call that produces a frame through encoder acceptance; total
FPS remains the throughput measure.

## Vulkan data flow

```text
Host NV12
  -> reusable upload staging buffer
  -> GPU NV12 storage buffer
  -> Pass 1: one workgroup per ASCII cell, shared-memory Y/U/V reduction
  -> aligned GpuAsciiCell storage buffer
  -> Pass 2: one logical invocation per 2x2 output block
  -> GPU NV12 storage buffer
  -> reusable readback staging buffer
  -> Host NV12
```

The 256-entry glyph lookup table is generated by Core and shared by CPU and
GPU mapping, which makes glyph selection bit-exact without duplicating the
floating-point S-curve in GLSL. The font crate generates the owned R8 atlas; the
Vulkan backend uploads it only when the resource key changes. Pass 2 writes Y
and interleaved UV directly and creates no full-frame RGB/RGBA intermediate.

Pass 1 has a checked u32 common path and a u64 correctness fallback. The host
proves the cell sums, counts, boundary numerators, indexes, frame byte length,
and cell count before selecting u32. The default u32 shader uses 32 lanes, selected by the qualified
Intel Arc workgroup sweep. `shaderInt64` remains a device
requirement because otherwise-supported large one-cell workloads can exceed a
u32 reduction sum. `--vulkan-mapping cpu` is an explicit diagnostic hybrid:
the CLI composes the existing CPU mapper with Vulkan Pass 2 without adding a
CPU dependency to the Vulkan crate. `auto` continues to select GPU mapping.

The production Vulkan backend has two bounded worker slots on one logical
device and compute queue. Each slot owns its upload/input/cell/output/readback
buffers, descriptor state, command buffer, fence, and query pool; queue submits
are externally synchronized. FIFO sequence numbers, rather than PTS, define
completion order because PTS need not be unique or monotonic. Both slots retain
the existing three-command-buffer upload/compute/download path, so the measured
1-slot/2-slot comparison does not conflate command batching with concurrency.
`ASCIIFLOW_VULKAN_FRAME_SLOTS=1` is the diagnostic one-slot control; the default
is two after the real-device production gate passed. Resources are fixed to the
constructor's geometry/configuration while frames are pending.

Synchronization2 barriers cover transfer to compute, Pass 1 to Pass 2, and
compute to transfer. A failed queue submission or device loss makes the
pipelined backend terminal. Fence waits are bounded to five seconds. A timeout
or any other wait error after submission abandons the device because completion
is unknown. Initialization buffers, imported Vulkan objects and actual VAAPI
mapping/source owners remain retained until process termination; they cannot
be destroyed or returned to surface pools. Abandoned backends reject reuse.
Responsive completion and cancellation retain ordinary cleanup. See
[failure semantics](failure-semantics.md) for the containment contract.

Host NV12 and P010LE are tightly packed: both plane strides equal width times
the format's bytes per sample. This is an invariant of Host storage, not a
promise for a future pitched hardware-frame domain. P010LE selects separate
map/render SPIR-V at resource initialization; both passes load/store 16-bit
words and calculate in 32-bit integers, with the existing u64 map fallback for
large cells. The glyph atlas remains R8 and the coordinate LUT is shared.
P010LE storage requires `storageBuffer16BitAccess`; the generated shaders do
not require `shaderInt16`. See [P010 processing](p010.md).

GLSL is compiled to embedded SPIR-V at build time by the Rust `shaderc` crate,
targeting Vulkan 1.3 with performance optimization. Runtime execution needs the
system Vulkan loader and a suitable ICD, not a shader compiler or Vulkan SDK.
Set `ASCIIFLOW_VULKAN_VALIDATION=1` to require the Khronos validation layer and
enable its synchronization validation feature.
CPU Vulkan devices are excluded from normal selection; the
`ASCIIFLOW_VULKAN_ALLOW_CPU=1` escape hatch exists only for software-driver CI
or development checks.

## VAAPI-to-Vulkan input interop

The `--vaapi-vulkan-input-interop on` path requires explicit VAAPI decode,
Vulkan processing, the two-slot configuration, and all four Linux external
memory/modifier/foreign-queue extensions. `auto` may select it only after the
actual input frame and Vulkan external-image access have been qualified. It
never falls back to `hwdownload` when explicitly requested.

```text
retained AV_PIX_FMT_VAAPI frame
  -> av_hwframe_map(READ | DIRECT)
  -> retained DRM PRIME mapped frame
  -> validated descriptor snapshot + duplicated CLOEXEC fds
  -> dedicated Vulkan external R8 and R8G8 images
  -> FOREIGN_EXT acquire in GENERAL layout
  -> two image-to-buffer copies into the existing tightly packed NV12 input
  -> FOREIGN_EXT release back to GENERAL
  -> unchanged Pass 1 / Pass 2 / cached Host output readback
```

The validated Intel iHD descriptor has one DMA-BUF object and separate R8 and
GR88 layers. Each duplicated fd is consumed by one successful Vulkan memory
import; failure leaves its `OwnedFd` responsible for closing it. The original
fd remains owned by FFmpeg. The mapped frame retains the source VAAPI surface,
and the worker job retains both until the slot fence has completed. This keeps
the decoder pool from reusing a surface while Vulkan is reading it.

`av_hwframe_map(READ)` synchronizes the VAAPI producer in the validated iHD
implementation. Vulkan uses explicit FOREIGN_EXT ownership acquire/release;
Linux DMA-BUF implicit synchronization and the GENERAL-layout convention are
accepted only for the tested Intel iHD 26.1.5 + Mesa ANV 26.1.8 combination.
They are not asserted as a portable Vulkan guarantee.

Input interop creates/imports two images per frame. The measured lifecycle is well
below the 0.2 ms cache gate, so no surface cache or fd-number identity shortcut
was introduced. This path is not end-to-end zero-copy: an image→buffer GPU copy
and Vulkan output→Host readback remain.

## Vulkan-to-VAAPI output interop

The `--vaapi-vulkan-output-interop on` path requires VAAPI encode, Vulkan GPU
mapping, and two bounded slots. It can be combined with input
interop for the full GPU-resident path, or used independently with software
decode and Host input. `auto` selects it only after the encoder-owned surface
and writable external-image access have been qualified. It never falls back
to Host readback or `hwupload` when explicitly requested.

```text
encoder's existing AVHWFramesContext
  -> fresh AV_PIX_FMT_VAAPI input surface
  -> av_hwframe_map(WRITE | OVERWRITE | DIRECT)
  -> validated DRM PRIME descriptor + duplicated CLOEXEC fds
  -> dedicated writable Vulkan R8 and R8G8 external images
  -> FOREIGN_EXT acquire in GENERAL layout
  -> unchanged Pass 2 output buffer copied into Y/UV images
  -> FOREIGN_EXT release back to GENERAL
  -> slot fence completion
  -> unmap DRM PRIME while retaining the original VAAPI frame
  -> common selected VAAPI encoder submit/receive path
```

The encoder pool, not Vulkan, determines allocation, pitch, modifier, tiling,
and codec compatibility. The actual encoder descriptor is probed separately
even though the validated Intel iHD surface matches the decoder's one-object
R8+GR88, 4-tiled shape. Read and write imports share one Vulkan external-image
implementation; access mode selects TRANSFER_SRC or TRANSFER_DST capability,
usage, barriers, and layouts.

The production return type remains private to the interop/media composition:
Core sees only portable hardware/Host/interop plan concepts and metrics, never
an AVFrame, fd, DRM format, modifier, VkImage, or VA surface. The output surface
and mapped frame remain alive until the Vulkan fence and foreign release are
complete. The mapped frame is then dropped and the original hardware frame is
consumed by the existing encoder packet/mux path.

Output interop is GPU-resident for pixels but intentionally synchronous. It
retains the input image-to-buffer copy, the existing Pass 1/2 buffers and shaders,
and an output buffer-to-image copy. It introduces no sync-file bridge, external
semaphore, direct shader image writes, or import cache; measured costs do not
justify those changes.

For output-only interop, software or VAAPI decoding produces the Host input
consumed by the Vulkan backend, while the final Vulkan buffer is copied into an
encoder-owned writable DMA-BUF surface. This path is partially staged, not
GPU-resident from decode through encode; the `PixelPath` classification makes
that distinction explicit.

## Media contract and current limitations

- Software decode and VAAPI decode are selected from input requirements and
  capability snapshot. Qualified 8-bit input remains H.264, HEVC Main or AV1
  Main/NV12. HEVC Main10 and AV1 Main 10-bit BT.709 SDR input use P010LE and
  require explicit HEVC Main10 or AV1 Main 10-bit output; there is no implicit
  10→8 conversion.
- MP4 and Matroska output default to H.264 (`libx264` for software or `h264_vaapi` for
  VAAPI). HEVC Main, HEVC Main10 and AV1 Profile0 output use `hevc_vaapi` or
  `av1_vaapi`; 10-bit requires `--output-codec hevc|av1 --output-bit-depth 10`
  and qualified VAAPI hardware. Software output for those codecs is unsupported. Explicit
  hardware requests never fall back. Matroska output has separate software SDR
  regression coverage; retained hardware/HDR qualification remains MP4-specific.
- For SDR, `auto` prefers full interop, then qualified staged hardware encode, then
  software media/Vulkan, and finally CPU processing. It does not choose VAAPI
  decode plus `hwdownload` solely because a VAAPI device exists.
- Qualified VAAPI paths support NV12/8-bit or P010/10-bit 4:2:0 as selected.
  Input interop accepts the observed R8+GR88 or R16+GR32 iHD export with a known,
  importable modifier. Unqualified HDR, 4:4:4, multi-object, unknown-modifier, and
  incompatible layer topologies are rejected rather than silently reduced.
- Compatible compressed audio streams can be copied into MP4. One mux worker
  owns the output `AVFormatContext` and accepts both encoded video packets and
  passthrough audio packets through two capacity-16 FIFOs, with one retained
  head per producer. The owner compares checked, rescaled output DTS, then PTS,
  then output stream index using exact rational timestamp comparison. Audio
  retains original demux order across selected tracks; this is not a global
  per-track sort. Explicit interleaver flush remains at 64 written packets or
  8 MiB, and at final EOF; arrival time and queue occupancy never choose writes
  or flushes. Both explicit producer EOFs precede trailer writing. Decoder
  channels close before audio-reader joins so buffered GPU output can drain.
  Short polling, AVIO interruption, and first typed failure propagation cover
  cancellation and producer failure. Audio is never decoded or transcoded.
- Host NV12 remains the default Core/reference contract. Host P010LE has
  CPU/Vulkan processing parity and explicit production HEVC Main10/AV1 10-bit output;
  qualified full input/output interop remains codec-neutral and does not make
  native handles part of Core.
- Built-in 8x8 remains the default; scalable proportional and monospaced FreeType fonts
  provide grayscale tiles without changing glyph ordering. Automatic grid
  geometry uses ASCII M advance (global maximum if absent) and ascender minus
  descender as its reference cell; individual glyph widths do not change it.
- Source presentation timestamps are represented on decoded frames, but
  encoding uses an ordered constant-frame-rate sequence based on the source
  frame-rate rational. With audio selected, the mux layer preserves the first
  video's timestamp origin and rejects source timestamps that deviate from
  that CFR sequence. See [audio.md](audio.md) for timing and frame-limit details.
- Output commit uses the host's rename semantics. Fedora/Linux replaces an
  existing destination atomically; cross-platform replacement semantics
  remain unqualified.
- Temporary output names are hidden, per-invocation names containing process,
  timestamp, and sequence components. The CLI reserves them with exclusive
  creation before encoder startup.
- Ctrl+C sets a cooperative cancellation token and returns status 130 only
  after workers have joined and the staging file has been removed. It never
  commits a partial output.

## Verification

Static verification:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
```

Planner tests use synthetic capability snapshots and therefore do
not require a GPU. They cover full GPU-resident selection, missing input or
output interop, missing VAAPI encode/device, unsuitable Vulkan, explicit
software/CPU overrides, conflicting policies, unsupported explicit hardware,
10-bit rejection, stable domains, and printable plan output. Native CLI smoke
tests remain opt-in and are required for the real capability probe,
`--capabilities`, `--explain-plan`, automatic full interop, explicit-versus-
automatic parity, and the 300-frame performance comparison.

The real-media test is opt-in because it requires native libraries and a local
fixture:

```bash
ASCIIFLOW_TEST_VIDEO=input.mp4 cargo test -p asciiflow-cli --test media_smoke -- --ignored
ASCIIFLOW_TEST_VIDEO=input.mp4 cargo test -p asciiflow-cli --test media_smoke converts_real_video_with_vulkan -- --ignored
```

Unit tests cover deterministic NV12 mapping/rendering, exact CPU/Vulkan parity,
ordered ownership, failure cancellation, and allocation through FFmpeg RAII wrappers. A native
smoke run plus independent `ffprobe` is still required before claiming a given
FFmpeg build or target platform is supported.

Intel Arc qualification boundaries are recorded in the
[support contract](production-support.md). The historical Host-transfer
baseline is in [media validation](cpu-validation.md); retained DMA-BUF,
output, timing and lifecycle evidence is described in
[testing](testing.md) and [reliability](reliability-testing.md).

Automatic planning facts and policy details are recorded in
[`auto-planner.md`](auto-planner.md). The implementation performs one
capability probe per invocation and reports its duration separately from video
processing metrics. An auto-selected capability that fails while the unified
execution factory constructs resources is excluded and replanned exactly once.
Explicit policy failures and every failure after processing begins remain
terminal; there is no mid-stream fallback.

Lifecycle, structured errors, first-failure propagation, bounded
GPU teardown, cancellation, and transactional output guarantees are specified
in [`failure-semantics.md`](failure-semantics.md).

The production Vulkan configuration permits at most two GPU frames in flight.
Explicit VAAPI ↔ Host NV12 transfer remains a reference path. Input interop
imports decoded DMA-BUFs; output interop imports encoder-owned writable
DMA-BUFs. Neither direction uses a transfer queue, timeline semaphore, sync-file bridge, or direct
image shader access. Any later work must preserve Host NV12 and the CPU backend
as usable reference boundaries rather than silently replacing them.

Toolchain portability is a qualification layer, not another production backend.
[P0/P1/P2/P3](portability-testing.md) distinguish environment identity, actual
pipeline eligibility, media correctness and exact stack-scoped artifacts.
The corpus runner activates an attested isolated libav prefix and reuses the
existing semantic comparators. Runtime descriptor pitches/offsets/modifiers
remain authoritative; historical layouts are evidence, never configuration.
### Cancellation and final commit arbitration

Cancellation and the CLI's final atomic rename share a short commit gate.
Cancellation admitted first prevents rename; an admitted rename completes
before a later request. The gate contains only the final rename, never worker
joins, GPU waits, callbacks or mux finalization. Pipeline workers are already
joined at this boundary. Once rename succeeds the staging guard is disarmed;
later cancellation cannot remove the committed target. This guarantees atomic
visibility, not power-loss durability (no crash/forced-power-off qualification).
Staging-removal errors are reported as secondary warnings without replacing
the original conversion/commit failure.

The explicit `native-reliability` qualification feature supplies controlled
phase gates and injected errors. It is absent from normal builds and does not
add a public multi-job CLI. The same-process test driver calls the private
production `run` entry with fresh job state and cancellation tokens.
