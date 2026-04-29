# Debug investigation: Swift Package macOS v15 manifest failure

Date: 2026-04-29
Environment: macOS 26.4.1 arm64, Apple Swift 6.3, package `helper/ComputerUseHelper`

## Symptom

Expected: `swift build --package-path helper/ComputerUseHelper` builds the Swift helper scaffold.

Actual: SwiftPM fails while compiling `Package.swift`:

```text
/Users/thierry/Work/Sideprojects/computer-use/helper/ComputerUseHelper/Package.swift:7:17: error: reference to member 'v15' cannot be resolved without a contextual type
 7 |         .macOS(.v15)
   |                 `- error: reference to member 'v15' cannot be resolved without a contextual type
```

Scope: helper manifest only; Rust workspace tests passed before this failure.

## Reproduction

Command:

```bash
swift build --package-path helper/ComputerUseHelper
```

Observed failure: 1/1 runs before fix with the manifest error above.

## Investigation log

### 2026-04-29 — Hypothesis 1

Hypothesis: the installed SwiftPM `PackageDescription` API does not expose a typed `.v15` macOS enum case in this manifest context, even though the SDK/host is newer. SwiftPM supports string-based platform versions, so `.macOS("15.0")` should express the same minimum target without relying on the missing enum case.

Prediction: replacing `.macOS(.v15)` with `.macOS("15.0")` will allow manifest compilation to progress beyond this error.

### 2026-04-29 — Experiment 1 result

Change tested: replaced `.macOS(.v15)` with `.macOS("15.0")`.

Observed: the original `.v15` manifest error disappeared, but manifest compilation now fails during link:

```text
Undefined symbols for architecture arm64:
  "PackageDescription.Package.__allocating_init(name: Swift.String, defaultLocalization: PackageDescription.LanguageTag?, platforms: [PackageDescription.SupportedPlatform]?, pkgConfig: Swift.String?, providers: [PackageDescription.SystemPackageProvider]?, products: [PackageDescription.Product], dependencies: [PackageDescription.Package.Dependency], targets: [PackageDescription.Target], swiftLanguageVersions: [PackageDescription.SwiftVersion]?, cLanguageStandard: PackageDescription.CLanguageStandard?, cxxLanguageStandard: PackageDescription.CXXLanguageStandard?) -> PackageDescription.Package"
```

Conclusion: hypothesis 1 was partially confirmed for the `.v15` symptom, but there is a second manifest/API compatibility issue.

### 2026-04-29 — Hypothesis 2

Hypothesis: `// swift-tools-version: 6.0` selects a PackageDescription initializer shape that is not available in the active Command Line Tools manifest runtime. The installed toolchain reports Swift 6.3, but the manifest compile command links against `/Library/Developer/CommandLineTools/usr/lib/swift/pm/ManifestAPI`, and that runtime is missing the package initializer symbol selected by tools-version 6.0.

Prediction: lowering only the manifest tools version to `5.10` will select a compatible PackageDescription API while still allowing the simple executable package to build.

### 2026-04-29 — Experiment 2 result

Change tested: lowered `// swift-tools-version: 6.0` to `5.10`.

Observed: prediction was false. The same undefined `PackageDescription.Package.__allocating_init(...)` link error remains.

Additional environment checks: even a fresh `swift package init --type executable` package fails to build under the active Command Line Tools with PackageDescription API errors (`extra argument 'swiftLanguageModes' in call`). A hand-written minimal SwiftPM executable manifest using tools-version 5.9 also fails with the same undefined `PackageDescription.Package.__allocating_init(...)` symbol. This indicates a broader SwiftPM/CLT mismatch, not this repository's manifest.

### 2026-04-29 — Helper source compile check

Command:

```bash
swiftc -target arm64-apple-macosx15.0 helper/ComputerUseHelper/Sources/ComputerUseHelper/main.swift -o /tmp/ComputerUseHelper-test
```

Observed source error:

```text
error: missing argument for parameter #2 in call
fputs("{\"success\":false,\"error\":{\"code\":\"encode_error\",\"message\":\"")
```

Hypothesis 3: the helper source itself has invalid Swift calls because `fputs` requires both a string and a `FILE *` destination. Adding `stderr` as the second argument should fix this source-level error, independently of the SwiftPM manifest issue.

Prediction: after adding `stderr` to the three `fputs` calls, direct `swiftc` compilation will progress beyond the source error.

## Root cause

Two issues were identified:

1. Repository source issue: helper `main.swift` called `fputs` without the required `stderr`/`FILE *` argument.
2. Environment/toolchain issue: active Command Line Tools SwiftPM manifest handling is inconsistent; fresh SwiftPM packages fail too, so `swift build --package-path helper/ComputerUseHelper` is blocked by the host CLT installation after repository source errors are addressed.

## Fix plan

- Keep `.macOS("15.0")` because it resolved the unavailable `.v15` enum case.
- Add `stderr` to the helper `fputs` calls.
- Keep tools-version at `5.10` for now because `6.0`/generated `6.3` manifests are not supported by the active PackageDescription runtime.

Rollback plan: restore tools-version 6.0 after the host CLT/Xcode installation is corrected if SwiftPM validation requires it.

## Verification

Direct source compile passed after fixing `fputs`:

```bash
swiftc -target arm64-apple-macosx15.0 helper/ComputerUseHelper/Sources/ComputerUseHelper/main.swift -o /tmp/ComputerUseHelper-test && /tmp/ComputerUseHelper-test status | head -20
```

Repeatable helper-source validation script also passed:

```bash
scripts/build-helper-swiftc.sh /tmp/computer-use-helper-build && /tmp/computer-use-helper-build/ComputerUseHelper status | head -20
```

Output:

```json
{
  "data" : {
    "accessibilityTrusted" : true,
    "screenCapturePreflight" : false
  },
  "success" : true
}
```

SwiftPM build remains blocked by the host CLT mismatch:

```bash
swift build --package-path helper/ComputerUseHelper
```

Still fails with:

```text
Undefined symbols for architecture arm64:
  "PackageDescription.Package.__allocating_init(name: Swift.String, defaultLocalization: PackageDescription.LanguageTag?, platforms: [PackageDescription.SupportedPlatform]?, pkgConfig: Swift.String?, providers: [PackageDescription.SystemPackageProvider]?, products: [PackageDescription.Product], dependencies: [PackageDescription.Package.Dependency], targets: [PackageDescription.Target], swiftLanguageVersions: [PackageDescription.SwiftVersion]?, cLanguageStandard: PackageDescription.CLanguageStandard?, cxxLanguageStandard: PackageDescription.CXXLanguageStandard?) -> PackageDescription.Package"
```
