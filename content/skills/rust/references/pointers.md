# Pointer and cell types

`Send` means a value can move to another thread. `Sync` means it can be shared between threads by reference. A pointer is only as thread-safe as the data behind it.

| Type | What it is | Send + Sync | Reach for it when |
|---|---|---|---|
| `&T` | Shared borrow | Yes, if `T: Sync` | Many readers, no mutation — the default |
| `&mut T` | Exclusive borrow | Send if `T: Send`, never shared | One writer at a time |
| `Box<T>` | Owned heap allocation | Same as `T` | Recursive types, large values, `dyn Trait` ownership |
| `Rc<T>` | Single-thread reference count | Neither | Several owners on one thread, such as graph nodes |
| `Arc<T>` | Atomic reference count | Yes, if `T: Send + Sync` | Several owners across threads; `Arc<[T]>` for shared read-only data |
| `Cell<T>` | Interior mutability by copying in and out | Send, not Sync | Mutating a `Copy` field behind `&self`, single thread |
| `RefCell<T>` | Interior mutability, borrow rules checked at runtime | Send, not Sync | Shared mutable data on one thread; a conflicting borrow **panics** |
| `Mutex<T>` | Exclusive lock | Yes | Shared mutable data across threads, usually `Arc<Mutex<T>>` |
| `RwLock<T>` | Many readers or one writer | Yes | Read-heavy shared data across threads |
| `OnceCell<T>` | Set-once container | Send, not Sync | A value initialized once, single thread |
| `LazyCell<T>` | `OnceCell` initialized by a closure on first access | Not Sync | Deferred single-thread initialization |
| `OnceLock<T>` | Thread-safe `OnceCell` | Yes | A `static` set once at runtime |
| `LazyLock<T>` | Thread-safe `LazyCell` | Yes | A `static` that needs code to build, such as a parsed config |
| `*const T` / `*mut T` | Raw pointers | Neither | FFI only; every dereference is `unsafe` |

## Notes

- `RefCell` moves the borrow checker to runtime. Holding a `borrow()` while calling `borrow_mut()` panics, so keep borrows short and never across a call that might re-borrow.
- Prefer `LazyLock`/`OnceLock` from `std` over the `lazy_static` and `once_cell` crates.
- `Vec<T>` and `String` already own heap data, so `Box<Vec<T>>` adds an allocation and nothing else.
