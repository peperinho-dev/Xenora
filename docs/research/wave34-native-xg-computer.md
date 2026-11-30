# Wave 34: experimental XG computer and shared root-signature subset

Public API evidence: https://github.com/xcl-dev/xcl/blob/main/crates/xcl/src/hle/xg.rs
and https://github.com/xcl-dev/xcl/blob/main/HANDOFF.md . Microsoft public
root serializer contract: https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-d3d12serializeversionedrootsignature .
Original Rust implementation. Native-name registration is partial and the
XG structure and vtable evidence is third-party, not verified on an Xbox.
Only explicit linear 1D, single layer, single mip, single sample resources
are accepted. No tiled texture data or unsupported methods are fabricated.
The common root-signature export uses the existing Wave 20 codec and rejects
console-only flag bits rather than silently deleting them. No signing or
security bypass, no proprietary files, and no claim of commercial execution.
