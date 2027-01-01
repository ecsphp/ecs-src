# Blink mode

`--blink` runs your `ecs.php` rules with the blink binary, built from [`rust/`](../rust), instead of the PHP engine:

```bash
vendor/bin/ecs check --blink          # report
vendor/bin/ecs check --blink --fix    # rewrite in place
vendor/bin/ecs check --blink --commit # one git commit per rule that changed files
vendor/bin/ecs check src --blink      # limit to a path - pass it before the flags
```

`--no-diffs` and `--output-format=json` work as usual. Rules blink can't map are reported and skipped.

A plain `vendor/bin/ecs check` uses blink automatically when every rule in `ecs.php` is available in it, with the options it is given, and falls back to the PHP engine otherwise. With `--blink`, an option that blink does not have is an error.

`withSkip()` with a single code, e.g. `SomeSniff::class . '.SomeCode'`, works in blink for sniffs that only report. For sniffs that fix, it counts as an option that blink does not have.

Pass `--no-blink` to force the PHP engine anyway, e.g. to compare the speed.

`--commit` needs a clean working tree and stops without one; untracked files are fine. Each commit is named `[Group] RuleName`.

## Inspect the config

ECS passes the resolved paths, file extensions, indentation, rules and skips to blink as JSON. Print it with:

```bash
vendor/bin/ecs dump-config
```

## Binary

The binary ships in `bin/` as `blink-<platform>` for Linux, macOS and Windows, so no Rust toolchain is needed and nothing is downloaded at runtime. Lookup order:

1. `ECS_BLINK_BIN` environment variable
2. `withBlinkBinary()` in `ecs.php`
3. bundled `bin/blink-<platform>`
4. `blink` on the `PATH`

## Custom rules in Rust

blink can't run your PHP rules. With one in `ecs.php`, a plain `vendor/bin/ecs check` uses the PHP engine. To keep blink, port the rule to Rust and build your own binary.

Create a small Rust project in your repository, e.g. with `cargo new tools/ecs`, and add ecs-rust to it:

```toml
# tools/ecs/Cargo.toml
[dependencies]
ecs-rust = { git = "https://github.com/ecsphp/ecs-src", rev = "<commit>" }
```

Register your rules, much like in `ecs.php`:

```rust
// tools/ecs/src/main.rs
use std::process::ExitCode;

use ecs_rust::extend::{ECSConfig, Fixer};

fn main() -> ExitCode {
    ECSConfig::configure()
        .with_rules([MyFixer::class, AnotherFixer::class])
        .run()
}
```

- `with_rules()` only makes the rules available. Keep them in `ecs.php` too, that is what turns them on.
- `MyFixer::class` needs `#[derive(Default)]` on the struct, and `Fixer` imported.
- `name()` returns the class name of the PHP rule.
- `priority()` returns its `getPriority()`.
- `with_config()` gets only the options that differ from the PHP defaults.

Build it and point ECS at it:

```bash
cargo build --release --manifest-path tools/ecs/Cargo.toml
ECS_BLINK_BIN=tools/ecs/target/release/ecs vendor/bin/ecs check
```

Or set it in `ecs.php`, so every run uses it, also from an IDE or a git hook:

```php
return ECSConfig::configure()
    ->withBlinkBinary(__DIR__ . '/tools/ecs/target/release/ecs')
    // ...
```

A missing or failing binary is reported as an error, and rules it does not know as a warning. If not everyone builds it, pass `null` to keep the default lookup. On Windows, the file ends with `.exe`:

```php
$blinkBinary = __DIR__ . '/tools/ecs/target/release/ecs' . (PHP_OS_FAMILY === 'Windows' ? '.exe' : '');

return ECSConfig::configure()
    ->withBlinkBinary(is_file($blinkBinary) ? $blinkBinary : null)
    // ...
```

A full rule with options is in [`rust/examples/custom_rule.rs`](../rust/examples/custom_rule.rs). The Rust API can change between commits, so pin `rev`.

Rules written in Go for `blink/extend` have to be ported, see [UPGRADE.md](../build/target-repository/UPGRADE.md).
