# Wave 28: Bink playback fixture, not Scarlett ABI

25 original guest operations under `xenora_bink_fixture.dll` use the Wave 16
container parser. OpenMemory accepts only bounded standalone container bytes
from guest memory. Handles are opaque. All packet copies are compressed bytes,
not decoded pixels or PCM. The worker API is a deterministic deferred packet
inspection queue, not actual parallel decoding. Volume is metadata only.
The runtime owns its allocations, uses the guest clock, and refuses close or
seek while a packet job is pending. No external SDK, proprietary executable,
DRM, host file callbacks or sound system is used.

| Native import | Fixture functionality / limitation |
|---|---|
| BinkOpenWithOptions | OpenMemory parses container only; no native options |
| BinkClose | Close |
| BinkDoFrame | InspectFrame, no decode |
| BinkDoFrameAsyncMulti | SubmitPacketJob, no decode |
| BinkDoFrameAsyncWait | WaitPacketJob, no decode |
| BinkFreeGlobals | FreeGlobals refuses live objects |
| BinkGetFrameBuffersInfo | PacketInfo, not frame planes |
| BinkGetKeyFrame | GetKeyFrame, zero-based fixture |
| BinkGetPlatformInfo | PlatformInfo, fixture capabilities only |
| BinkGoto | Goto, keyframe index, no predictive decode |
| BinkNextFrame | NextFrame |
| BinkPause | Pause |
| BinkRegisterFrameBuffers | RegisterPacketBuffer, compressed data only |
| BinkRequestStopAsyncThreadsMulti | RequestStopWorkers |
| BinkSetMemory | Unsupported custom allocator ABI |
| BinkSetOSFileCallbacks | Unsupported custom I/O callback ABI |
| BinkSetSoundSystem | Unsupported audio device callback ABI |
| BinkSetVolume | SetVolume metadata only |
| BinkSetWillLoop | SetWillLoop |
| BinkShouldSkip | ShouldSkip presentation timing |
| BinkStartAsyncThread | StartWorker logical worker |
| BinkWait | Wait |
| BinkWaitStopAsyncThreadsMulti | JoinWorkers |

Public vendor overview: https://www.radgametools.com/binksdk.htm
Public vendor history: https://www.radgametools.com/bnkhist.htm
These references establish general feature names, not console signatures.
All 23 Bink2Scarlett imports remain unresolved. Do not alias them to this fixture.
