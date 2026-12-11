#![allow(dead_code, unused_variables, unused_mut)]

/**
 * Result in Rust
 *
 * - `Result<T, E>` is an enum with two variants:
 *   `Ok(T)` — operation succeeded with a value of type `T`.
 *   `Err(E)` — operation failed with an error of type `E`.
 * - It is used for recoverable errors (unlike `panic!` which is for unrecoverable bugs).
 * - Because `Result` is an enum, you must handle both `Ok` and `Err` before
 *   accessing the inner value — Rust enforces exhaustive handling.
 * - Common ways to consume a `Result`:
 *   * `match` — exhaustive pattern matching on both variants.
 *   * `if let Ok(val) = res` — handle only the success case.
 *   * `if let Err(err) = res` — handle only the error case.
 * - Common helper methods on `Result<T, E>`:
 *   * `unwrap()` — returns the inner `T`, panics if `Err`.
 *   * `expect("msg")` — like `unwrap()` but with a custom panic message.
 *   * `unwrap_or(default)` — returns the inner `T` or a default value.
 *   * `unwrap_or_else(|e| ...)` — returns the inner `T` or computes a default from the error.
 *   * `map(|val| ...)` — transforms the inner `T` if `Ok`, stays `Err` otherwise.
 *   * `map_err(|e| ...)` — transforms the error `E` if `Err`, stays `Ok` otherwise.
 *   * `ok()` — converts `Result<T, E>` into `Option<T>` (discards the error).
 * - The `?` operator propagates errors early from a function that returns `Result`.
 */

/// Parses a string into an i32, returning a Result.
fn parse_number(input: &str) -> Result<i32, String> {
    match input.trim().parse::<i32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(format!("'{input}' is not a valid integer")),
    }
}

/// Returns the reciprocal of a number, or an error if the number is zero.
fn reciprocal(n: f64) -> Result<f64, String> {
    if n == 0.0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(1.0 / n)
    }
}

/// Reads a config value, returning a default if missing or invalid.
fn config_value_or_default(input: Option<&str>) -> i32 {
    match input {
        Some(s) => match parse_number(s) {
            Ok(n) => n,
            Err(_) => 0,
        },
        None => 0,
    }
}

/// Divides two numbers, propagating errors with `?`.
fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    let result = reciprocal(b)?;
    Ok(a * result)
}

fn main() {
    println!("=== Basic Result creation and match ===");

    let success: Result<i32, String> = Ok(42);
    let failure: Result<i32, String> = Err(String::from("something went wrong"));

    println!("success: {:?}", success);  // Ok(42)
    println!("failure: {:?}", failure);  // Err("something went wrong")

    // Exhaustive match — Rust requires handling both `Ok` and `Err`.
    match &success {
        Ok(value) => println!("Match Ok: value is {value}"),
        Err(err) => println!("Match Err: {err}"),
    }

    match &failure {
        Ok(value) => println!("Match Ok: value is {value}"),
        Err(err) => println!("Match Err: {err}"),
    }

    // `if let Ok` — handle only the success case.
    if let Ok(value) = &success {
        println!("if let Ok: value is {value}");
    }

    // `if let Err` — handle only the error case.
    if let Err(err) = &failure {
        println!("if let Err: {err}");
    }

    println!("\n=== Helper methods ===");

    // `unwrap_or` — provide a default for `Err` (consumes the value, so clone first).
    println!("unwrap_or (Ok):  {}", success.clone().unwrap_or(0));   // 42
    println!("unwrap_or (Err): {}", failure.clone().unwrap_or(0)); // 0

    // `map` — transform the inner value, preserving `Err`.
    let doubled = success.clone().map(|v| v * 2);
    println!("map (Ok):  {:?}", doubled); // Ok(84)
    let doubled_err = failure.clone().map(|v| v * 2);
    println!("map (Err): {:?}", doubled_err); // Err(...)

    // `map_err` — transform the error, preserving `Ok`.
    let mapped_err = failure.clone().map_err(|e| format!("wrapped: {e}"));
    println!("map_err (Ok):  {:?}", success.clone().map_err(|e| e));          // Ok(42)
    println!("map_err (Err): {:?}", mapped_err); // Err("wrapped: something went wrong")

    // `ok()` — convert Result to Option (discard the error).
    let opt_ok: Option<i32> = success.clone().ok();
    let opt_err: Option<i32> = failure.clone().ok();
    println!("ok() (Ok):  {:?}", opt_ok);  // Some(42)
    println!("ok() (Err): {:?}", opt_err); // None

    println!("\n=== Parsing numbers ===");
    match parse_number("123") {
        Ok(n) => println!("parsed: {n}"),
        Err(e) => println!("parse error: {e}"),
    }
    match parse_number("abc") {
        Ok(n) => println!("parsed: {n}"),
        Err(e) => println!("parse error: {e}"),
    }

    println!("\n=== Reciprocal ===");
    match reciprocal(4.0) {
        Ok(r) => println!("1/4 = {r}"),
        Err(e) => println!("error: {e}"),
    }
    match reciprocal(0.0) {
        Ok(r) => println!("1/0 = {r}"),
        Err(e) => println!("error: {e}"),
    }

    println!("\n=== Config value with defaults ===");
    println!("config (Some valid): {}", config_value_or_default(Some("7")));  // 7
    println!("config (Some invalid): {}", config_value_or_default(Some("no"))); // 0
    println!("config (None): {}", config_value_or_default(None));           // 0

    println!("\n=== Safe divide with ? operator ===");
    match safe_divide(10.0, 2.0) {
        Ok(r) => println!("10 / 2 = {r}"),
        Err(e) => println!("error: {e}"),
    }
    match safe_divide(10.0, 0.0) {
        Ok(r) => println!("10 / 0 = {r}"),
        Err(e) => println!("error: {e}"),
    }

    println!("\nDone!");
}
