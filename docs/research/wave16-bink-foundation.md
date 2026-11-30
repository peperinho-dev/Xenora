# Wave 16: Bink foundation, not Scarlett DLL coverage

Implements standalone Bink 1/2 container indexing for a bounded revision subset,
audio/video packet separation, keyframe lookup, rational frame timestamps,
playback cursor pause/resume/seek/loop and generation tracking. Original
synthetic packets test framing only; they are not valid compressed videos.

The public container description and RAD product documentation do not specify
all 23 Scarlett export signatures or the guest object/frame-buffer layout.
No export is registered by this wave. No decoded frame is claimed. The 23
Bink2Scarlett gaps remain open. Integrate an independently validated compatible
codec and guest ABI before exposing the real DLL name. No proprietary SDK data
or unauthorized copies are required by the tests.

References:
- https://wiki.multimedia.cx/index.php/Bink_Container
- https://ffmpeg.org/doxygen/trunk/libavformat_2bink_8c_source.html
- https://www.radgametools.com/binksdk.htm

Validation: cargo test --locked -p xenora-loader --lib wave16_
