# Wave 36: Bink allocation and multi-worker lifecycle

Native-name partial registrations for BinkSetMemory, BinkUtilMalloc, BinkUtilFree,
BinkRequestStopAsyncThreadsMulti and BinkWaitStopAsyncThreadsMulti. Default utility
allocations are owned by the guest heap; custom callbacks execute via the guest
callback dispatcher. Live allocations forbid allocator replacement and global reset.
The multi-worker path validates a bounded unique ID list before changing the pool.
The pointer/count order and return conventions of the multi variants are an experimental
hypothesis, not verified Scarlett ABI. The desktop export decorations establish two
arguments, not their complete types. No movie handles, decoding or playback success
are fabricated. Only three names are baseline gaps. This is not a commercial boot claim.

Public interface references (desktop evidence):
- https://github.com/dimhotepus/Bink-1-and-2-async-media-player/blob/master/bink2w/bink2w.cc
- https://github.com/drdaxxy/bink2-libass/blob/master/bink2-libass/bink2w32.def
