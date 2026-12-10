/**
 * Slice
 * - Slices are references to a contiguous sequence of elements in a collection.
 * - They allow you to view a portion of an array or a vector without taking ownership of the data.
 * 
 * Description:
 * - [start..end] - This syntax creates a slice that includes elements from index start up to, but not including, index end.
 * - [start..] - This syntax creates a slice that includes elements from index start to the end of the collection.
 * - [..end] - This syntax creates a slice that includes elements from the beginning of the collection up to, but not including, index end.
 * - [..] - This syntax creates a slice that includes all elements of the collection.
 */

 fn main() {
    let arr = [1, 2, 3, 4, 5];

    // Creating a slice of the array
    let slice: &[i32] = &arr[1..4]; // This will create a slice containing elements 2, 3, and 4

    println!("Slice: {:?}", slice); // Output: Slice: [2, 3, 4]

    let vec = vec![10, 20, 30, 40, 50];

    // Creating a slice of the vector
    let vec_slice: &[i32] = &vec[2..]; // This will create a slice containing elements 30, 40, and 50

    println!("Vector Slice: {:?}", vec_slice); // Output: Vector Slice: [30, 40, 50]

    let tweet = String::from(
        "This is my tweet and it's very very long!"
    );

    // Creating a slice of the string
    let trimmed_tweet: &str = &tweet[..20];

    println!("Trimmed Tweet: {:?}", trimmed_tweet); 
    // Output: Trimmed Tweet: "This is my tweet and"
}