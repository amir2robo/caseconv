<div align="center">

# caseconv

[![Rust CI](https://github.com/amir2robo/caseconv/actions/workflows/ci.yml/badge.svg)](https://github.com/amir2robo/caseconv/actions/workflows/ci.yml)

[English README](README.en.md)

</div>

ابزار خط فرمان و کتابخانه‌ی سبک Rust برای تبدیل سبک‌های نام‌گذاری (case) در متن.

## ویژگی‌ها

- پشتیبانی از `snake_case`، `kebab-case`، `camelCase` و `PascalCase`
- تشخیص مرز کلمات بر اساس فاصله، خط تیره (`-`)، زیرخط (`_`) و مرزهای camelCase/PascalCase
- بدون وابستگی خارجی
- رابط CLI و API کتابخانه‌ای
- دارای تست‌های واحد
- پایپ‌لاین خودکار GitHub Actions (فرمت، لینت، تست، بیلد و اجرای نمونه CLI)

## نصب

```bash
git clone [https://github.com/amir2robo/caseconv.git](https://github.com/amir2robo/caseconv.git)
cd caseconv
cargo build --release
```

فایل اجرایی در `target/release/caseconv` ساخته می‌شود.

برای استفاده به‌عنوان کتابخانه:

```toml
[dependencies]
caseconv = { git = "[https://github.com/amir2robo/caseconv](https://github.com/amir2robo/caseconv)" }
```

## استفاده

### CLI

```bash
caseconv <mode> <input text...>
```

مثال‌ها:

```bash
caseconv snake "helloWorld"          # hello_world
caseconv kebab "Hello-World Test"    # hello-world-test
caseconv camel "hello_world_cli"     # helloWorldCli
caseconv pascal "github action test" # GithubActionTest
```

حالت‌های مجاز: `snake`، `kebab`، `camel`، `pascal`.

### کتابخانه

```rust
use caseconv::{to_snake_case, to_kebab_case, to_camel_case, to_pascal_case, convert};

let s = to_snake_case("helloWorld");          // "hello_world"
let k = to_kebab_case("hello_world");          // "hello-world"
let c = to_camel_case("hello_world_cli");      // "helloWorldCli"
let p = to_pascal_case("github action test");  // "GithubActionTest"

// انتخاب حالت به‌صورت پویا
let out = convert("snake", "helloWorld"); // Ok("hello_world")
```

### قوانین تشخیص کلمه

- فاصله، `-` و `_` به‌عنوان جداکننده در نظر گرفته می‌شوند.
- گذار از حرف کوچک به بزرگ (مثل `helloWorld`) شروع کلمه‌ی جدید است.
- همه‌ی کلمات قبل از اتصال مجدد به حروف کوچک تبدیل می‌شوند؛ در `camelCase` و `PascalCase` حروف مناسب دوباره بزرگ می‌شوند.

## تست‌ها و بررسی‌های محلی

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --verbose
```

## یکپارچه‌سازی مداوم (GitHub Actions CI)

فایل [`.github/workflows/ci.yml`](.github/workflows/ci.yml) روی هر `push` و `pull_request` به شاخه‌ی `main` (و همچنین به‌صورت دستی از طریق `workflow_dispatch`) روی `ubuntu-latest` اجرا می‌شود و مراحل زیر را به ترتیب انجام می‌دهد:

1. **بررسی فرمت کد:** `cargo fmt --all -- --check`
2. **تحلیل استاتیک و لینت:** `cargo clippy --all-targets --all-features -- -D warnings`
3. **اجرای تست‌ها:** `cargo test --verbose`
4. **بیلد نسخه‌ی نهایی:** `cargo build --release --verbose`
5. **اجرای واقعی باینری CLI:** اجرای فایل کامپایل‌شده با ورودی‌های نمونه برای اطمینان از عملکرد صحیح در محیط اجرا (`cargo run --release -- <mode> <text>`)