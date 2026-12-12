#![allow(dead_code, unused_variables)]

/**
 * Box<T> — an owning pointer to the heap
 *
 * - `Box<T>` stores a value of type `T` on the HEAP and owns it.
 *   The `Box` itself is a fixed-size pointer; the `T` lives elsewhere.
 * - When the `Box` is dropped, its heap value is deallocated (via `Drop`).
 *   Ownership is single: one `Box`, one owner, no GC, no reference counting.
 * - It implements `Deref` / `DerefMut`, so `*b` and `b.method()` behave like
 *   the inner `T`. You mostly forget the `Box` is there.
 *
 * Why use a `Box`?
 *   1. Recursive types — a type cannot contain itself by value, because its
 *      size would be infinite. `Box` makes that field a fixed-size pointer.
 *   2. Trait objects — `Box<dyn Trait>` holds a value whose concrete type is
 *      not known at compile time (or differs per value). `dyn Trait` is
 *      unsized, so it needs a pointer; `Box` is that pointer + owner.
 *   3. Large values — moving a `Box` moves only a pointer, not the whole value.
 *   4. A clear single owner for heap data (cheaper than `Rc`/`Arc`).
 *
 * Box vs references vs GC:
 *   - `&T` BORROWS a value; it does not own or free it.
 *   - `Box<T>` OWNS the value and frees it when the owner dies.
 *   - `Rc<T>` / `Arc<T>` SHARE ownership via a reference count (GC-like,
 *     with runtime cost and possible cycles).
 *   - In GC languages (Java, Go, Python, JS) a reference keeps the object
 *     alive until the GC decides to free it, so a temporary never "dies too
 *     early" from your point of view.
 *   - Rust has no GC, so it checks lifetimes statically: a reference may never
 *     outlive its owner. Code such as `make_box().as_ref()` is rejected with
 *     E0716 because the unnamed `Box` temporary dies at the end of the
 *     statement, while the returned reference would live longer.
 *   - C++ allows the same dangling reference and gives undefined behaviour;
 *     Rust catches it at compile time.
 */

use std::mem::size_of;

// ---------------------------------------------------------------------------
// 1. Creating and using a Box
// ---------------------------------------------------------------------------

fn basic_box_demo() {
    // The i32 lives on the heap; `boxed` is a pointer-sized owner.
    let boxed = Box::new(42);

    // Box implements Deref, so it prints and acts like the inner value.
    println!("boxed          = {}", boxed);
    println!("explicit deref = {}", *boxed);

    // Because the Box is the unique owner, it can be mutated through `*`.
    let mut boxed_mut = Box::new(10);
    *boxed_mut += 5;
    println!("boxed_mut      = {}", boxed_mut);

    // At the end of this function `boxed` and `boxed_mut` are dropped, which
    // deallocates their heap values. No GC involved.
}

// ---------------------------------------------------------------------------
// 2. Recursive type: a linked list
// ---------------------------------------------------------------------------

// Without `Box`, `Cons` would contain a `List` directly, which would require
// infinite size. `Box<List>` is just a pointer, so the size is known.
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn recursive_list_demo() {
    let list = List::Cons(
        1,
        Box::new(List::Cons(
            2,
            Box::new(List::Cons(3, Box::new(List::Nil))),
        )),
    );

    println!("list = {:?}", list);
    println!("sum  = {}", sum_list(&list));
}

fn sum_list(list: &List) -> i32 {
    match list {
        // `next` is `&Box<List>`; deref coercion passes it as `&List`.
        List::Cons(value, next) => *value + sum_list(next),
        List::Nil => 0,
    }
}

// ---------------------------------------------------------------------------
// 3. Box<dyn Trait>: different concrete types behind one type
// ---------------------------------------------------------------------------

trait Paint {
    fn paint(&self, color: &str);
}

struct Car;
struct House;

impl Paint for Car {
    fn paint(&self, color: &str) {
        println!("car painted {}", color);
    }
}

impl Paint for House {
    fn paint(&self, color: &str) {
        println!("house painted {}", color);
    }
}

// `Car` and `House` have different sizes, and `dyn Paint` is unsized, so the
// function cannot return them by value. `Box<dyn Paint>` is one sized type
// (a pointer + vtable) that can own either concrete value.
fn make_paintable(is_car: bool) -> Box<dyn Paint> {
    if is_car {
        Box::new(Car)
    } else {
        Box::new(House)
    }
}

fn trait_object_demo() {
    // A Vec of Box<dyn Paint> can hold mixed concrete types.
    let objects: Vec<Box<dyn Paint>> = vec![
        make_paintable(true),
        make_paintable(false),
        Box::new(Car),
    ];

    for object in &objects {
        // Dynamic dispatch: the vtable chooses Car::paint or House::paint.
        object.paint("blue");
    }
}

// ---------------------------------------------------------------------------
// 4. Temporary lifetime: why `make_box().as_ref()` fails
// ---------------------------------------------------------------------------

fn make_number_box() -> Box<i32> {
    Box::new(7)
}

fn temporary_lifetime_demo() {
    // OK: bind the OWNER first, then borrow it.
    // `boxed` lives until the end of this function, so `number` is valid.
    let boxed = make_number_box();
    let number: &i32 = boxed.as_ref();
    println!("borrowed through a live owner: {}", number);

    // ERROR E0716 — the Box is an unnamed temporary here:
    //
    //     let dangling = make_number_box().as_ref();
    //     println!("{}", dangling);
    //
    // Roughly desugared:
    //
    //     let __temp = make_number_box(); // hidden slot for this statement
    //     let dangling = __temp.as_ref(); // borrows `__temp`
    //     // `__temp` is dropped at the `;` -> `dangling` would be invalid
    //
    // Rust rejects it at compile time. A GC language would keep the object
    // alive because `dangling` still references it; C++ would compile and
    // produce undefined behaviour.
    //
    // NOTE: `let x = &make_number_box();` DOES compile: a direct `&` in a
    // `let` initializer gets temporary lifetime extension. A method call such
    // as `.as_ref()` does not get that extension.
}

// ---------------------------------------------------------------------------
// 5. Cheap moves: the Box is a pointer, not the payload
// ---------------------------------------------------------------------------

struct BigData {
    bytes: [u8; 1024],
}

fn large_value_demo() {
    println!("size_of::<BigData>()      = {}", size_of::<BigData>());
    println!("size_of::<Box<BigData>>() = {}", size_of::<Box<BigData>>());

    let big = Box::new(BigData { bytes: [0; 1024] });

    // Moving `big` moves only the pointer (size_of::<Box<_>>()), not 1024 bytes.
    let moved = big;
    println!("first byte = {}", moved.bytes[0]);
}

// ---------------------------------------------------------------------------
// 6. Deterministic drop: the Box frees itself at end of scope
// ---------------------------------------------------------------------------

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping Noisy({})", self.0);
    }
}

fn drop_demo() {
    let _heap_value = Box::new(Noisy("inside Box"));
    println!("drop_demo is about to return");

    // When `_heap_value` goes out of scope, `Box::drop` runs the `Noisy`
    // destructor, then frees the heap allocation — immediately, not later.
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    println!("--- 1. basic Box ---");
    basic_box_demo();

    println!("\n--- 2. recursive type ---");
    recursive_list_demo();

    println!("\n--- 3. Box<dyn Trait> ---");
    trait_object_demo();

    println!("\n--- 4. temporary lifetime ---");
    temporary_lifetime_demo();

    println!("\n--- 5. cheap move ---");
    large_value_demo();

    println!("\n--- 6. deterministic drop ---");
    drop_demo();
    println!("after drop_demo returned");
}
