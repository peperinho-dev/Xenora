# Wave 27: CPU reference BVH

Original, bounded AABB hierarchy with deterministic 30/63-bit Morton ordering,
median splits, overlap queries, prebuild size estimates, copies, and batched
build/rehydration. The XBVH format stores primitive bounds, not hardware nodes.
No D3D12 device, command list, Metal acceleration structure, GPU dispatch, or
XboxBvhBuilder.dll export is implemented here. The public Xbox sample describes
a distinct device creation API: https://learn.microsoft.com/en-us/samples/microsoft/xbox-gdk-samples/simpledeviceandswapchain/ .
This backend is for synthetic/reference tests and does not assume binary
compatibility with the console. Size estimates are fixture-only. Limits: 65536
primitives total per batch, 16 structures. No commercial binaries needed.

Validation: `cargo test --locked -p xenora-loader --lib wave27_`
