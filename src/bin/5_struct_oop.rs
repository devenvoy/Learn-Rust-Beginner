#![allow(dead_code, unused_variables, unused_mut)]

/**
 * Struct and OOP in Rust
 *
 * - Structs are custom data types that group related values together.
 * - Methods are defined in an `impl` block and can take &self (immutable borrow),
 *   &mut self (mutable borrow), or self (takes ownership).
 * - Associated functions (no self) are called on the type itself, e.g. Product::new(...).
 * - Default values can be set inside constructor functions.
 */

struct Product {
    name: String,
    price: f64,
    in_stock: bool,
}

impl Product {
    // Constructor function: creates a new Product instance with in_stock set to true.
    fn new(name: String, price: f64) -> Product {
        Product {
            name: name,
            price: price,
            in_stock: true,
        }
    }

    // Associated function: returns the default sales tax rate (2%). (Static method)
    // No self parameter, so it is called as Product::default_tax_rate().
    fn default_tax_rate() -> f64 {
        0.02
    }

    // Method with immutable borrow (&self): reads data without taking ownership.
    // The product can still be used after this call.
    fn calculate_sales_tax(&self) -> f64 {
        self.price * Product::default_tax_rate()
    }

    // Method with mutable borrow (&mut self): modifies the product's price.
    fn set_price(&mut self, new_price: f64) {
        self.price = new_price;
    }

    // Consuming method (self by value): takes ownership of the Product.
    // After this call, the instance is moved and can no longer be used.
    fn buy(self) -> i32 {
        println!("You bought a {} for ${}", self.name, self.price);
        123
    }
}

fn main() {
    // Construct a Product instance using struct literal syntax.
    // All three fields must be provided when initializing this way.
    let product: Product = Product {
        name: String::from("Laptop"),
        price: 999.99,
        in_stock: true,
    };

    // Create another product using the constructor function.
    // `mut` is needed because we will change its price later.
    let mut product2 = Product::new(String::from("Smartphone"), 499.99);

    // Calculate sales tax by borrowing product2 immutably.
    let sales_tax = product2.calculate_sales_tax();

    println!("Sales Tax: {}", sales_tax);

    // Update the price using a mutable borrow.
    product2.set_price(450.00);

    // Call buy, which consumes (moves) product2. After this line product2
    // is no longer valid, so we create a fresh instance below.
    product2.buy();

    // error: cannot borrow `product2` as mutable because it was moved to the `buy` method above.
    // product2 is no longer valid
    // product2.set_price(555.42);
}
