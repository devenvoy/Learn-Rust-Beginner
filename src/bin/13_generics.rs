#![allow(dead_code, unused_variables)]

/**
 * Generics in Rust
 *
 * - Generics let you write code that works with many concrete types while still
 *   being type-checked at compile time (no runtime cost — generics are
 *   "monomorphized", i.e. a specialized version is generated per concrete type).
 * - A generic type parameter is written in angle brackets, e.g. `struct Foo<T>`,
 *   `fn bar<T>(...)`, `impl<T> Foo<T>`.
 * - `T` is just a common placeholder name; any identifier works (`U`, `Item`, ...).
 * - You can constrain what `T` is allowed to do with trait bounds:
 *   * `fn f<T: Display>(x: T)` — `T` must implement `Display`.
 *   * `fn f<T>(x: T) where T: Display` — same thing, `where` clause form.
 * - Multiple parameters: `struct Pair<T, U> { first: T, second: U }`.
 * - `impl<T> Foo<T>` applies its methods to **all** `Foo<T>`.
 * - `impl Foo<String>` applies its methods to **only** `Foo<String>`.
 *   This is how you add extra behaviour to one specialization (see
 *   `print_payload` below) — `cmd2` (an `i32` payload) simply cannot call it.
 * - Generic methods can also introduce their own parameters:
 *   `impl<T> Foo<T> { fn map<U>(self, f: impl Fn(T) -> U) -> Foo<U> }`.
 * - Common real-world generics: `Vec<T>`, `Option<T>`, `Result<T, E>`,
 *   `HashMap<K, V>`, and iterator methods like `map` / `filter`.
 * - Lifetimes (`&'a T`) often appear alongside generics, but they are a
 *   separate concept — covered later.
 */

// A generic struct: `T` is decided at the moment a BrowserCommand is created.
// `cmd1` below instantiates `BrowserCommand<String>`, `cmd2` gets `<i32>`.
struct BrowserCommand<T> {
    name: String,
    payload: T,
}

// Generic `impl`: these methods exist for every possible payload type.
impl<T> BrowserCommand<T> {
    // Associated function (constructor). Picks `T` from the `payload` argument.
    fn new(name: String, payload: T) -> Self {
        BrowserCommand {
            name: name,
            payload: payload,
        }
    }

    // Returns a reference to the payload, keeping `T` generic.
    // `&T` = borrow, so the caller does not take ownership of the payload.
    fn get_payload(&self) -> &T {
        &self.payload
    }
}

// Non-generic `impl`: these methods exist ONLY for `BrowserCommand<String>`.
// Rust allows specializing an impl block for one concrete type parameter.
impl BrowserCommand<String> {
    fn print_payload(&self) {
        println!("{}", self.payload);
    }
}

fn main() {
    // Struct literal with an inferred generic type: payload is a `String`,
    // so this is a `BrowserCommand<String>`.
    let cmd1 = BrowserCommand {
        name: "navigate".to_owned(),
        payload: "https://www.goggle.com".to_owned(),
    };

    // `T` is inferred from the argument (`200` is `i32`),
    // making this a `BrowserCommand<i32>`.
    let cmd2 = BrowserCommand::new("zoom".to_owned(), 200);

    // Allowed: `print_payload` is only defined for `BrowserCommand<String>`.
    cmd1.print_payload();

    // Compile error: `print_payload` does not exist on `BrowserCommand<i32>`.
    // It is defined only in `impl BrowserCommand<String>`, not `impl<T>`.
    // cmd2.print_payload();

    // `get_payload` is generic (`impl<T>`), so it works for both payload types.
    // `p1` is `&String`, `p2` is `&i32`.
    let p1 = cmd1.get_payload();
    let p2 = cmd2.get_payload();

    println!("{}", &p1);
    println!("{}", &p2);

    // Both calls compile: each one instantiates its own version of the
    // generic function (monomorphization) — one for `&&String`, one for `&&i32`.
    dummy_serialize_payload(&p1);
    dummy_serialize_payload(&p2);

    // A non-generic function only accepts its concrete type — here `&i32`.
    // `dummy_int_serialize(&p1);` would be a compile error (wrong type).
    dummy_int_serialize(&p2);
}

// A generic free function: `T` is inferred per call site.
// (Trait bounds could be added above, e.g. `fn dummy_serialize_payload<T: Debug>`.)
fn dummy_serialize_payload<T>(payload: T) -> String {
    "placeholder".to_owned()
}

// Concrete (non-generic) function: accepts only `&i32`.
fn dummy_int_serialize(payload: &i32) -> String {
    format!("{}", payload).to_owned()
}
