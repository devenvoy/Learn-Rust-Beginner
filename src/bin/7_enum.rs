#![allow(dead_code, unused_variables, unused_mut)]

/**
 * Enums in Rust
 *
 * - Enums are types that can be any one of several variants.
 * - Each variant can hold data (tuple-like or struct-like).
 * - Methods can be implemented on enums via `impl` blocks.
 * - `match` is used to handle all variants exhaustively.
 */

/// Category of a product, determines the applicable tax rate.
#[derive(Debug)]
enum ProductCategory {
    Book,
    Clothing,
    Electronics,
}

struct Product {
    name: String,
    price: f64,
    in_stock: bool,
    category: ProductCategory,
}

impl Product {
    fn new(name: String, price: f64, category: ProductCategory) -> Product {
        Product {
            name: name,
            price: price,
            in_stock: true,
            category: category,
        }
    }

    /// Returns the tax rate for this product based on its category.
    ///
    /// Uses a `match` expression to handle every variant exhaustively.
    fn tax_rate(&self) -> f64 {
        match self.category {
            ProductCategory::Book => 0.05,      // 5% reduced rate for books
            ProductCategory::Clothing => 0.10,  // 10% standard rate
            ProductCategory::Electronics => 0.20, // 20% higher rate
        }
    }

    /// Calculates the sales tax for this product.
    ///
    /// Borrows `self` immutably (`&self`) so the product can still be used
    /// after this call.
    ///
    /// # Returns
    ///
    /// The tax amount in dollars (`price * tax_rate`).
    fn calculate_sales_tax(&self) -> f64 {
        self.price * self.tax_rate()
    }

    /// Updates the product's price.
    ///
    /// Requires a mutable reference (`&mut self`) because this method
    /// modifies the `price` field.
    ///
    /// # Arguments
    ///
    /// * `new_price` — The new price in dollars.
    fn set_price(&mut self, new_price: f64) {
        self.price = new_price;
    }
}

fn main() {
    // Create products in different categories.
    let book = Product::new(
        String::from("The Rust Programming Language"),
        49.99,
        ProductCategory::Book,
    );

    let mut shirt = Product::new(
        String::from("Rust T-Shirt"),
        29.99,
        ProductCategory::Clothing,
    );

    let laptop = Product::new(
        String::from("Laptop"),
        999.99,
        ProductCategory::Electronics,
    );

    println!("Clothing tax: ${:.2}", shirt.calculate_sales_tax());
    shirt.set_price(24.99);
    println!("Updated shirt tax: ${:.2}", shirt.calculate_sales_tax());


    

}
