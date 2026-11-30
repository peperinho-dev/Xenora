# Wave 21: bounded FH4 frame personality

Reference: Microsoft C++ team, Making C++ Exception Handling Smaller On x64:
https://devblogs.microsoft.com/cppblog/making-cpp-exception-handling-smaller-x64/

This original implementation validates the compressed metadata and returns
ExceptionContinueSearch only for action-free ordinary frames. Synthetic
fixtures exercise encoding widths, map bounds, state transitions and return
registers. Catch selection, separated functions, noexcept, active cleanup,
class throws and exception-object lifetime are outside this slice.
The import is partial, not a complete implementation of the MSVC runtime.
