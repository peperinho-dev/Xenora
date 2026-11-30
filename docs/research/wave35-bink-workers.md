# Wave 35: Bink worker lifecycle subset

Four native-name experimental registrations implement creation, stop, join and
cleanup of a bounded pool of idle host threads. The common single-worker
signatures are based on publicly visible third-party desktop interface evidence
(https://github.com/dimhotepus/Bink-1-and-2-async-media-player/blob/master/bink2w/bink2w.cc).
Vendor lifecycle context: https://www.radgametools.com/bnkhist.htm .
These are not verified Scarlett ABI contracts. Non-null affinity parameters
are rejected. No compressed packet or decode job is submitted to this pool;
no decode success, video pixels, audio playback or native movie handle is
fabricated. Multi-worker signatures remain unresolved. The baseline includes
StartAsyncThread and FreeGlobals; the two single-worker stop functions are
supporting exports outside that baseline. FFmpeg upstream explicitly does not
implement Bink2 video in its Bink demuxer. This is not a commercial boot claim.
