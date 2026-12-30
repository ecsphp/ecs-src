# Engines and ports

ECS has three engines that run the same rules and are checked for the same output:

| engine | source | role |
| --- | --- | --- |
| ECS (PHP) | [`src/`](../src) | the reference, runs any rule |
| ecs-rust | [`rust/`](../rust) | shipped in `bin/blink-<platform>`, used by [`--blink`](blink.md) |
| ecs-go | [`blink/`](../blink) | no longer shipped, parity reference and custom fixers |

ecs-rust replaced ecs-go in the release on 2026-12-23 ([#482](https://github.com/easy-coding-standard/ecs-src/pull/482)).

All local numbers are from one laptop with 24 threads, also used for other work at the time, so read them as rough. Measured on 2026-12-29.

## Speed and memory

Fixing a fresh clone of symfony/symfony `src`, Xdebug off:

| engine | time | peak memory |
| --- | ---: | ---: |
| ECS (PHP) | 490.0 s | 1,141 MB |
| ecs-go | 9.1 s | 1,789 MB |
| **ecs-rust** | **3.3 s** | **85 MB** |

13,852 PHP files at `90c2dd6c`, 9,203 of them changed by each engine. Median of 3 runs, which ranged from 384 to 539 s, 6.4 to 13.7 s and 3.1 to 5.2 s. The sets are `psr12`, `perCs`, `common`, `standaloneLine` and `cleanCode`.

Memory is the peak of the whole process tree, PHP workers included. Reproduce with [`bench/engines.sh`](../bench/engines.sh).

### Last ecs-go release against ecs-rust

The whole `vendor/bin/ecs check` on Mautic, PHP start and config included. ECS 13.3.28 is the last tag with ecs-go, ecs-rust is `dev-main` at `d49c5b9f`. Measured on 2026-12-30:

| | 13.3.28, ecs-go | `dev-main`, ecs-rust |
| --- | ---: | ---: |
| clean check, median of 9 | 1.68 s (1.61 - 2.84) | 1.01 s (0.54 - 2.80) |
| clean check, CPU | 11.8 s | 6.6 s |
| clean check, peak memory | 203 MB | 242 MB |
| check, 500 broken files, median of 7 | 1.77 s (1.67 - 1.88) | 0.59 s (0.57 - 0.61) |
| check, 500 broken files, CPU | 12.7 s | 7.4 s |
| check, 500 broken files, peak memory | 419 MB | 282 MB |
| `--fix`, 500 broken files, median of 4 | 3.56 s (3.25 - 11.79) | 1.28 s (1.25 - 2.39) |
| `--fix`, 500 broken files, CPU | 49.4 s | 22.3 s |
| `--fix`, 500 broken files, peak memory | 961 MB | 721 MB |

Both engines read the same 4,875 PHP files with 633,373 lines, 531,805 of them not blank, at `55d79495`. The footer says 5,071 files, as it also counts 196 skipped ones. Spacing was broken on purpose in 500 files; both engines reported the same 499 with the same findings, and fixed them to the same code.

Other work on the machine slowed some runs, the clean check of ecs-rust the most. Memory is the sampled sum over the process tree, so shared pages count more than once; `--fix` includes the `php -l` processes. The two versions also differ in more than the language, e.g. in the guard below.

### The `php -l` guard

The table leaves out the guard that `--blink --fix` has on top: each fixed file is checked with `php -l` before it is written. That starts PHP once per fixed file, about 9,000 times here, and takes most of the time when many files need fixing. On a clean project it costs nothing.

| `--fix` on symfony `src`, single runs under load | without the guard | with the guard |
| --- | ---: | ---: |
| ecs-rust | 3.2 s | 84 - 125 s |
| ecs-go | 6.3 s | 89 - 208 s |

One `php -l` took 0.05 - 0.07 s, `php -n -l`, which skips `php.ini` and extensions, 0.01 s. The guard uses `-n` since December 2026. The whole `ecs check --blink --fix` with ecs-rust, on a machine with other work running:

| | `php -l`, 1 run | `php -n -l`, median of 3 |
| --- | ---: | ---: |
| symfony `src`, 9,189 of 13,836 files fixed | 81.3 s | 17.5 s |
| laravel `src`, 1,312 of 1,767 files fixed | 14.0 s | 3.7 s |

## Build time

| local build | ecs-go | ecs-rust, fat LTO |
| --- | ---: | ---: |
| empty cache | 13.6 s | 231.6 s |
| after a change in one rule | 14.8 s | 255.1 s, 6.3 s without LTO |

| release in CI, before the changes of the `dist` profile | ecs-go | ecs-rust |
| --- | ---: | ---: |
| build | 92 s, all 6 platforms in one job, UPX included | 107 - 663 s per platform, in parallel |
| whole release, binaries rebuilt | ~3 min | ~13 - 21 min |
| whole release, binaries reused | ~1 - 1.5 min | ~2 min |

The macOS builds are the slowest ones, 265 - 663 s.

### Rust build profiles

`rust/Cargo.toml` has two profiles since [#515](https://github.com/easy-coding-standard/ecs-src/pull/515): `cargo build --release` for daily work and CI, `cargo build --profile dist` for the shipped binaries. What the settings cost, with the binary checking symfony `src`, median of 5 runs:

| LTO, codegen units | clean build | after a change in one rule | size | run, wall | run, CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| fat, 1 | 232 s | 255 s | 8.5 MB | 5.3 s | 105 s |
| thin, 16 | 81 s | - | 9.4 MB | 6.5 s | 126 s |
| off, 16 | 57 s | - | 8.7 MB | 14.0 s | 192 s |
| off, 256, incremental | 55 s | 6.3 s | 8.3 MB | 14.4 s | 222 s |

The `dist` profile uses thin LTO with 16 units and `panic = "abort"` since [#518](https://github.com/easy-coding-standard/ecs-src/pull/518) and [#519](https://github.com/easy-coding-standard/ecs-src/pull/519). Against fat LTO with 1 unit, both with `panic = "abort"`, on the linux-amd64 binaries that CI built:

| | fat LTO, 1 unit | thin LTO, 16 units |
| --- | ---: | ---: |
| CI build | 133 s | 59 s |
| size | 8.58 MB | 9.19 MB |
| size, UPX | 2.74 MB | 2.72 MB |
| check, already fixed code, wall | 0.96 s | 0.99 s |
| check, already fixed code, CPU | 21.4 s | 22.2 s |
| check, code with many issues, wall | 1.90 s | 1.91 s |
| check, code with many issues, CPU | 33.7 s | 34.7 s |

So the binary uses 3 - 4 % more CPU and builds in less than half of the time. Checked 7 Symfony components, 3,308 files, in 24 and 12 alternating pairs of runs. The CI builds are one run each.

`opt-level = 2` was tried in [#517](https://github.com/easy-coding-standard/ecs-src/pull/517) and dropped: 14 % more CPU for builds that were only slightly faster.

## Binary size

As shipped. The last ecs-go release against the ecs-rust one of 2026-12-27, before the changes of the `dist` profile; Linux binaries are compressed with UPX.

UPX is gone since [#540](https://github.com/easy-coding-standard/ecs-src/pull/540), as unpacking added about 350 ms to every start: linux-amd64 now has 9.19 MB and linux-arm64 7.87 MB.

| platform | ecs-go | ecs-rust | change |
| --- | ---: | ---: | ---: |
| linux-amd64 | 3.26 MB | 2.79 MB | -14 % |
| linux-arm64 | 2.75 MB | 2.37 MB | -14 % |
| darwin-amd64 | 10.96 MB | 7.63 MB | -30 % |
| darwin-arm64 | 10.37 MB | 7.35 MB | -29 % |
| windows-amd64 | 11.11 MB | 8.94 MB | -20 % |
| windows-arm64 | 10.30 MB | 8.17 MB | -21 % |
| **total** | **48.75 MB** | **37.26 MB** | **-24 %** |
