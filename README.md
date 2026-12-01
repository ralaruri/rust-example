# rust-example: Getting Started with Rust

A small Rust project that builds an **inverted index** — the data structure behind search engines.
It maps every word to the documents (and word positions) where it appears, so lookups are fast.

## 1. Install Rust

**On this machine (asdf):** Rust is already installed through asdf (currently 1.74.0, set in `~/.tool-versions`).

```sh
asdf current rust                 # see the active version
asdf install rust latest          # install the newest Rust
asdf global rust latest           # use it everywhere (or `asdf local rust latest` for this folder only)
rustc --version && cargo --version
```

> 1.74 is fairly old. Newer crates may refuse to build with an error like
> "requires rustc 1.85.0 or newer". Upgrade (above) or pin an older crate:
> `cargo update <crate> --precise <older-version>`. That is why this project
> pins `unicode-segmentation` to 1.11.0 in `Cargo.lock`.

**Elsewhere:** the official installer is `rustup`:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update          # keep the toolchain current
```

Editor tip: install the **rust-analyzer** extension (VS Code, etc.) for autocomplete and inline errors.

Start your own project with `cargo new my-app`, then `cd my-app && cargo run`.

## 2. Run the project

```sh
cargo run                       # build (debug) and run with the demo queries
cargo run -- quick brown        # pass your own query after `--`
cargo run --release             # optimized build
cargo test                      # run the unit tests
cargo build                     # just compile; binary ends up in target/debug/
```

Handy extras:

```sh
cargo fmt        # format the code
cargo clippy     # lint for common mistakes
cargo doc --open # build and open docs for your code and its dependencies
```

## 3. Install libraries (crates)

Rust libraries are called **crates** and live on [crates.io](https://crates.io).
Dependencies are listed in `Cargo.toml` under `[dependencies]`.

```sh
cargo add unicode-segmentation          # add latest version (already done in this project)
cargo add serde --features derive       # add with optional features
cargo add rand@0.8                      # pin a version
cargo add --dev pretty_assertions       # add a test-only dependency
cargo remove rand                       # remove a dependency
cargo update                            # update crates within allowed versions (Cargo.lock)
```

`cargo add` just edits `Cargo.toml`; the next `cargo build`/`run` downloads and compiles the crate.
You can also edit `Cargo.toml` by hand:

```toml
[dependencies]
unicode-segmentation = "1"
```

Then use it in code:

```rust
use unicode_segmentation::UnicodeSegmentation; // crate names use `_` instead of `-`
```

To install a Rust **command-line tool** (not a library) globally, use `cargo install`, e.g. `cargo install ripgrep`.

## Project layout

```
rust-example/
├── Cargo.toml   # project metadata + dependencies
├── Cargo.lock   # exact resolved versions (auto-generated)
└── src/
    └── main.rs  # the inverted index + demo + tests
```

## How the inverted index works

1. **Tokenize** each document: split into words and lowercase them.
2. **Index**: for each word, record `doc id -> [positions]` in a `BTreeMap`.
3. **Search**: look up each query word's set of doc ids and **intersect** them (AND search).

Ideas to extend it: OR search, phrase search using the stored positions, TF-IDF ranking, or reading documents from files.
