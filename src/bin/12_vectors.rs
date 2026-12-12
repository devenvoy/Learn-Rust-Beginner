#![allow(unused, dead_code)]
/**
 * Vector (Vec<T>)
 *
 * - Dynamic array type, similar to ArrayList in Java or std::vector in C++.
 * - Owned collection of elements.
 * - Elements must have a known type T.
 * - Vectors grow and shrink as needed on the heap.
 * - Key methods: push, pop, insert, remove, len, capacity.
 *
 * - Usage Examples:
 *  * Creating an empty vector: let mut v: Vec<T> = Vec::new();
 *  * Creating a vector with contents (vec! macro): let v = vec!["A", "B", "C"];
 *  * Pushing elements: v.push(item);
 *  * Removing last element: v.pop();
 *  * Getting length: v.len();
 *  * Checking capacity: v.capacity();
 *  * Inserting at index: v.insert(index, item);
 *  * Removing at index: v.remove(index);
 *  * Getting a reference slice: let slice = &v[..];
 *
 * - Key Concepts:
 *  * Ownership: The vector owns all its elements. When the vector goes out of scope, all elements are dropped.
 *  * Borrowing: You can borrow the vector (e.g., `&v`) or borrow its elements (e.g., `&v[0]`) without taking ownership.
 *  * Generics: Vectors are generic (`Vec<T>`), so you must specify the type of elements it will hold.
 *  * Performance: Push/Pop at the end are typically O(1) amortized. Insert/Remove in the middle are O(n) because elements need to be shifted.
 *
 * - Differences from Array:
 *  * Array: Fixed size at compile time.
 *  * Vector: Dynamic size, managed on the heap.
 */
fn main() {
    // 1. Creation using vec! macro (idiomatic way)
    let mut v1: Vec<String> = vec![
        String::from("One"),
        String::from("Two"),
        String::from("Three"),
    ];

    println!("Vector from vec! macro: {:?}", v1);

    // 2. Creation empty and pushing (runtime growth)
    let mut v2: Vec<i32> = Vec::new();
    v2.push(10);
    v2.push(20);
    println!("Vector after pushing: {:?}", v2);

    // 3. Accessing and manipulating elements
    // let x = &v1[0];   // panic if index is wrong
    if let Some(element) = v1.get(1) {
        println!("Element at index 1: {}", element);
    }

    // pop last element
    let popped = v2.pop();
    if let Some(item) = popped {
        println!("Popped element: {}", item);
    }

    // insert element
    v1.insert(0, String::from("Zero"));
    println!("Vector after insert: {:?}", v1);

    // remove element
    let s = v1.remove(0);
    println!("Vectore after remove: {:?}", v1);

    for i in &mut v1 {
        i.push_str("!");
    }

    println!("\nVector v1");
    for s in &v1 {
        println!("{s}");
    }

    let mut v3 = vec![];

    // v1 is syntax suger by rust for v1.into_iter() which return iterator
    for s in v1 {
        v3.push(s);
    }

    // v1 is moved to v3 ; now v1 can not be used
    // for s1 = v1.get(2); // error

    println!("\nVector v3");
    for s in &v3 {
        println!("{s}");
    }
}
