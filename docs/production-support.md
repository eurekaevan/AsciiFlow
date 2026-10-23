# Production support contract

Version: 1.1.0. Generated from `tests/support/production-support-v1.json`; do not edit the tables manually.

## Support states

- ConditionallySupported: Qualified only when every listed condition holds.
- Supported: Qualified by retained production evidence within the scope stated here.
- Unqualified: No production evidence supports a claim; current planner acceptance is not qualification.
- Unsupported: Explicitly rejected by the current product contract or sealed production evidence.

## Windows implementation boundary

The retained support tables and hardware evidence below describe the qualified Linux paths. They do not qualify the new Windows Media Foundation implementation.

Windows x86_64 implements software H.264/HEVC/VP8/VP9/MPEG-4 Part 2 video decoding, target-muxer-compatible compressed audio passthrough and hardware-only Media Foundation H.264 8-bit SDR encoding (`--encode mf`). Software H.264 encoding is excluded from the LGPL package; unavailable MF hardware produces an explicit error without a software encoder fallback.

Automatic Windows processing prefers eligible Vulkan devices and otherwise selects CPU. Vulkan processing uses host frames and readback; Windows VAAPI/DRM/DMA-BUF interop and hardware decoding are unavailable. The initial Windows package has no AV1 decoder, HEVC/AV1 encoder, 10-bit output, HDR preservation or HDR-to-SDR conversion.

These are implementation and release-profile boundaries, not retained Windows hardware qualification. The Windows build and real hardware conversion have not been verified on the current Linux development host. Hosted release checks cover the native LGPL profile, relocated startup, import dependencies, rejection behavior and MF planning diagnostics; they do not establish end-to-end hardware conversion. See [release instructions](releases.md) for the opt-in Windows hardware round-trip gate.

## Qualification scope

- ffmpeg: FFmpeg 8.1.3
- gpu: Intel Arc Meteor Lake, PCI vendor/device 8086:7d55
- limitations: ['Production qualification is tied to the retained HDR-to-SDR source, binary and host manifest.', 'The per-source-pixel 1000 cd/m2 ceiling applies only to explicit HDR PQ to SDR conversion; it does not apply to PQ preservation.', 'PQ preservation passes PQ code values through. The HDR-to-SDR source-domain gate is not evidence of PQ-preserve luminance limits.', 'CPU and software/staged HDR paths remain unqualified.', 'Planner acceptance and synthetic capability facts never promote a dimension to a production support state.', 'The real-media corpus qualifies only the exact source SHA/probe and request tuples in real-media-v1.json. Portable and hardware cases are distinct; no Cartesian-product or general container/profile promotion.']
- media_device: /dev/dri/renderD128
- vaapi: Intel iHD 26.1.5
- vulkan: Mesa ANV 26.2.3

## Production limits

```json
{
  "hdr_to_sdr": {
    "applies_to": "explicit_pq_to_sdr_only",
    "applies_to_pq_preserve": false,
    "decoded_max_nits": 1000,
    "enforced_before_output_pack": true,
    "measurement": "per_source_pixel_before_average_or_coverage",
    "unit": "cd/m2"
  }
}
```

## Dimensions

Rows classify individual dimensions, not their Cartesian product. Conditions and scenario tests govern complete paths.

| Dimension | Value | State | Conditions | Evidence |
|---|---|---|---|---|
| audio_codec | aac | ConditionallySupported | Retained MP4 single/dual AAC cases, H.264/AAC MKV input and single/dual AAC Matroska output regressions. Cross-container timing/metadata conditions apply. | hdr-to-sdr-runtime, container-input-regression, container-output-regression |
| audio_codec | other | ConditionallySupported | Only compressed MP3 from the AVI, Vorbis from the VP8/WebM and Opus from the VP9/WebM regression tuples into MP4 or Matroska, plus the exact WavPack MKV fixture into Matroska on the development stack (not trimmed release qualification or other WavPack configurations). Payload/order and container-tick timing checked, not cross-container metadata identity. | container-input-regression, container-output-regression |
| audio_policy | auto | ConditionallySupported | Target-muxer-compatible compressed streams; retained MP4 cases plus exact container-input/output regression tuples only. Existing CFR video timeline required; incompatible streams are omitted, not transcoded. | hdr-to-sdr-runtime, container-input-regression, container-output-regression |
| audio_policy | copy | ConditionallySupported | Target muxer copy eligibility and the existing CFR video timeline; retained MP4 cases plus exact container-input/output regression tuples only. VFR/discontinuities reject. | hdr-to-sdr-runtime, container-input-regression, container-output-regression |
| audio_policy | none | Supported |  | hdr-to-sdr-runtime |
| backend | auto | ConditionallySupported | Only for sealed automatic-path test cases. | hdr-to-sdr-production |
| backend | cpu | Supported | Portable NV12 SDR production. P010 CPU is separately qualified processing; CPU production HDR preserve/tone mapping is unsupported. | cpu-vaapi-validation |
| backend | vulkan | ConditionallySupported | Scoped Mesa ANV device and qualified operation. | hdr-to-sdr-production |
| chroma_location | center | Unsupported |  | hdr-to-sdr-production |
| chroma_location | left | Supported |  | pq-reference, hdr-to-sdr-production |
| chroma_location | unspecified | Unqualified |  |  |
| color_matrix | bt2020-constant | Unsupported |  | hdr-to-sdr-production |
| color_matrix | bt2020-ncl | ConditionallySupported | Canonical PQ input only. | hdr-to-sdr-production |
| color_matrix | bt601 | Unqualified | Legacy 8-bit software normalization exists in code/tests; no sealed production qualification for this path. |  |
| color_matrix | bt709 | Supported |  | pq-reference, hdr-to-sdr-production |
| color_matrix | identity | Unqualified |  |  |
| color_matrix | other | Unqualified |  |  |
| color_matrix | unknown | Unqualified |  |  |
| color_matrix | unspecified | Unqualified |  |  |
| color_primaries | bt2020 | ConditionallySupported | PQ input only; limited range, BT.2020 NCL matrix, left chroma, VAAPI decode, Vulkan processing, VAAPI encode and matching input/output profile interop. | hdr-to-sdr-production |
| color_primaries | bt470bg | Unqualified |  |  |
| color_primaries | bt709 | Supported |  | pq-reference, hdr-to-sdr-production |
| color_primaries | display-p3 | Unsupported |  | hdr-to-sdr-production |
| color_primaries | other | Unqualified |  |  |
| color_primaries | smpte170m | Unqualified |  |  |
| color_primaries | smpte240m | Unqualified |  |  |
| color_primaries | unknown | Unqualified |  |  |
| color_primaries | unspecified | Unqualified |  |  |
| color_range | full | Unsupported |  | hdr-to-sdr-production |
| color_range | limited | Supported |  | pq-reference, hdr-to-sdr-production |
| color_range | unspecified | Unqualified |  |  |
| color_transfer | bt709 | Supported |  | pq-reference, hdr-to-sdr-production |
| color_transfer | gamma22 | Unqualified |  |  |
| color_transfer | gamma28 | Unqualified |  |  |
| color_transfer | hlg | Unsupported |  | hdr-to-sdr-production |
| color_transfer | linear | Unqualified |  |  |
| color_transfer | other | Unqualified |  |  |
| color_transfer | pq | ConditionallySupported | Canonical PQ preservation or explicit HDR-to-SDR conversion using VAAPI decode, Vulkan processing, VAAPI encode and matching input/output profile interop; source-domain ceiling of 1000 cd/m2 applies only to conversion. | hdr-to-sdr-production |
| color_transfer | smpte170m | Unqualified |  |  |
| color_transfer | srgb | Unqualified |  |  |
| color_transfer | unknown | Unqualified |  |  |
| color_transfer | unspecified | Unqualified |  |  |
| decode | auto | ConditionallySupported | Only for the sealed automatic-path font/color/mono NV12/P010 smoke cases. | hdr-to-sdr-production |
| decode | software | Supported | Portable 8-bit SDR decode path; strict 10-bit processing has separate format qualification. PQ software decode is inspection only, never production. | cpu-vaapi-validation |
| decode | vaapi | ConditionallySupported | Intel iHD 26.1.5 on PCI 8086:7d55, qualified input profile and format. | pq-reference, hdr-to-sdr-production |
| display_geometry | non-square-sar-or-non-identity-matrix | Unsupported | Reject InputProbe/UnsupportedFrame; no silent rotation, reflection, aspect-ratio normalization or transform application. | real-media-corpus, media-compatibility-report |
| display_geometry | odd-420-dimensions | Unsupported | Native 129x97 AV1 yuv420p rejected InputProbe/Media by the even-dimension NV12 admission guard; not padded into a claimed supported source. | real-media-corpus, media-compatibility-report |
| display_geometry | square-or-unspecified-sar-identity-or-absent-matrix | ConditionallySupported | Exact reviewed tuples; unspecified SAR uses the existing square interpretation. Renderer does not implement display transforms. | real-media-corpus, media-compatibility-report |
| dynamic_range | conflicting | Unsupported |  | hdr-to-sdr-production |
| dynamic_range | hlg | Unsupported |  | hdr-to-sdr-production |
| dynamic_range | pq | ConditionallySupported | Preserve canonical PQ or explicitly convert PQ to SDR; only the conversion is limited to 0–1000 cd/m2 per source pixel. | hdr-to-sdr-production |
| dynamic_range | sdr | Supported |  | pq-reference, hdr-to-sdr-production |
| dynamic_range | unknown | Unsupported | Strict 10-bit unknown metadata is rejected. Legacy 8-bit unspecified metadata may use BT.709 defaults; that normalization is not a production qualification. | hdr-to-sdr-production |
| encode | auto | ConditionallySupported | Only for sealed automatic-path smoke cases. | hdr-to-sdr-production |
| encode | software | Supported | H.264 8-bit SDR via libx264 only. Software HEVC/AV1 encoding and all software HDR production are unsupported. | cpu-vaapi-validation |
| encode | vaapi | ConditionallySupported | Qualified output codec/profile/depth on Intel iHD 26.1.5. | pq-reference, hdr-to-sdr-production |
| font | builtin-8x8 | ConditionallySupported | Sealed automatic-path render smoke cases. | hdr-to-sdr-runtime |
| font | freetype | ConditionallySupported | Sealed smoke tests use a valid installed font; font availability remains host-dependent. | hdr-to-sdr-runtime |
| input_bit_depth | 10 | ConditionallySupported | HEVC Main10 or AV1 Main 10-bit 4:2:0 under the scoped hardware path. | hdr-to-sdr-production |
| input_bit_depth | 12 | Unsupported |  | hdr-to-sdr-production |
| input_bit_depth | 8 | Supported |  | pq-reference, hdr-to-sdr-production |
| input_bit_depth | other | Unsupported |  | hdr-to-sdr-production |
| input_chroma_subsampling | other | Unqualified |  |  |
| input_chroma_subsampling | unknown | Unqualified |  |  |
| input_chroma_subsampling | yuv420 | Supported |  | pq-reference, hdr-to-sdr-production |
| input_chroma_subsampling | yuv422 | Unsupported |  | hdr-to-sdr-production |
| input_chroma_subsampling | yuv444 | Unsupported |  | hdr-to-sdr-production |
| input_codec | av1 | ConditionallySupported | Qualified input profiles and bit depths in the retained production cases; PQ input additionally requires AV1 Main 10-bit 4:2:0. | pq-reference, hdr-to-sdr-production |
| input_codec | h264 | Supported |  | pq-reference, cpu-vaapi-validation |
| input_codec | hevc | Supported |  | pq-reference, hdr-to-sdr-production, cpu-vaapi-validation |
| input_codec | other | ConditionallySupported | Only software decoding of the exact 8-bit SDR 4:2:0 VP8/WebM, VP9/WebM and MPEG-4 Part 2/AVI regression tuples. No blanket other-codec, hardware or HDR qualification. | container-input-regression |
| input_color | conflicting | Unsupported |  | hdr-to-sdr-production |
| input_color | full_pq | Unsupported |  | hdr-to-sdr-production |
| input_color | hlg | Unsupported |  | hdr-to-sdr-production |
| input_color | pq | ConditionallySupported | Canonical limited BT.2020 NCL/PQ and left chroma; HEVC Main10 or AV1 Main 10-bit 4:2:0; VAAPI decode, Vulkan processing, VAAPI encode and matching input/output profile interop. The 0–1000 cd/m2 source pixel ceiling applies only to explicit HDR-to-SDR conversion. | hdr-to-sdr-production |
| input_color | sdr601 | ConditionallySupported | Software normalization of the exact 8-bit VP8/WebM regression tuple to canonical BT.709 NV12. No blanket BT.601 codec, range or hardware qualification. | container-input-regression |
| input_color | sdr709 | Supported |  | pq-reference, hdr-to-sdr-production |
| input_color | unknown | Unsupported |  | hdr-to-sdr-production |
| input_color | wide_sdr | Unsupported |  | hdr-to-sdr-production |
| input_container | avi | ConditionallySupported | Software 8-bit SDR MPEG-4 Part 2/MP3 regression tuple to MP4. AVI encoder-delay timestamp gap is retained as input evidence; output uses the existing CFR grid. Audio payload/order and quantized packet timing checked, not language/default identity. | container-input-regression |
| input_container | matroska | ConditionallySupported | Software 8-bit SDR H.264/AAC MKV and VP8/Vorbis or VP9/Opus WebM regression tuples to MP4. Compressed audio payload/order preserved; packet timestamps allow input plus output container tick quantization. Language/default/duration identity across containers is not promised; historical strict preservation failures remain. | container-input-regression |
| input_container | mov | Unqualified | H.264/AAC sample converts but the unchanged strict audio oracle rejects undefined language becoming und. No MOV support promotion. |  |
| input_container | mp4 | ConditionallySupported | Retained matrix plus exact reviewed MP4 tuples (ordinary/fast-start/fragmented) only. AAC payload/timing/default/language are strictly checked where copied. Subtitles and video display titles are explicitly not copied. | pq-reference, hdr-to-sdr-production, real-media-corpus |
| input_gop | benign-elementary-stream-parameter-update | Unqualified | Level-only SPS change drains eight frames, but original Annex B PTS/DTS are absent; timeline preservation is unqualified. |  |
| input_gop | reviewed-b-frames-long-gop-all-intra | ConditionallySupported | Exact H.264 B0/B2/B4, HEVC B2, 250-frame GOP and all-intra portable sources plus the H.264 B2 hardware clone. Packet DTS monotonicity/reorder and decoded presentation spans checked; no open-GOP blanket claim. | real-media-corpus, media-compatibility-report |
| input_interop | auto | ConditionallySupported | Only for sealed automatic-path smokes. | hdr-to-sdr-production |
| input_interop | off | Supported | Portable software NV12 SDR path; PQ production requires input interop on. This does not qualify staged HDR. | cpu-vaapi-validation |
| input_interop | on | ConditionallySupported | Qualified decoded codec/format and Intel VAAPI-to-Vulkan path. | hdr-to-sdr-production |
| input_metadata | legacy-8bit-unspecified-color | ConditionallySupported | Only exact reviewed 8-bit sources use the existing BT.709 default policy. Raw null metadata remains recorded, never inferred from pixels. This does not permit unknown strict 10-bit color. | real-media-corpus, media-compatibility-report |
| input_metadata | pq-static-output-policy | ConditionallySupported | Exact 1080p PQ sources with/without static metadata qualify on the Intel path. Output retains PQ/BT.2020 limited signal but does NOT propagate or recompute source mastering/MaxCLL/MaxFALL/dynamic HDR side data; no static-metadata fidelity claim. | real-media-corpus, media-compatibility-report |
| input_metadata | sdr-with-hdr-static | Unsupported | Static mastering/content-light with known SDR transfer is Conflicting, including stream or frame side data. | real-media-corpus, media-compatibility-report |
| input_metadata | strict-10bit-missing-primaries-transfer-matrix | Unsupported | Actual generated HEVC10 negatives fail InputProbe/UnsupportedColor. Native missing range was not constructed; its fixture still reports limited range and remains Unqualified. | real-media-corpus, media-compatibility-report |
| input_pixel_format | nv12 | Supported |  | pq-reference, hdr-to-sdr-production |
| input_pixel_format | other | Unqualified |  |  |
| input_pixel_format | p010le | ConditionallySupported | Qualified 10-bit 4:2:0 only. | hdr-to-sdr-production |
| input_pixel_format | yuv420p | Supported |  | pq-reference, hdr-to-sdr-production |
| input_pixel_format | yuv420p10le | ConditionallySupported | Qualified 10-bit 4:2:0 only. | hdr-to-sdr-production |
| input_profile | av1-main | ConditionallySupported | Qualified AV1 Main / Profile 0 8-bit output and AV1 Main 10-bit PQ input cases only. | hdr-to-sdr-production |
| input_profile | h264-baseline | Supported |  | cpu-vaapi-validation |
| input_profile | h264-high | Supported |  | pq-reference, cpu-vaapi-validation |
| input_profile | h264-main | Unqualified | Device capability enumeration is not a production profile qualification. |  |
| input_profile | hevc-main | ConditionallySupported | Qualified 8-bit HEVC Main production case. | pq-reference, hdr-to-sdr-production |
| input_profile | hevc-main10 | ConditionallySupported | Qualified PQ input and 10-bit output cases only with 4:2:0 and the scoped Intel hardware path. | hdr-to-sdr-production |
| input_profile | other | Unqualified |  |  |
| input_resolution | 1280x720 | ConditionallySupported | Only exact reviewed portable software H.264 8-bit video-only tuple; no VAAPI/profiles/10-bit resolution generalization. | real-media-corpus, media-compatibility-report |
| input_resolution | 128x96 | ConditionallySupported | Only exact reviewed portable software H.264 8-bit video-only tuple; no VAAPI/profiles/10-bit resolution generalization. | real-media-corpus, media-compatibility-report |
| input_resolution | 1920x1080 | ConditionallySupported | Canonical production matrix. Native decode/encode and interop probes must accept the actual dimensions; profile availability alone is insufficient. | pq-reference, hdr-to-sdr-production |
| input_resolution | 2x2 | ConditionallySupported | Only exact reviewed portable software H.264 8-bit video-only tuple; no VAAPI/profiles/10-bit resolution generalization. | real-media-corpus, media-compatibility-report |
| input_resolution | 4x4 | ConditionallySupported | Only exact reviewed portable software H.264 8-bit video-only tuple; no VAAPI/profiles/10-bit resolution generalization. | real-media-corpus, media-compatibility-report |
| input_resolution | other | Unqualified | No blanket resolution claim. Current planner may admit dimensions after actual runtime probing; 64x64 P010 encoder probes reject on the recorded iHD stack. |  |
| input_timing | cfr-tested-rates | ConditionallySupported | 24000/1001,24,25,30000/1001,30,50,60000/1001,60: exact portable H.264 8-bit tuples. Source frames map one-to-one to encoder sequential CFR index; video-only origin is zero. Audio-copy checks original source video CFR grid and preserves its origin. Native source/output tick bounds, not arbitrary millisecond tolerance. | real-media-corpus, media-compatibility-report |
| input_timing | discontinuous-with-audio-copy | Unsupported | Observed timestamp gap/backward/VFR AAC cases reject DecodeRuntime/Media and preserve preexisting output. | real-media-corpus, media-compatibility-report |
| input_timing | unusual-time-bases-and-origins | ConditionallySupported | Exact 1/1000,1/90000,1/48000,1/1000000 and +2s/+86400s source tuples only; output policy as above. Audio/video offset and shorter/longer AAC preserve compressed timestamps and endpoints in exact reviewed MP4 tuples. | real-media-corpus, media-compatibility-report |
| input_timing | vfr | Unqualified | Video-only VFR is retimed one frame per decoded frame to zero-origin CFR: source presentation duration is not preserved. Audio-copy VFR fails DecodeRuntime/Media; future faithful timeline policy required. |  |
| midstream_changes | color-semantic-change | Unsupported | Stream codec parameters and actual frame color remain independent; tested changed SPS and container/frame conflict reject UnsupportedColor/Conflicting. | real-media-corpus, media-compatibility-report |
| midstream_changes | geometry-or-pixel-format | Unsupported | Actual native decoded dimensions and software pixel format are checked before cached scaler/interop use; tested resolution and 8-to-10-bit elementary streams reject. | real-media-corpus, media-compatibility-report |
| output_bit_depth | 10 | ConditionallySupported | HEVC Main10 or AV1 Main 10-bit profile on the scoped P010 path. | hdr-to-sdr-production |
| output_bit_depth | 12 | Unsupported |  | hdr-to-sdr-production |
| output_bit_depth | 8 | Supported |  | pq-reference, hdr-to-sdr-production |
| output_bit_depth | other | Unsupported |  | hdr-to-sdr-production |
| output_codec | av1 | ConditionallySupported | VAAPI AV1 codec/profile/depth probe and scoped P010/NV12 path required. | pq-reference, hdr-to-sdr-production |
| output_codec | h264 | Supported |  | pq-reference, hdr-to-sdr-production |
| output_codec | hevc | ConditionallySupported | VAAPI HEVC codec/profile/depth probe and scoped P010/NV12 path required. | pq-reference, hdr-to-sdr-production |
| output_codec | other | Unsupported |  | hdr-to-sdr-production |
| output_container | matroska | ConditionallySupported | Explicit .mkv output selected by extension. Software 8-bit SDR inputs encoded as H.264: H.264/AAC MKV, MPEG-4 Part 2/MP3 AVI, VP8/Vorbis and VP9/Opus WebM plus dual-AAC MP4 regression tuples. The exact H.264/WavPack MKV development-stack regression checks Matroska copy/auto versus MP4 copy rejection, not trimmed release-sysroot qualification. Compressed audio is selected by actual Matroska muxer compatibility. Packet timestamps may be quantized to container ticks; no blanket metadata, hardware or HDR qualification. Subtitles and attachments are omitted. | container-output-regression |
| output_container | mp4 | Supported |  | pq-reference, hdr-to-sdr-production |
| output_dynamic_range | preserve | ConditionallySupported | SDR preserve is qualified for the five 8/10-bit output profiles; PQ preserve only for HEVC Main10 and AV1 Main 10-bit. The 1000 cd/m2 limit does not apply to PQ preservation. | pq-reference, hdr-to-sdr-production |
| output_dynamic_range | sdr | ConditionallySupported | Explicit PQ-to-SDR conversion is qualified only for canonical input with every source pixel at or below 1000 cd/m2. | hdr-to-sdr-production |
| output_interop | auto | ConditionallySupported | Only for sealed automatic-path smoke cases. | hdr-to-sdr-production |
| output_interop | off | Supported | Portable software H.264/NV12 SDR output; PQ production requires output interop on. No staged HDR qualification. | cpu-vaapi-validation |
| output_interop | on | ConditionallySupported | Qualified output codec/profile/depth and NV12/P010 format on the scoped Intel path. | hdr-to-sdr-production |
| output_profile | av1-main | ConditionallySupported | AV1 8-bit SDR or 10-bit SDR conversion/PQ preserve requires the matching scoped VAAPI profile and format probe. | pq-reference, hdr-to-sdr-production |
| output_profile | h264-encoder-selected | Supported | H.264 output is qualified at 8-bit SDR; no 10-bit H.264 output. | pq-reference, hdr-to-sdr-production |
| output_profile | hevc-main | ConditionallySupported | 8-bit SDR output requires the scoped VAAPI HEVC Main encode path. | pq-reference, hdr-to-sdr-production |
| output_profile | hevc-main10 | ConditionallySupported | 10-bit SDR conversion or PQ preservation requires the scoped VAAPI P010 path. | hdr-to-sdr-production |
| subtitle_policy | ignored | ConditionallySupported | Exact mov_text input is decoded alongside video but subtitles are intentionally omitted, not transcoded or copied. | real-media-corpus, media-compatibility-report |

## Complete scenario inventory

Generated from the existing contract cases, not a Cartesian-product support promise. Each row retains its declared backend, decode/encode and interop requirements in the source contract. Dynamic range records input color classification and explicit output intent.

Audio and container cells below are globally conditioned scope references, not additional qualification of each row with every audio policy or container. Only exact retained/corpus tuples qualify MP4-compatible single/dual AAC copy or video-only output; audio copy requires the existing CFR timeline. Matroska output has separate software SDR regression coverage under output_container; the retained hardware/HDR scenario rows remain MP4-only. Other container/audio combinations keep their dimension states above.

| Scenario | Input codec | Input bit depth | Dynamic range (input / output intent) | Output codec | Output bit depth | Audio | Container | Status |
|---|---|---|---|---|---|---|---|---|
| portable-h264-sdr | h264 | 8 | sdr709 / preserve | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Supported |
| sdr-h264-8 | h264 | 8 | sdr709 / preserve | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| sdr-hevc-8 | h264 | 8 | sdr709 / preserve | hevc | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| sdr-av1-8 | h264 | 8 | sdr709 / preserve | av1 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| sdr-hevc-10 | hevc | 10 | sdr709 / preserve | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| sdr-av1-10 | hevc | 10 | sdr709 / preserve | av1 | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| pq-preserve-hevc | hevc | 10 | pq / preserve | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| pq-preserve-av1 | av1 | 10 | pq / preserve | av1 | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-hevc-to-h264-8 | hevc | 10 | pq / sdr | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-hevc-to-hevc-8 | hevc | 10 | pq / sdr | hevc | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-hevc-to-av1-8 | hevc | 10 | pq / sdr | av1 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-hevc-to-hevc-10 | hevc | 10 | pq / sdr | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-hevc-to-av1-10 | hevc | 10 | pq / sdr | av1 | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-av1-to-h264-8 | av1 | 10 | pq / sdr | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-av1-to-hevc-8 | av1 | 10 | pq / sdr | hevc | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-av1-to-av1-8 | av1 | 10 | pq / sdr | av1 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-av1-to-hevc-10 | av1 | 10 | pq / sdr | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| matrix-av1-to-av1-10 | av1 | 10 | pq / sdr | av1 | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | ConditionallySupported |
| missing-tone-map-capability | hevc | 10 | pq / sdr | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unsupported |
| missing-pq-encoder-capability | hevc | 10 | pq / preserve | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unsupported |
| unknown-color | hevc | 10 | unknown / preserve | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unsupported |
| conflicting-color | hevc | 10 | conflict / preserve | hevc | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unsupported |
| unqualified-h264-main-currently-plans | h264 | 8 | sdr709 / preserve | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unqualified |
| unqualified-601-normalization-currently-plans | h264 | 8 | sdr601 / preserve | h264 | 8 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unqualified |
| h264-10bit-output-unsupported | h264 | 8 | sdr709 / preserve | h264 | 10 | Global audio conditions above; not per-row qualification | MP4 only under global conditions above | Unsupported |

## Release profile `lgpl-prebuilt`

Official LGPL prebuilt Linux release; opt-in distribution restrictions, not a replacement for the base support contract.

Profile policy and actual FFmpeg codec capability probes both apply. Software decode and qualified VAAPI H.264/HEVC/AV1 encoding remain eligible; no silent software encoder fallback.

Historical software H.264 PASS remains qualified under a GPL-capable build context; exclusion is not a historical FAIL.

Availability is a distribution overlay, not a fifth base support state. Eligible does not promote Unsupported or Unqualified base cases.

| Scenario | Base state | Release availability | Reason |
|---|---|---|---|
| portable-h264-sdr | Supported | Excluded | Software H.264 encoding requires GPL dependency libx264 and is excluded from the official LGPL prebuilt release. |
| sdr-h264-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| sdr-hevc-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| sdr-av1-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| sdr-hevc-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| sdr-av1-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| pq-preserve-hevc | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| pq-preserve-av1 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-hevc-to-h264-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-hevc-to-hevc-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-hevc-to-av1-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-hevc-to-hevc-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-hevc-to-av1-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-av1-to-h264-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-av1-to-hevc-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-av1-to-av1-8 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-av1-to-hevc-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| matrix-av1-to-av1-10 | ConditionallySupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| missing-tone-map-capability | Unsupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| missing-pq-encoder-capability | Unsupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| unknown-color | Unsupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| conflicting-color | Unsupported | Eligible | Base conditions and actual runtime capability probes still apply. |
| unqualified-h264-main-currently-plans | Unqualified | Excluded | Software H.264 encoding requires GPL dependency libx264 and is excluded from the official LGPL prebuilt release. |
| unqualified-601-normalization-currently-plans | Unqualified | Excluded | Software H.264 encoding requires GPL dependency libx264 and is excluded from the official LGPL prebuilt release. |
| h264-10bit-output-unsupported | Unsupported | Excluded | Software H.264 encoding requires GPL dependency libx264 and is excluded from the official LGPL prebuilt release. |

## Evidence

- `container-input-regression`: [tests/fixtures/containers/README.md](../tests/fixtures/containers/README.md) — Container inputs, synthetic-media-and-end-to-end-regression, QUALIFIED.
- `container-output-regression`: [apps/asciiflow-cli/tests/audio_regression.rs](../apps/asciiflow-cli/tests/audio_regression.rs) — Matroska output, end-to-end-regression, QUALIFIED.
- `cpu-vaapi-validation`: [docs/cpu-validation.md](../docs/cpu-validation.md) — CPU and staged VAAPI, validation-report, QUALIFIED.
- `current-cli`: [apps/asciiflow-cli/src/lib.rs](../apps/asciiflow-cli/src/lib.rs) — Current checkout, output-container-guard, CURRENT.
- `hdr-to-sdr-device`: [tests/baselines/media/c4b-static-and-device-evidence.txt](../tests/baselines/media/c4b-static-and-device-evidence.txt) — HDR-to-SDR production, device-and-runtime-evidence, SEALED.
- `hdr-to-sdr-production`: [tests/baselines/media/hdr-to-sdr-production.json](../tests/baselines/media/hdr-to-sdr-production.json) — HDR-to-SDR production, sealed-manifest, SEALED.
- `hdr-to-sdr-report`: [docs/hdr-to-sdr-validation.md](../docs/hdr-to-sdr-validation.md) — HDR-to-SDR production, production-report, SEALED.
- `hdr-to-sdr-runtime`: [tests/baselines/media/c4b-system-evidence.txt](../tests/baselines/media/c4b-system-evidence.txt) — HDR-to-SDR production, observed-system-evidence, SEALED.
- `media-compatibility-report`: [docs/media-compatibility-results.md](../docs/media-compatibility-results.md) — Real-media compatibility, compatibility-report, QUALIFIED.
- `pq-reference`: [tests/baselines/media/post-polarity-v2.json](../tests/baselines/media/post-polarity-v2.json) — PQ pixel reference, qualified-baseline-manifest, QUALIFIED.
- `real-media-corpus`: [tests/corpus/real-media-v1.json](../tests/corpus/real-media-v1.json) — Real-media compatibility, reviewed-real-media-corpus, QUALIFIED.
