<div align="center">

# caseconv

[![Rust CI](https://github.com/amir2robo/caseconv/actions/workflows/ci.yml/badge.svg)](https://github.com/amir2robo/caseconv/actions/workflows/ci.yml)

[فارسی (Persian README)](README.md)

</div>

A lightweight Rust CLI and library for converting text between common naming case styles.

## Features

- Supports `snake_case`, `kebab-case`, `camelCase`, and `PascalCase`
- Detects word boundaries on spaces, hyphens (`-`), underscores (`_`), and camelCase/PascalCase transitions
- Zero external dependencies
- CLI and library API
- Includes unit tests
- Automated GitHub Actions CI workflow (formatting, linting, testing, release build, and CLI execution)

## Installation

```bash
git clone [https://github.com/amir2robo/caseconv.git](https://github.com/amir2robo/caseconv.git)
cd caseconv
cargo build --release
```

The binary is available at `target/release/caseconv`.

To use it as a library:

```toml
[dependencies]
caseconv = { git = "[https://github.com/amir2robo/caseconv](https://github.com/amir2robo/caseconv)" }
```

## Usage

### CLI

```bash
caseconv <mode> <input text...>
```

Examples:

```bash
caseconv snake "helloWorld"          # hello_world
caseconv kebab "Hello-World Test"    # hello-world-test
caseconv camel "hello_world_cli"     # helloWorldCli
caseconv pascal "github action test" # GithubActionTest
```

Supported modes: `snake`, `kebab`, `camel`, `pascal`.

### Library

```rust
use caseconv::{to_snake_case, to_kebab_case, to_camel_case, to_pascal_case, convert};

let s = to_snake_case("helloWorld");          // "hello_world"
let k = to_kebab_case("hello_world");          // "hello-world"
let c = to_camel_case("hello_world_cli");      // "helloWorldCli"
let p = to_pascal_case("github action test");  // "GithubActionTest"

// Dynamic mode selection
let out = convert("snake", "helloWorld"); // Ok("hello_world")
```

### Word boundary rules

- Whitespace, `-`, and `_` are treated as word delimiters.
- A lowercase-to-uppercase transition (e.g. `helloWorld`) starts a new word.
- Words are lowercased before rejoining; `camelCase` / `PascalCase` capitalize the appropriate words afterward.

## Tests & Local Checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --verbose
```

## Continuous Integration (GitHub Actions)

The [`.github/workflows/ci.yml`](.github/workflows/ci.yml) workflow runs on `ubuntu-latest` for every `push` and `pull_request` targeting `main`, as well as manual triggers via `workflow_dispatch`. It executes the following steps in order:

1. **Format check:** `cargo fmt --all -- --check`
2. **Static analysis (Clippy):** `cargo clippy --all-targets --all-features -- -D warnings`
3. **Unit & doc tests:** `cargo test --verbose`
4. **Release build:** `cargo build --release --verbose`
5. **CLI execution (smoke test):** Runs the compiled release binary against sample inputs (`cargo run --release -- <mode> <text>`)