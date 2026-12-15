# Rust testing

## Where each kind of test lives

| Kind | Location | Sees | Use for |
|---|---|---|---|
| Unit | `#[cfg(test)] mod tests` in the same file | Private items | Edge cases and error paths of one unit |
| Integration | `tests/*.rs`, shared helpers in `tests/common/mod.rs` | Public API only | Several parts working together, external state |
| Doc | ` ``` ` blocks in `///` and `//!` | Public API only | Happy-path usage, kept honest by the compiler |

- For a binary, keep `main.rs` thin and put logic in `lib.rs` so integration tests can reach it.
- `#[ignore = "reason"]` skips a test with its reason on record.
- `cargo nextest run` does not run doc tests. Run `cargo test --doc` beside it.

## Doc tests

````rust
/// Adds two numbers.
///
/// # Examples
///
/// ```
/// # use my_crate::add;
/// let total = add(2, 3);
/// # assert_eq!(total, 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 { a + b }
````

Lines starting with `#` run but are hidden from the rendered docs. Fence attributes:

| Attribute | Effect |
|---|---|
| `no_run` | Compiles but doesn't execute — for examples with side effects |
| `should_panic` | Passes only if the example panics |
| `compile_fail` | Passes only if it fails to compile — for showing misuse |
| `text` | Not Rust; rendered as plain text. Prefer it over `ignore` |

## Parametrized cases

```rust
#[rstest]
#[case::single("a")]
#[case::first_letter("ab")]
#[case::in_the_middle("bab")]
fn accepts_strings_containing_a(#[case] input: &str) {
    assert!(the_function(input).is_ok());
}
```

Share setup between tests, not the action and assertion — those stay inline so a failure reads on sight.

## Snapshots with `insta`

For output whose correctness is structural: generated code, serialized data, rendered HTML, CLI output.

```toml
insta = { version = "1", features = ["yaml"] }
```

```rust
#[test]
fn get_user_data_shape() {
    let data = client.get_user_data();
    insta::assert_yaml_snapshot!("endpoints/get_user_data", data, {
        ".created_at" => "[timestamp]",
        ".id" => "[uuid]",
    });
}
```

- Name every snapshot, so the file under `snapshots/` says what it holds.
- Snapshot the smallest meaningful part (`config.http`, not the whole config). Huge snapshots don't get reviewed.
- Redact unstable fields: timestamps, IDs, random values.
- Use `assert_eq!` for primitives, small structs, and critical-path logic, where a precise assertion says more.
- Commit snapshots. Review each change with `cargo insta review` before accepting it.
