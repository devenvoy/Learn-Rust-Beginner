#![allow(dead_code, unused_variables, unused_mut)]

/**
 * Tuples vs Tuple Structs vs Unit-like Structs
 *
 * - Tuples are anonymous, inline groupings of values with different types.
 * - Tuple structs are named structs without named fields; fields are accessed by index (`.0`, `.1`, ...).
 * - Unit-like structs have no fields and behave like the unit type `()`.
 * - You can implement methods on both tuple structs and unit-like structs via `impl` blocks.
 */

// Tuple structs: named types with positional fields.
// Useful when you want a distinct type but don't need field names.
struct RGB(i32, i32, i32);
struct CMYK(i32, i32, i32, i32);

// Unit-like structs: no fields, useful as markers or type-level tags.
struct MyStruct;

impl RGB {
    /// Returns the red channel value.
    fn red(&self) -> i32 {
        self.0
    }

    /// Returns the green channel value.
    fn green(&self) -> i32 {
        self.1
    }

    /// Returns the blue channel value.
    fn blue(&self) -> i32 {
        self.2
    }
}

impl CMYK {
    /// Returns the cyan channel value.
    fn cyan(&self) -> i32 {
        self.0
    }

    /// Returns the magenta channel value.
    fn magenta(&self) -> i32 {
        self.1
    }

    /// Returns the yellow channel value.
    fn yellow(&self) -> i32 {
        self.2
    }

    /// Returns the black (key) channel value.
    fn black(&self) -> i32 {
        self.3
    }
}

impl MyStruct {
    /// A unit-like struct can still have associated functions and methods.
    fn describe(&self) -> &'static str {
        "I am a unit-like struct with no fields."
    }
}

fn main() {
    // Regular tuples: anonymous, accessed by index, no named type.
    let rgb_color: (i32, i32, i32) = (255, 106, 0);
    let cmyk_color: (i32, i32, i32, i32) = (0, 58, 100, 0);

    // Construct tuple structs like function calls.
    let color1: RGB = RGB(255, 106, 0);
    let color2: CMYK = CMYK(0, 58, 100, 0);

    // Regular tuples work but don't carry a distinct type.
    println!("Tuple RGB: ({}, {}, {})", rgb_color.0, rgb_color.1, rgb_color.2);
    println!("Tuple CMYK: ({}, {}, {}, {})", cmyk_color.0, cmyk_color.1, cmyk_color.2, cmyk_color.3);

    // Tuple structs give us named types with positional field access via methods.
    println!("RGB color1: r={}, g={}, b={}", color1.red(), color1.green(), color1.blue());
    println!("CMYK color2: c={}, m={}, y={}, k={}", color2.cyan(), color2.magenta(), color2.yellow(), color2.black());

    // Unit-like structs have no data but can still be instantiated and used.
    let marker = MyStruct;
    println!("{}", marker.describe());
}