# Float

Messages that float away — a lightweight Rust web app for self-expiring notes that vanish after a set number of views or seconds.

## Features

- **Burn by views:** Notes automatically delete themselves once opened `X` times.
- **Burn by time:** Notes automatically expire after `X` seconds.
- **In-memory storage:** Notes live in RAM and leave nothing behind when expired or closed.
- **Zero heavy frameworks:** Built with plain synchronous Rust and `tiny_http`.

## Project Structure

```text
Float/
├── index.html      # Minimal browser UI
├── Cargo.toml      # Project config & tiny_http dependency
└── src/
    ├── error.rs    # Custom FloatError enum & Display formatting
    ├── model.rs    # Note struct, ExpiryRule enum, and input validation
    ├── rules.rs    # Expirable trait & expiry logic
    ├── store.rs    # In-memory HashMap store (add, open, auto-cleanup)
    └── main.rs     # tiny_http server & API routing
```

## Quick Start

Make sure you have [Rust & Cargo](https://rustup.rs/) installed, then run:

```bash
git clone [https://github.com/Zephiron0247/Float.git](https://github.com/Zephiron0247/Float.git)
cd Float
cargo run
```

Open **`http://127.0.0.1:8080`** in your browser.

## Rust Concepts Covered

- Modules (`mod`, `pub`, `use`)
- Structs, Enums with associated data, and `impl` blocks
- Traits (`Expirable`, `Display`) and pattern matching (`match`, `if let`)
- Ownership, borrowing (`&` / `&mut`), `Option`, and `Result`
- Collections (`HashMap`, `Vec`) and iterators

## License

See [LICENSE](./LICENSE).
