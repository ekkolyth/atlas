---
name: rust
description: "[atlas] use when writing, reviewing, or testing Rust — ownership, errors, clippy, tests, dispatch, rustdoc"
ecosystem: rust
---

# Rust

Idioms for writing and reviewing Rust. Each section is a standing rule with the reason behind it; where code shows the shape faster than prose, it does.

Comments in `.rs` files follow the `comment-style` rule and log lines follow the `logging` rule. This skill covers only what is specific to Rust.

## Ownership and borrowing

- **Borrow by default.** Take `&str` over `String`, `&[T]` over `Vec<T>` or `&Vec<T>`, `&T` over `T`. A function that clones its reference argument wanted ownership — take `T` and let the caller decide.
- **Clone only for a real second owner:** an immutable snapshot before a mutation, an `Arc`/`Rc` handle, data moving to another thread, an API that demands owned data, or a handle whose clone shares a pool (an HTTP client). Clone as late as possible.
- **Take ownership when it models intent.** `Validated::try_from(raw)` consuming the raw input says the raw value is gone, even if the conversion could borrow.
- **`Cow<'_, T>` when a caller may or may not own the data.**
- **Pass small `Copy` types by value.** Derive `Copy` only when every field is `Copy`, the type is plain data of about 24 bytes or less, and it is not an `Iterator`. Copying an iterator and advancing one copy leaves the other behind, silently.
- **Builders mutate in place** — `fn with_x(&mut self, x: X) -> &mut Self` — unless the API needs owned chaining.
- **Box large or recursive data.** Arrays live on the stack, so a big one overflows it; `Box::new([0u8; 65536])` builds on the stack first. Use `vec![0; n].into_boxed_slice()`, and `Box` the recursive arm of an enum.

## Option and Result

- **`?` when the caller should see the error.** Reserve `match` chains for when the code actually branches on the error.
- **`let … else` for an expected miss with a fixed exit:**

  ```rust
  let Some(user) = users.get(id) else {
      return Err(Error::UnknownUser(id));
  };
  ```

  In a loop, `let Some(x) = x else { continue };`.
- **`if let … else` when the miss branch does real work.** **`match`** when matching inner values or reshaping, such as `Result<T, E>` into `Result<Option<T>, E>`.
- **Combinators over hand-written conversions:** `.ok()`, `.ok_or()`, `.ok_or_else()`, `.map_err()`, `.unwrap_or_default()`.
- **Use the `_else` form when the fallback allocates or computes.** `ok_or(Error::new(format!(…)))` builds the error on the happy path too; `ok_or_else(|| …)` builds it only on a miss.
- **`inspect_err` to log, `map_err` to translate,** before `?`.

## Errors

- **A fallible function returns `Result`.** Panic only on a broken invariant. `unreachable!` marks a branch you have proved impossible.
- **No `unwrap()` or `expect()` outside tests,** except where failure is provably impossible. Reach for `?`, `let … else`, or `unwrap_or_else` first.
- **Libraries use `thiserror`.** One enum per crate or module, layered with `#[from]`:

  ```rust
  #[derive(Debug, thiserror::Error)]
  pub enum ServiceError {
      #[error("database: {0}")]
      Db(#[from] DbError),
      #[error("invalid request: {headers}")]
      InvalidRequest { headers: Headers },
  }
  ```

  A module with exactly one failure mode gets a `struct` error instead of a one-variant enum.
- **`anyhow` only in binaries and test helpers.** It erases the type a library's caller would match on, and its `.context()` strings scatter where a `thiserror` message has one home.
- **Errors crossing `.await` or a spawned task are `Send + Sync + 'static`.** Avoid `Box<dyn Error>` in libraries.

## Iterators

- **Iterator chains to transform, `for` to act.** Use a `for` loop for early exits (`break`, `continue`, `return`) and side effects; use a chain for map, filter, `enumerate`, `windows`, `chunks`, and merging sources. One adapter per line.
- **Don't collect just to iterate again.** Accept `impl Iterator<Item = T>` and pass the chain instead of a `Vec` that's thrown away.
- **`.iter()` unless you need ownership.** For `Copy` elements, `.iter().copied()`; for clones, `.cloned()` at the end of the chain, not `.map(|x| x.clone())`.
- **`.sum()` over `.fold()` for totals.**
- **Iterators are lazy:** nothing runs until a consumer — `collect`, `sum`, `for_each` — pulls.

## Clippy

```sh
cargo clippy --all-targets --all-features --locked -- -D warnings
```

Run it before calling Rust work done. Lints worth knowing by name: `redundant_clone`, `needless_borrow`, `needless_collect`, `clone_on_copy`, `large_enum_variant`, `unnecessary_wraps`, `manual_ok_or`, `map_unwrap_or`.

**Fix the warning.** When the code is right and the lint is wrong, silence it locally with `#[expect]`, not `#[allow]`, plus a comment saying why — `expect` warns once the lint stops firing, so the exception can't outlive its reason.

```rust
// matching speed beats size for this hot path
#[expect(clippy::large_enum_variant)]
enum Message { Code(u8), Content([u8; 1024]) }
```

Project-wide levels live in `Cargo.toml` (`[lints.clippy]`, or `[workspace.lints.clippy]` in a workspace), with `priority` resolving overlaps.

## Performance

Measure before changing anything for speed, and keep the readable version unless the measurement says otherwise.

- Benchmark and profile `--release` builds only; debug builds are not representative.
- `cargo clippy -- -D clippy::perf` for the cheap wins, `cargo bench` to compare two versions, `cargo flamegraph` (or `samply` on macOS) to find where the time goes.

## Generics and dispatch

Static where you can, dynamic where you must.

- **Generics (`impl Trait`, `<T: Trait>`) by default.** Monomorphized, so no runtime cost; the price is compile time and binary size.
- **`dyn Trait` when types are only known at runtime:** a heterogeneous collection, plugins, an internal type hidden behind a stable public interface.
- **Don't box early.** `struct Renderer<B: Backend> { backend: B }` over `Box<dyn Backend>` inside the struct. If a public API must expose `dyn Trait`, box at the boundary.
- `&dyn Trait` when you don't need ownership; `Arc<dyn Trait + Send + Sync>` to share across threads.
- **Only object-safe traits become `dyn`:** no generic methods, no `Self: Sized` requirement, no method returning `Self`.

Encoding states as types so illegal transitions don't compile: [references/type-state.md](references/type-state.md). Choosing between `Box`, `Rc`, `Arc`, `RefCell`, `Mutex`, `OnceLock` and the rest, with their `Send`/`Sync` properties: [references/pointers.md](references/pointers.md).

## Testing

- **Name tests as sentences** describing behavior, grouped in a `mod` named for the unit under test, so output reads `process::returns_error_when_input_empty`.
- **One behavior per test, as few assertions as possible.** For several inputs of one behavior, use `rstest` cases with descriptive names.
- **Test the error paths.** Assert the variant with `assert_matches!(err, MyError::BadInput(_))` (stable since 1.96), or compare `err.to_string()` when the error lacks `PartialEq`.
- **Give `assert!` and `assert_eq!` a message** carrying the actual state.
- `#[should_panic]` only when panicking is the specified behavior.

Unit vs integration vs doc tests, doc-test attributes, and `insta` snapshots: [references/testing.md](references/testing.md).

## Rustdoc

- `///` documents an item — what it does and how to use it. `//!` at the top of `lib.rs` or a module documents what the crate or module is for.
- Public items carry `# Errors` when they return `Result`, `# Panics` when they can panic, `# Safety` when they are `unsafe`, and `# Examples` that run as doc tests.
- Every `unsafe` block carries a `// SAFETY:` comment stating the invariant that makes it sound.
- Libraries enforce coverage with `#![deny(missing_docs)]` and clippy's `missing_errors_doc`, `missing_panics_doc`, `missing_safety_doc`; `broken_intra_doc_links` catches renames.

## Imports

Group `use` declarations: `std`/`core`/`alloc`, external crates, workspace crates, then `super::` and `crate::`. Let rustfmt enforce it:

```toml
# rustfmt.toml — the grouping options need `cargo +nightly fmt`
reorder_imports = true
imports_granularity = "Crate"
group_imports = "StdExternalCrate"
```
