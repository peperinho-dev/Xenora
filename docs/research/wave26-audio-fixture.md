# Wave 26: synthetic guest audio HAL foundation

This is an original fixture ABI under xenora_audio_fixture.dll, not a native Xbox API.
19 service operations exercise heap ownership, allocation and shape-context bookkeeping,
relative address mapping, bounded PCM command results, stream activation and teardown,
and a stateful two-tap per-channel PCM filter with saturating Q15 gain. Queues execute
synchronously; no worker thread, hardware APU, XMA decoder, real audio output, or actual
Xbox SHAPE layout is implemented. APU offsets are fixture-relative, not physical or GPU
addresses. Free removes allocation metadata, not mappings within the backing heap;
freed offsets can be reused. All allocations and queue lengths are bounded.

Public reference for motivation, not signatures:
https://learn.microsoft.com/en-us/xbox/gdk/docs/reference/errorcodes
Microsoft documents queue-full and deactivate-before-disconnect conditions. The fixture
uses its own HRESULTs, object representations and signatures. The 19 unresolved native
exports in AcpHal.dll, chad.dll and xapu.dll remain unbound. The fixture does not
establish compatibility with those libraries. No proprietary SDK inputs are required.

Validation: cargo test --locked -p xenora-loader --lib wave26_
Validation: cargo test --locked -p xenora-loader --test runtime_file_types wave26_
