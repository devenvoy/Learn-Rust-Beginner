#![allow(dead_code, unused_variables)]

/**
 * Supertraits
 *
 * - A supertrait is a trait that another trait requires:
 *     trait Vehicle: Paint { ... }
 *   `Paint` is the supertrait of `Vehicle`; `Vehicle` is a subtrait of `Paint`.
 *
 * - Any type that implements `Vehicle` MUST also implement `Paint`:
 *     impl Paint for Car {}      // required first
 *     impl Vehicle for Car { .. } // allowed because Car: Paint
 *   Forgetting the `Paint` impl makes the `Vehicle` impl a compile error (E0277).
 *
 * - Because of the supertrait relationship, `Vehicle` can call `Paint` methods:
 *   * in default method bodies (`Vehicle::paint_and_park` below), and
 *   * in any generic function bounded by `Vehicle` (`T: Vehicle` implies `T: Paint`).
 *
 * - This is a requirement, not OOP inheritance: no fields or state are inherited,
 *   only the guarantee that the supertrait's behaviour is available.
 *
 * - `create_paintable_object(bool)` returns either a `Car` (a `Vehicle`) or a `House`
 *   (only `Paint`) as `Box<dyn Paint>`, because one function cannot return two
 *   different concrete types without type erasure (a trait object).
 *
 * - Compared with file 14:
 *   * there `paint_green` needed `T: Paint + Park` (two separate bounds);
 *   * here `T: Vehicle` is enough, because `Vehicle: Paint` already implies `Paint`.
 */

// ---------------------------------------------------------------------------
// Traits
// ---------------------------------------------------------------------------

// The supertrait: a standalone capability any type can implement.
trait Paint {
    fn paint(&self, color: String) {
        println!("painting object: {}", color);
    }
}

// The subtrait: every `Vehicle` is also a `Paint`.
// `Self: Paint` is guaranteed automatically by `trait Vehicle: Paint`.
trait Vehicle: Paint {
    fn park(&self);

    // Default method using BOTH traits.
    // `self.paint(...)` compiles only because `Paint` is a supertrait.
    fn paint_and_park(&self) {
        self.paint("black".to_owned());
        self.park();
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

// A house can be painted, but it is NOT a vehicle.
struct House;

// ---------------------------------------------------------------------------
// Trait implementations
// ---------------------------------------------------------------------------

// Supertrait requirement satisfied first.
impl Paint for Car {}

// Only possible because `Car: Paint` above.
impl Vehicle for Car {
    fn park(&self) {
        println!("Parking car");
    }
}

impl Paint for Truck {}

impl Vehicle for Truck {
    fn park(&self) {
        println!("Parking Truck");
    }
}

// `House` implements `Paint` only, so it is paintable but not drivable.
// It deliberately has no `impl Vehicle`, so `T: Vehicle` functions reject it.
impl Paint for House {
    fn paint(&self, color: String) {
        println!("painting house: {}", color);
    }
}

// ---------------------------------------------------------------------------
// Functions using the supertrait bound
// ---------------------------------------------------------------------------

// Needs only `Paint`; works for cars, trucks and houses alike.
fn paint_red(object: &dyn Paint) {
    object.paint("red".to_owned());
}

// `T: Vehicle` ALONE is enough: the supertrait gives us `paint` for free.
// Writing `T: Vehicle + Paint` would be redundant.
fn park_and_paint<T: Vehicle>(object: &T) {
    object.park();
    object.paint("green".to_owned());
}

// Factory that returns one of two DIFFERENT concrete types based on a flag.
//
// A function has a single return type, so `-> impl Paint` / `-> impl Vehicle`
// cannot express "Car OR House". We erase the concrete type with a trait
// object instead: `Box<dyn Paint>` (dynamic dispatch).
//
// `true`  -> a `Car`, which is a `Vehicle` and therefore also a `Paint`.
// `false` -> a `House`, which is only a `Paint`.
fn create_paintable_object(is_vehicle: bool) -> Box<dyn Paint> {
    if is_vehicle {
        Box::new(Car {
            info: VehicleInfo {
                make: "Toyota".to_owned(),
                model: "Corolla".to_owned(),
                year: 2022,
            },
        })
    } else {
        Box::new(House{})
    }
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

    let house = House;

    // `Paint` bound: works with every paintable type.
    paint_red(&car);
    paint_red(&house);

    // `Vehicle` bound: `paint` is available through the supertrait.
    park_and_paint(&car);
    park_and_paint(&truck);

    // The trait's own default method, using both `paint` and `park`.
    truck.paint_and_park();

    // `House` is `Paint` but not `Vehicle`, so this would NOT compile:
    // park_and_paint(&house); // error: `House: Vehicle` is not satisfied

    // `true` -> a Vehicle (Car), `false` -> a House, both as `dyn Paint`.
    // Bind the Box FIRST: `.as_ref()` borrows from the temporary returned by
    // `create_paintable_object`, and a temporary lives only until the end of
    // the statement. Without the binding, `car` would outlive the Box (E0716).
    let boxed_car = create_paintable_object(true);
    let car: &dyn Paint = boxed_car.as_ref();
    car.paint("blue".to_owned());

    let house = create_paintable_object(false);
    house.paint("white".to_owned());

    // `house.park();` would NOT compile: the value is `Box<dyn Paint>`,
    // so only `Paint` methods are visible (the `Vehicle` part is erased).


    // A vector of trait objects: every element is viewed through the `Paint`
    // interface even though the concrete types differ (dynamic dispatch).
    // `car` and `house` are `Box<dyn Paint>`, so `&*` reborrows them as
    // `&dyn Paint`; `extra_house` is a plain `House` coerced to `&dyn Paint`.
    let extra_house = House;
    let paintable_objs: Vec<&dyn Paint> = vec![car, house.as_ref(), &extra_house];

    for obj in &paintable_objs {
        obj.paint("purple".to_owned());
    }



}
