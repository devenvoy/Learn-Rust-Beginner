#![allow(dead_code, unused_variables, unused_mut)]

/**
 * Option in Rust
 *
 * - `Option<T>` is an enum defined in the standard library with two variants:
 *   `Some(T)` — a value is present, and `None` — no value.
 * - It is used instead of `null` / `nil` to represent the absence of a value,
 *   which makes missing values explicit at the type level and prevents
 *   null-pointer / null-reference errors at compile time.
 * - Because `Option<T>` is an enum, you must handle both `Some` and `None`
 *   before you can access the inner value — Rust enforces exhaustive handling.
 * - Common ways to consume an `Option`:
 *   * `match` — exhaustive pattern matching on both variants.
 *   * `if let Some(x) = opt` — handle only the `Some` case concisely.
 *   * `let else` — early return / panic on `None` and continue with the value.
 * - Common helper methods on `Option<T>`:
 *   * `unwrap()` — returns the inner value, panics if `None`.
 *   * `unwrap_or(default)` — returns the inner value or a default.
 *   * `unwrap_or_else(|| default)` — returns the inner value or computes a default lazily.
 *   * `expect("msg")` — like `unwrap()` but with a custom panic message.
 *   * `map(|x| ...)` — transforms the inner value if `Some`, stays `None` otherwise.
 *   * `and_then(|x| ...)` — chains another operation that returns an `Option`.
 *   * `filter(|x| ...)` — keeps the value only if it satisfies a predicate.
 *   * `ok_or(err)` — converts `Option<T>` into `Result<T, E>`.
 * - `Option` implements many traits (`Debug`, `Clone`, `PartialEq`, etc.) and
 *   works well with `?` in functions returning `Result` via `.ok_or(...)?`.
 */

fn get_username(user_id: i32) -> Option<String> {
    if user_id == 1 {
        Some(String::from("Devansh"))
    } else {
        None
    }
}

/// Returns the length of a username if it exists, otherwise returns `None`.
///
/// Demonstrates `Option::map` — transforming the inner value while preserving
/// the `None` case.
fn username_length(username: &Option<String>) -> Option<usize> {
    username.as_ref().map(|name| name.len())
}

/// Returns a username, falling back to a default when the lookup yields `None`.
///
/// Demonstrates `Option::unwrap_or`.
fn username_or_default(user_id: i32) -> String {
    get_username(user_id).unwrap_or(String::from("Guest"))
}

/// Looks up a username and returns its length, defaulting to `0` if missing.
///
/// Combines `map` and `unwrap_or` to handle the whole chain in one expression.
fn username_length_or_default(user_id: i32) -> usize {
    get_username(user_id)
        .map(|name| name.len())
        .unwrap_or(0)
}

/// Looks up a username, then looks up a role for that username.
///
/// Demonstrates `Option::and_then` — chaining two fallible lookups without
/// nesting `match` expressions.
fn username_role(user_id: i32) -> Option<String> {
    get_username(user_id).and_then(|name| get_role(&name))
}

fn get_role(username: &str) -> Option<String> {
    if username == "Devansh" {
        Some(String::from("admin"))
    } else {
        None
    }
}

/// Prints a greeting only if a username exists.
///
/// Demonstrates `if let` for handling a single variant concisely.
fn greet_if_logged_in(username: &Option<String>) {
    if let Some(name) = username {
        println!("Hello, {name}!");
    } else {
        println!("No user logged in.");
    }
}

/// Validates that a username is non-empty, returning the username or an error message.
///
/// Demonstrates converting `Option` to `Result` with `ok_or`.
fn validate_username(username: Option<&str>) -> Result<String, String> {
    username
        .filter(|name| !name.is_empty())
        .ok_or(String::from("Username is missing"))
        .map(|name| name.to_string())
}

fn main() {
    println!("=== Basic Option creation and match ===");

    // `Some` variant — a value is present.
    let logged_in = get_username(1);
    // `None` variant — no value.
    let not_found = get_username(42);

    println!("logged_in:  {:?}", logged_in);   // Some("Devansh")
    println!("not_found:  {:?}", not_found);   // None

    // Exhaustive match — Rust requires handling both `Some` and `None`.
    match &logged_in {
        Some(name) => println!("Match: user is {name}"),
        None => println!("Match: no user found"),
    }

    // `if let` — convenient when you only care about the `Some` variant.
    if let Some(name) = &logged_in {
        println!("if let: user is {name}");
    }

    // `let else` — extract the value or exit early on `None`.
    let Some(name) = &logged_in else {
        println!("let else: user is missing, skipping");
        return;
    };
    println!("let else: user is {name}");

    println!("\n=== Helper methods ===");

    // `unwrap_or` — provide a default value for `None`.
    println!("unwrap_or (valid id): {}", username_or_default(1));      // Devansh
    println!("unwrap_or (invalid id): {}", username_or_default(99));   // Guest

    // `map` — transform the inner value, preserving `None`.
    let len_valid = username_length(&logged_in);
    let len_missing = username_length(&not_found);
    println!("map length (valid):  {:?}", len_valid);  // Some(7)
    println!("map length (missing): {:?}", len_missing); // None

    // Chaining `map` + `unwrap_or`.
    println!(
        "map + unwrap_or (valid id):  {}",
        username_length_or_default(1)
    ); // 7
    println!(
        "map + unwrap_or (invalid id): {}",
        username_length_or_default(99)
    ); // 0

    // `and_then` — chain fallible operations.
    println!(
        "and_then role (valid id):   {:?}",
        username_role(1)
    ); // Some("admin")
    println!(
        "and_then role (invalid id): {:?}",
        username_role(99)
    ); // None

    println!("\n=== if let for single variant ===");
    greet_if_logged_in(&logged_in);   // Hello, Devansh!
    greet_if_logged_in(&not_found);   // No user logged in.

    println!("\n=== Option to Result conversion ===");
    match validate_username(Some("Devansh")) {
        Ok(name) => println!("Valid username: {name}"),
        Err(err) => println!("Error: {err}"),
    }
    match validate_username(None) {
        Ok(name) => println!("Valid username: {name}"),
        Err(err) => println!("Error: {err}"),
    }

    println!("\nDone!");
}
