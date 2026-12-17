# Native build pair on Rust 1.100.1, 2026-12-17

One bounded pair of native release builds on `aarch64-apple-darwin` produced equal exact executable bytes and an equal normalized archive. The packaging gate in `scripts/package-binary.py` passed. This is one pair on one host: it does not show that the earlier `build.reproducibility_mismatch` is fixed, and its cause remains `UNKNOWN`. It does not qualify or certify a release artifact; that belongs to #8.

| Pair | Exact executable bytes equal | Normalized archive bytes equal | Gate result |
| --- | --- | --- | --- |
| 1 (this run) | True | True | passed, exit code 0 |

| Binary | Size in archive (bytes) | SHA-256, build 1 and build 2 |
| --- | ---: | --- |
| `agent-router` | 27,394,848 | `bf110c59215ecd3aaa865fd108510ee51fa240fe9a461ecee2f1e7ade669dd66` |
| `router-sandbox-helper` | 619,192 | `2ef1d127c187682d9567a5a2d6c87d14bd1454d522f601beec2505fa2167d3cc` |

Archive SHA-256: `4a96dc9490bceccdc90e0bc10b92f8a6c4e3acb2abbe8c89748537610ab6a901`. Source archive SHA-256: `5344666d3ac0086b0f1826dff0acfd603e3d728e0ce4fcbe514a9164cb261e9b`.

## Inputs

- Source: `main` at `cebe06427be9cfb16e7942f8e5917eb20db5da4e` (PR #279 merged), exported with `package-core.py` (947 files).
- Packager: `scripts/package-binary.py` SHA-256 `0cfbb48d4eacf080ef770cc80e1cab553b33ef4de6f32a992c7a01a9ecd1e0f4`; `scripts/package-core.py` SHA-256 `c29dba68999c7ad5915783c64e2977e27ed65964e17e20cc40875c99c9447b13`.
- Toolchain: `cargo 1.100.1 (3acc79c0c 2026-11-05)`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5. Target `aarch64-apple-darwin`, features `claude,codex` for the CLI plus the helper.
- Host: macOS 26.5.1, SDK 26.5, Apple clang 21.0.0 (clang-2100.1.1.101), default Apple linker `ld-1267` (reported by `ld -v`, not intercepted during the builds).
- `CARGO_BUILD_JOBS=2`, injected into the build environment by a wrapper outside the repository, as in the 2026-10-07 campaign. The packager itself does not set it.

## Commands

```sh
python3.11 scripts/package-core.py --strict-licenses --output "$TMPDIR/b136out/agent-router-core.tar.gz"
cargo fetch --locked
python3.11 -I pair_wrapper.py scripts/package-binary.py \
  --source-archive "$TMPDIR/b136out/agent-router-core.tar.gz" \
  --source-sha256 5344666d3ac0086b0f1826dff0acfd603e3d728e0ce4fcbe514a9164cb261e9b \
  --target aarch64-apple-darwin \
  --output "$TMPDIR/b136out/agent-router-aarch64-apple-darwin.tar.gz" \
  --diagnostics-dir "$TMPDIR/b136out/diag"
```

`pair_wrapper.py` loads the packager unchanged and wraps `run_bounded_process` to add `CARGO_BUILD_JOBS=2` to the environment. One packager invocation runs the two builds of a pair.

## Comparison with the 2026-10-07 campaign

| | 2026-10-07 | This run |
| --- | --- | --- |
| Source | historical export `f378afad4f58...` | `main` `cebe06427be9...` |
| Rust/Cargo | 1.85.1 | 1.100.1 |
| Pairs | 2 (4 builds) | 1 (2 builds) |
| `agent-router` size | 20,866,368 bytes | 27,394,848 bytes |
| `router-sandbox-helper` size | 534,528 bytes | 619,192 bytes |
| Result | all equal | equal |

Binary hashes and sizes differ from the earlier campaign because the source and toolchain differ; they are not comparable as a delta. The first build finished about 3 minutes after the source export and the second about 2 minutes later (report file times, not a measured per-build duration).

## Not verified

- The original mismatch was not reproduced and its cause is still `UNKNOWN`. One matching pair is weak evidence: the earlier failure also appeared once in a diagnostic series that later matched.
- Actual linker arguments, the Mach-O section map and the signature slots were not captured for this run, and the build directory was cleaned by the packager. The retained diagnostics (`run-1.json`, `run-2.json`, raw logs) stay in `$TMPDIR/b136out/diag` and contain local paths, so they are not published.
- No second pair, no Linux or Docker build, no runtime behavior test and no release qualification.
- The cargo registry cache was filled with `cargo fetch --locked` beforehand; the builds themselves ran offline against the vendored tree.
