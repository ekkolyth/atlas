# Type-state pattern

Encode each state as a type parameter, so an operation that's illegal in the current state doesn't compile. The `PhantomData` marker costs nothing at runtime.

```rust
use std::marker::PhantomData;

struct Disconnected;
struct Connected;

struct Client<State> {
    stream: Option<std::net::TcpStream>,
    _state: PhantomData<State>,
}

impl Client<Disconnected> {
    fn connect(addr: &str) -> std::io::Result<Client<Connected>> {
        let stream = std::net::TcpStream::connect(addr)?;
        Ok(Client { stream: Some(stream), _state: PhantomData })
    }
}

impl Client<Connected> {
    fn send(&mut self, msg: &str) -> std::io::Result<()> {
        use std::io::Write;
        let Some(stream) = self.stream.as_mut() else {
            unreachable!("Connected always holds a stream");
        };
        stream.write_all(msg.as_bytes())
    }
}
```

`send` doesn't exist on `Client<Disconnected>`, so sending before connecting is a compile error rather than a runtime check.

## Builders with required fields

One type parameter per required field makes `build()` exist only once every required field is set:

```rust
struct Unset;
struct Set;

struct Builder<Name = Unset, Age = Unset> {
    name: Option<String>,
    age: u8,
    email: Option<String>,
    _state: PhantomData<(Name, Age)>,
}

impl<Age> Builder<Unset, Age> {
    fn name(self, name: String) -> Builder<Set, Age> {
        Builder { name: Some(name), age: self.age, email: self.email, _state: PhantomData }
    }
}

impl<Name> Builder<Name, Unset> {
    fn age(self, age: u8) -> Builder<Name, Set> {
        Builder { name: self.name, age, email: self.email, _state: PhantomData }
    }
}

impl Builder<Set, Set> {
    fn build(self) -> Person {
        Person {
            name: self.name.unwrap_or_else(|| unreachable!("Set guarantees a name")),
            age: self.age,
            email: self.email,
        }
    }
}
```

Setting a field twice also fails to compile, because the setter only exists on the `Unset` state. The `bon` crate generates builders like this.

## When to use it

Use it when a wrong-state call would be a real bug: protocol state machines, resources that must be opened before use, builders with required fields, a library whose callers you can't review.

Skip it when an enum or a runtime check is clear enough, when states must be chosen at runtime, or when the generics would cost more reading than the bug they prevent. The costs are verbose signatures, repeated fields across state impls, and `PhantomData`, which surprises readers new to it.
