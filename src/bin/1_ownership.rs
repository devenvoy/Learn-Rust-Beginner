fn main() {
    // heap allocated string
    let s1 = String::from("Rust");
    // deep copy with clone method
    // otherwise, s1 would be moved to s2 and s1 would no longer be valid
    let s2 = s1.clone();

    // ownership of the returned string is moved to s3
    let s3 = generate_string(); 

    // ownership of s2 is moved to the function, and then returned back to s4
    let s4 = add_to_string(s2);

    // pass a clone of s1 to the function, so s1 remains valid after the function call
    print_string(s1.clone()); 

    println!("s1: {}", s1);
    println!("s3: {}", s3);
    println!("s4: {}", s4);

    let x = 10;
    let y = x; // shallow copy for primitive types 
    // this copy only works for primitive types, because they implement the Copy trait and stored on the stack
    println!("x: {}, y: {}", x, y);
}

fn print_string(p1: String) {
    // ownership of p1 is moved to this function, so p1 will be dropped at the end of this function
    println!("{p1}");
}

fn generate_string() -> String {
    let s = String::from("Ferris!");
    s // ownership of s is moved to the caller
}

// ownership of p1 is moved to this function, and then returned back to the caller
fn add_to_string(mut p1: String) -> String {
    p1.push_str(" is awesome!");
    p1
}
