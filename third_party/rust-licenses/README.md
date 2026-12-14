# Locked Rust dependency license supplements

Git attributes disable line-ending conversion here so Windows checkouts preserve
upstream bytes and their fixed SHA-256 hashes. These supplements cover locked
crate archives that omit workspace-level license texts:

- `accesskit-0.25.2/`: accesskit 0.25.2 from commit
  `f3026222559c7f5f46d8f25cb7404de68eb149f0` shares identical license texts
  with accesskit_atspi_common 0.21.2,
  accesskit_consumer 0.39.3, accesskit_unix 0.24.2 and accesskit_windows 0.35.3,
  from [AccessKit/accesskit commit 6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8](https://github.com/AccessKit/accesskit/tree/6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8).
  These offer MIT or Apache-2.0; the Chromium BSD notice is retained too.
- `accesskit_winit-0.34.3/`: Apache-2.0 only, from the same AccessKit commit.
- `egui-0.38.0/`: ecolor, eframe, egui, egui-winit, egui_glow, emath and epaint
  0.38.0, MIT or Apache-2.0. License texts are copied from the official
  [0.38.0 crate commit 21a8dcf42b84f2e8cbdcfd8b2b414488535d0d67](https://github.com/emilk/egui/tree/21a8dcf42b84f2e8cbdcfd8b2b414488535d0d67).
- `profiling-1.0.18/`: MIT or Apache-2.0, from
  [aclysma/profiling commit 8271551172eb6fa4cba47369aedd93790c623df9](https://github.com/aclysma/profiling/tree/8271551172eb6fa4cba47369aedd93790c623df9).
- `clipboard-win-5.5.0/`: BSL-1.0, from
  [DoumanAsh/clipboard-win commit a71229f8eab05000491982a0e6b4b3e66b3e0c6c](https://github.com/DoumanAsh/clipboard-win/tree/a71229f8eab05000491982a0e6b4b3e66b3e0c6c).

The collector verifies exact crate names, versions, declarations, recorded VCS
identities and fixed text hashes. Changed dependencies require review; missing
licenses for any other crate still fail packaging. No network fetch occurs
while collecting notices. New atspi-proxies and zbus_xml releases include their
own license texts, so their old supplements have been removed.

The embedded epaint_default_fonts font notices come from the actual locked
crate, including Hack, Ubuntu, Noto Emoji, the emoji-icon font and egui-icons
attributions. Test fixture fonts and renderer-selected fonts are separate.
