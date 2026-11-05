# Documentation index

Start with the [project README](../README.md) for a quick introduction. Current
usage and support contracts describe the source tree; retained validation
records describe only their recorded builds, inputs and hardware. A historical
pass does not qualify a later binary or another device.

## Usage and supported behavior

| Document | Purpose |
| --- | --- |
| [GUI guide](gui.md) | File selection, MP4/MKV output, appearance controls, preview, cancellation and troubleshooting. |
| [Release packages](releases.md) | Installation, date-tagged releases, package recipes and platform verification. |
| [Production support](production-support.md) | Generated support states, conditions and exact scenario scope. |
| [Codecs](codecs.md) | Video codecs, container selection, output depth and media admission. |
| [Fonts](fonts.md) | Font resolution, proportional/monospaced glyphs, geometry and diagnostics. |
| [Audio](audio.md) | Target-container packet copy, timestamps, audio policy and ownership. |

## Development and maintenance

| Document | Purpose |
| --- | --- |
| [Architecture](architecture.md) | Module boundaries, frame/resource ownership and CPU/GPU data flow. |
| [Automatic planner](auto-planner.md) | Capability probes, policy, path selection and initialization fallback. |
| [Failure semantics](failure-semantics.md) | Cancellation, root errors, staging, atomic commit and resource cleanup. |
| [Testing](testing.md) | Portable checks, software prerequisites, hardware tests and evidence retention. |
| [Former implementation inventory](legacy-feature-parity.md) | Differences from the former C# implementation and acceptance boundaries. |

## Color and pixel references

| Document | Purpose |
| --- | --- |
| [Color semantics](color-semantics.md) | Color metadata interpretation, provenance and conflicts. |
| [P010](p010.md) | Ten-bit frame layout and processing rules. |
| [PQ reference](hdr-pq-semantics.md) | CPU/GPU mathematical reference for PQ interpretation and ASCII rendering. |
| [Tone mapping](tone-mapping.md) | Fixed-policy HDR-to-SDR reference and production limits. |
| [Gamut conversion](gamut-mapping.md) | BT.2020-to-BT.709 conversion, target limiting and retained method decisions. |
| [Numerical qualification](numerical-qualification.md) | Precision contracts, numerical evidence and historical failed diagnostics. |

## Validation procedures and retained records

| Document | Purpose |
| --- | --- |
| [Compatibility corpus](compatibility-corpus.md) | Reproducible inputs, scenario runner and result interpretation. |
| [Portability testing](portability-testing.md) | Toolchain/driver comparisons and stack-scoped qualification. |
| [Reliability testing](reliability-testing.md) | Long-run evidence, bounded resources and single-job scope. |
| [Host-transfer baseline](cpu-validation.md) | Historical Intel hardware-media baseline using host frames. |
| [Real-media results](media-compatibility-results.md) | Recorded media compatibility outcomes and strict-oracle limitations. |
| [HDR-to-SDR validation](hdr-to-sdr-validation.md) | Recorded production matrix, faults, resources and performance. |

Fixture recipes and license details stay beside their files in `tests/` and
`third_party/`. Distribution obligations are described in
[third-party notices](../THIRD_PARTY_NOTICES.md); the project source license is
[MIT](../LICENSE).
