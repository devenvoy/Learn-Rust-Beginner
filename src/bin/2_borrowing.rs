/**
 * Borrowing
 * 
 * - Rules:
 *   1. At Any given time, You can have either one mutable reference or any number of immutable references.
 *   2. References must always be valid.
 * 
 * - Problems these rules solve:
 *  1. Dangling pointers - Ex: A pointer that points to Invalid memory location. Rust prevents this by enforcing ownership and borrowing rules.
 *  2. Data races - Ex: two threads try to read and write to the same memory location at the same time. and result are non-deterministic.
 * 
 */


fn main(){

    let mut s1 = String::from("Rust"); 

    let r1 = &s1;  // immutable reference to s1

    // error due ro violation of rule 1, because we are trying to create a mutable reference while an immutable reference exists.
    // let r2  = &mut s1;

    // clone not always resource efficient, so we can use borrowing to avoid cloning and still use the value in the function.
    print_string(&r1);

    let r2 = &mut s1; // mutable reference to s1

    add_to_string(r2); // borrowing the mutable reference to the function, so we can modify the value without taking ownership of it.

    println!("s1 is: {}", s1);
}

// Borrowing is a way to let a function use a value without taking ownership of it.
// it doen't need take ownership of the value ,and manage its memory , bcs it just printing the value 
fn print_string(s: &String) {
    println!("{}", s);
}

fn add_to_string(p1: &mut String){
    p1.push_str(" is awesome!");
}


// this will cause a dangling pointer error, because s will be dropped at the end of this function, and the reference will point to invalid memory location.
fn generate_string() -> &String {
    let s = String::from("Ferris!");
    &s 
}