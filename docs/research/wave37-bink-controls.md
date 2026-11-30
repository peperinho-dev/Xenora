# Wave 37: Bink playback controls

Seven experimental partial native-name registrations share Wave 28's container
state. Keyframe queries translate one-based indices and support inclusive and
exclusive previous/next/nearest queries. The pause, wait, loop, advance and
close paths reuse the validated cursor and job state. Unknown handles and invalid
operations halt rather than report success. NextFrame requires a current inspected
packet; this is a fixture boundary, not decoded video. Pause's return value and
no-key sentinel are hypotheses pending native ABI verification. No real HBINK
layout, movie open, video/audio decoder, native frame buffers or console conformance
is claimed. Native-name registration is not native movie playback support.

Public historical interface evidence:
- https://github.com/ioquake/jedi-outcast/blob/master/code/win32/bink.h
- https://www.radgametools.com/bnkhist.htm
