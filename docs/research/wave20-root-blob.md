# Wave 20: Desktop root signature serializer

Public desktop contract: https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-d3d12serializeversionedrootsignature
Container: https://llvm.org/docs/DirectX/DXContainer.html
Digest padding: https://microsoft.github.io/DirectXShaderCompiler/coverage/home/runner/work/DirectXShaderCompiler/DirectXShaderCompiler/lib/DxilHash/DxilHash.cpp.html

Only original root-signature descriptors in the Wave 18 subset are accepted.
The digest is a file checksum, not an authentication or security signature.
No shader validation or signing, no static samplers, and no Xbox export alias.
The five private vtable entries support blob lifetime and data access.
The public desktop export is marked partial. This adds zero Scarlett import coverage.
