# Wave 19: GameInput v0, empty-device runtime

Public header: https://github.com/microsoftconnect/GameInput/blob/main/include/v0/GameInput.h
Factory: https://learn.microsoft.com/en-us/gaming/gdk/docs/reference/input/gameinput/functions/gameinputcreate
Public PC export evidence: https://strontic.github.io/xcyclopedia/library/GameInput.dll-5EEEAFB2E68864EDD6A5EA974F73FD13.html

The factory exposes a bounded v0 COM singleton, monotonic microsecond timestamps,
empty-device polling, callback registration/stop/removal and focus policy state.
No physical devices are enumerated, and no input events are generated. Dispatcher,
OEM support, aggregate devices and foreign object paths remain partial/unsupported.
The 22 methods are private guest-callable vtable entries, not 22 missing DLL imports.
The named export is registered by default. The optional --legacy-ordinal flag maps
PC ordinal 1 to the named factory only for independently verified legacy fixtures.
Neither the PC export evidence nor the public header proves a Scarlett ordinal ABI.

Legacy PC ordinal mapping enabled: False.
