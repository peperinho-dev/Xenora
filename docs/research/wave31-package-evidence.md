# Wave 31: package import evidence

This tool wraps the current CLI's static PE probe for explicitly supplied,
independently authored or otherwise authorized test images. It records each
image separately and aggregates missing registry keys without conflating
unique keys, IAT slots, delayed imports or package binding.

Example (substitute your own authorized test fixtures):

```sh
python3 scripts/audit/package_boot.py --self-test
python3 scripts/audit/package_boot.py --pe /path/to/test.exe --package /path/to/test.dll
```

Use `--run` to request a bounded startup experiment for that explicit package.
Evidence stays under `artifacts/`; never publish proprietary binaries or logs.
The static probe cannot establish dependency admission, ABI conformance,
initialization, successful guest execution or frame presentation. No new
Scarlett registrations are added by this wave.
