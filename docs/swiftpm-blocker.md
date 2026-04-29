# SwiftPM blocker: helper validation uses direct swiftc

Date documented: 2026-04-29  
Host observed: macOS 26.4.1 arm64, Apple Swift 6.3

## Summary

The Swift helper source builds with direct `swiftc`, but SwiftPM is currently blocked on this host by a Command Line Tools / `PackageDescription` manifest-runtime mismatch. Until the host toolchain is fixed, helper validation intentionally uses:

```bash
scripts/build-helper-swiftc.sh
```

Do not replace this with a required `swift build --package-path helper/ComputerUseHelper` quality gate until SwiftPM works again on the host.

## Current supported helper build

```bash
scripts/build-helper-swiftc.sh
```

Default output:

```text
target/helper/ComputerUseHelper
```

The script compiles all Swift sources under:

```text
helper/ComputerUseHelper/Sources/ComputerUseHelper/
```

with target:

```text
arm64-apple-macosx15.0
```

## SwiftPM symptom

`swift build --package-path helper/ComputerUseHelper` fails while compiling/linking the package manifest. Earlier observed failures included:

```text
Package.swift:7:17: error: reference to member 'v15' cannot be resolved without a contextual type
```

After switching the manifest to `.macOS("15.0")`, the host still failed with a PackageDescription symbol mismatch similar to:

```text
Undefined symbols for architecture arm64:
  "PackageDescription.Package.__allocating_init(...)"
```

Fresh minimal SwiftPM packages also failed on the same host, which indicates a local Command Line Tools / SwiftPM manifest-runtime issue rather than a helper source issue.

## Repository decisions

- Keep `helper/ComputerUseHelper/Package.swift` present for future SwiftPM use.
- Keep direct helper validation in `scripts/build-helper-swiftc.sh` and `scripts/quality.sh`.
- Keep macOS target at 15.0.
- Revisit SwiftPM only after the host CLT/Xcode installation is repaired.

## Verification command

```bash
scripts/build-helper-swiftc.sh && target/helper/ComputerUseHelper status
```

Expected JSON shape:

```json
{
  "success": true,
  "data": {
    "accessibilityTrusted": true,
    "screenCapturePreflight": true
  }
}
```

The boolean values depend on local macOS permissions.
