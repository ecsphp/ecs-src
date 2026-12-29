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

[`--blink` mode](docs/blink.md) runs the bundled blink binary, built from [`rust/`](rust), instead of the PHP engine - out of the box, no Rust toolchain needed:

| `--fix` on a fresh clone | Symfony `src` (13,103 files) | Laravel `src` (1,749 files) |
| --- | ---: | ---: |
| **ECS** | **2.9 s** | **1.0 s** |
| php-cs-fixer (`@PER-CS`, `@Symfony`) | 141.6 s | 25.8 s |
| PHP_CodeSniffer (`phpcbf`, PSR-12) | 133.7 s | 26.7 s |

Speed, memory, build time and binary size of the PHP, Go and Rust engines: [docs/ports.md](docs/ports.md).

If every rule in `ecs.php` is available in Go, a plain `vendor/bin/ecs check` runs blink instead of the PHP engine automatically - no `--blink` needed. Otherwise it falls back to PHP. Use `--no-blink` to force the PHP engine, e.g. to compare the speed.

Rules blink (Go) and ecs-rust run natively, per source. Regenerate with `rust/bin/rule-parity.sh`; CI fails when the table is stale or a rule is missing.

<!-- parity-counts:start -->
| source | rules | in blink | coverage | in ecs-rust | coverage |
|---|---:|---:|---:|---:|---:|
| PHP-CS-Fixer | 282 | 282 | 100% | 282 | 100% |
| Symplify | 34 | 34 | 100% | 34 | 100% |
| PHP_CodeSniffer | 203 | 203 | 100% | 203 | 100% |
| slevomat | 132 | 132 | 100% | 132 | 100% |
| **total** | **651** | **651** | **100%** | **651** | **100%** |
<!-- parity-counts:end -->

Fixed output compared with the PHP engine, on real projects: the number of files where the result differs. Measured with [`blink/parity/run.sh`](blink/parity) at `0b50b633` (2026-12-25); CI allows 0 on every corpus.

| corpus | files | blink differs | ecs-rust differs |
|---|---:|---:|---:|
| laravel/framework | 3,153 | 0 | 0 |
| rectorphp/rector-src | 1,527 | 0 | 0 |
| symfony/symfony | 13,643 | 0 | 0 |
