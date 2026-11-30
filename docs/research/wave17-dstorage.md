# Wave 17: DirectStorage identity and uncompressed queue foundation

Microsoft documents DStorageGetFactory(REFIID, void **) for Xbox Series.
This patch registers one partial named export in XCRDAPI.dll. Only the standard
IUnknown IID is accepted. The singleton supports QueryInterface, AddRef and
Release; unknown interfaces receive E_NOINTERFACE with a null output.
No console-specific factory interface is claimed usable. The internal FIFO
supports bounded copy requests, cancellation masks and per-request completion;
it is not yet exposed as IDStorageQueueX. No host filesystem, decryption,
compression, GPU destinations or real title behavior is claimed.

References:
- https://learn.microsoft.com/en-us/gaming/gdk/docs/reference/system/dstorage/functions/dstoragegetfactory
- https://learn.microsoft.com/en-us/gaming/gdk/docs/features/console/storage/directstorage/directstorage-overview

Validation: cargo test --locked -p xenora-loader --lib wave17_
Validation: cargo test --locked -p xenora-loader --test runtime_file_types wave17_
