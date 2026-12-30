# Easy Coding Standard - Development Repository

Source for [Symplify EasyCodingStandard (ECS)](https://github.com/easy-coding-standard/ecs). Code here is scoped, downgraded and deployed to [easy-coding-standard/ecs](https://github.com/easy-coding-standard/ecs), the package `composer require symplify/easy-coding-standard` installs.

- **Using ECS?** See the [user documentation](build/target-repository/README.md).
- **Contributing?** Read on.

Requires PHP `>=8.4`.

```bash
composer install

composer test         # PHPUnit tests
composer lint         # phpstan + rector dry-run + check-cs
composer lint.fix     # auto-fix rector + coding standard
```

Please make sure `composer lint` and `composer test` pass before sending a pull request.

[`--blink` mode](docs/blink.md) runs the bundled blink binary, built from [`rust/`](rust), instead of the PHP engine - out of the box, no Rust toolchain needed.

Fixing Symfony `src`, 13,852 files, without the `php -l` check of fixed files, from the [ECS 13.4.0 release](https://github.com/ecsphp/ecs/releases/tag/13.4.0):

| engine | time | peak memory |
| --- | ---: | ---: |
| PHP | 490.0 s | 1,141 MB |
| Go, before 13.4 | 9.1 s | 1,789 MB |
| **Rust, since 13.4** | **3.3 s** | **85 MB** |

Speed, memory, build time and binary size of the engines: [docs/ports.md](docs/ports.md).

If every rule in `ecs.php` is available in ecs-rust, a plain `vendor/bin/ecs check` runs blink instead of the PHP engine automatically - no `--blink` needed. Otherwise it falls back to PHP. Use `--no-blink` to force the PHP engine, e.g. to compare the speed.

## Parity

Rules ecs-rust runs natively, per source. Regenerate with `rust/bin/rule-parity.sh`; CI fails when the table is stale or a rule is missing.

<!-- parity-counts:start -->
| source | rules | in ecs-rust | coverage |
|---|---:|---:|---:|
| PHP-CS-Fixer | 282 | 282 | 100% |
| Symplify | 35 | 35 | 100% |
| PHP_CodeSniffer | 203 | 203 | 100% |
| slevomat | 132 | 132 | 100% |
| **total** | **652** | **652** | **100%** |
<!-- parity-counts:end -->

Fixed output compared with the PHP engine, on a real project: the number of files where the result differs. Measured with [`rust/parity/run.sh`](rust/parity) at `0b50b633` (2026-12-25); CI allows 0.

| corpus | files | ecs-rust differs |
|---|---:|---:|
| rectorphp/rector-src | 1,527 | 0 |
