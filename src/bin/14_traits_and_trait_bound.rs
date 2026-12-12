#![allow(dead_code, unused_variables)]

/**
 * Traits and Trait Bounds
 *
 * - A trait defines shared behaviour: a set of method signatures that a type
 *   can implement. Think of it as an interface / abstract base class.
 * 
 * - `impl Trait for Type` gives that type the trait's methods, e.g.
 *   `impl Paint for Car {}` uses the trait's default method body.
 * 
 * - A trait method can have a default implementation (`paint` below), which an
 *   implementing type may override (`House`) or simply inherit (`Car`, `Truck`).
 * 
 * - Trait bounds restrict which types a generic accepts:
 *   * `fn f<T: Paint>(x: &T)`          — `T` must implement `Paint`.
 *   * `fn f(x: &impl Paint)`           — shorthand for the same thing (argument position).
 *   * `fn f<T>(x: &T) where T: Paint + Park` — `where` clause, multiple bounds.
 * 
 * - Bounds use static dispatch: the compiler generates a specialized version of
 *   the function per concrete type (no runtime cost).
 * - `impl Trait` in return position (`-> impl Paint`) means "some concrete type
 *   that implements Paint", while hiding the exact type from the caller.
 * - Trait objects (`&dyn Paint`, `Box<dyn Paint>`) use dynamic dispatch and are
 *   covered separately; this file focuses on bounds + `impl Trait`.
 */

// ---------------------------------------------------------------------------
// Traits
// ---------------------------------------------------------------------------

// `Park` has no default body, so every implementor must provide `park`.
trait Park {
    fn park(&self);
}

// `Paint` provides a default body; implementors may use it or override it.
// The `color` is taken by value, so the caller hands over ownership of a String.
trait Paint {
    fn paint(&self, color: String) {
        println!("painting object: {}", color);
    }
}

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

// Shared data for vehicles, reused by `Car` and `Truck` via composition.
struct VehicleInfo {
    make: String,
    model: String,
    year: u16,
}

struct Car {
    info: VehicleInfo,
}

struct Truck {
    info: VehicleInfo,
}

// A unit-like struct: no fields, only behaviour from its trait impls.
struct House;

// ---------------------------------------------------------------------------
// Trait implementations
// ---------------------------------------------------------------------------

impl Park for Car {
    fn park(&self) {
        println!("Parking car");
    }
}

// Empty impl: `Car` inherits `Paint`'s default `paint` method.
impl Paint for Car {}

impl Park for Truck {
    fn park(&self) {
        println!("Parking Truck");
    }
}

// Empty impl: `Truck` also inherits the default `paint`.
impl Paint for Truck {}

// `House` overrides the default `paint` with its own message.
impl Paint for House {
    fn paint(&self, color: String) {
        println!("painting house: {}", color);
    }
}

// ---------------------------------------------------------------------------
// Functions using trait bounds
// ---------------------------------------------------------------------------

// Bounds in angle brackets: `T` must implement `Paint`.
fn paint_red<T: Paint>(object: &T) {
    object.paint("red".to_owned());
}

// `impl Trait` in argument position: sugar for a generic `T: Paint`.
fn paint_yellow(object: &impl Paint) {
    object.paint("yellow".to_owned());
}

// `where` clause with multiple bounds: `T` must implement BOTH traits.
fn paint_green<T>(object: &T)
where
    T: Paint + Park,
{
    object.paint("green".to_owned());
    // `park` is available too because of the `Park` bound.
    object.park();
}

// `impl Trait` in return position: returns some concrete type implementing
// `Paint` (here `House`), but callers only know it is "something paintable".
fn create_paintable_object() -> impl Paint {
    House
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() {
    let car = Car {
        info: VehicleInfo {
            make: "Toyota".to_owned(),
            model: "Corolla".to_owned(),
            year: 2022,
        },
    };

    let truck = Truck {
        info: VehicleInfo {
            make: "Volvo".to_owned(),
            model: "FH16".to_owned(),
            year: 2020,
        },
    };

    // Static dispatch: each call monomorphizes a version of the function
    // for its concrete type (`Car`, then `Truck`).
    paint_red(&car);
    paint_yellow(&truck);

    // `Car` implements both `Paint` and `Park`, so it satisfies `paint_green`.
    paint_green(&car);

    // The concrete type is hidden; we only know it implements `Paint`.
    let house = create_paintable_object();
    house.paint("blue".to_owned());
}
