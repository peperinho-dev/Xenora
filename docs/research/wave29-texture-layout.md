# Wave 29: linear texture upload fixture

Independent 2D single-plane DXGI layout and guest pack/unpack helpers. Supports
selected uncompressed formats and BC1 through BC7. Uses 256-byte row pitch and
512-byte placement alignment, as documented at:
https://learn.microsoft.com/en-us/windows/win32/direct3d12/upload-and-readback-of-texture-data

The fixture deliberately reserves complete padded rows, including the last row;
it is not a byte-for-byte GetCopyableFootprints implementation. No Xbox tile
swizzle, mip tails, planar/depth-stencil, 3D, multisampling or XG ABI is claimed.
Limits: 64 MiB per representation, 2048 subresources, 256 array layers.

Private module xenora_texture_layout_fixture.dll. Descriptor: five little-endian
u32 values (DXGI format, width, height, layers, mip count). LayoutInfo outputs
three u64 (count, tight size, padded size). SubresourceInfo outputs seven u64
(width, height, block rows, logical row bytes, padded pitch, padded offset,
tight offset). Pack/Unpack arguments: descriptor, source, exact source bytes,
destination, destination capacity. HRESULT return. No console aliases.
