# Wave 32: native XG boundary and import binding diagnostics

Register `xg_xs.dll!XGSuggestSwizzleMode` as partial for the single-sample,
ordinary 1D, uncompressed, linear subset only. The three-argument interface is
shown in the public DirectXTex discussion:
https://github.com/microsoft/DirectXTex/issues/498
The x64 descriptor shape and 1D `0x100` convention are independently reported
in https://github.com/xcl-dev/xcl/blob/main/crates/xcl/src/hle/xg.rs . That source
explicitly describes the suggestion implementation as inferred, not verified
against a console export. This implementation is therefore experimental,
limited to that subset, and not certified native ABI conformance.

No 2D/3D tiling guess, compression, fake GPU data or unknown-success fallback.
Failure leaves the output unchanged. Descriptor/output overlap at Layout is
supported. `XGCreateTextureComputer` and other remaining imports are not bound.

Rust standalone image binding now records every missing IAT entry before
returning the original first missing-import error. The IAT stays unmodified
when a missing import is found. Package binding already has its separate
missing-slot report. These diagnostics do not make unsupported imports usable.
