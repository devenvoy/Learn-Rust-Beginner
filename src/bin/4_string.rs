#![allow(unused_variables,dead_code)]

use unicode_segmentation::UnicodeSegmentation;

/**
 * String
 * 
 * - UTF-8 encoded
 * - String Creation with String::from, to_string, to_owned , "..."
 * - String Slices with &str
 * - String Methods: len, is_empty, push, push_str, pop, remove, insert, insert_str, replace, split, trim, to_uppercase, to_lowercase
 * - String Concatenation with + operator and format! macro
 * - String Iteration with chars and bytes
 * - String Comparison with == operator and cmp method
 * - String Formatting with format! macro
 * - String Conversion with parse and to_string
 * - String Memory Management with capacity, reserve, shrink_to_fit
 * - String Safety with safe indexing and slicing
 * - String Performance with efficient memory allocation and reuse
 *
 * - graphemes = user-perceived characters, which may consist of multiple Unicode code points. For example, the letter "é" can be represented as a single code point (U+00E9) or as a combination of two code points (U+0065 U+0301). The grapheme cluster for "é" is the same regardless of how it is represented in Unicode.
 */


fn main(){

    // String Creation

    // string slice , immutable , 
    let s1 = "Hello, world!";
    // string , mutable , heap allocated
    let s2 = String::from("Hello, Rust!");
    // string literal to String
    let s3 = "String in Rust are UTF-8 encoded.".to_string();
    // string literal to String using to_owned
    let s4 = "Hello, World!".to_owned();
    // string slice from String
    let s5 = &s4[..];

    println!("s5: {}", s5);


    // String Methods to manipulate strings
    let mut s  = String::from("Foo");
    
    // push_str appends a string slice to the String
    s.push_str("Bar");
    println!("{}",s);

    // replace_range replaces a range of the String with another string slice
    s.replace_range(.., "Baz");
    println!("{}",s);

    // insert inserts a character at a specified index
    s.insert(3, 'Q');
    println!("{}",s);
    
    // insert_str inserts a string slice at a specified index
    s.insert_str(3, "uux");
    println!("{}",s);

    // remove removes a character at a specified index
    s.remove(3);
    println!("{}",s);

    // pop removes the last character from the String and returns it
    s.pop();
    println!("{}",s);

    // trim removes leading and trailing whitespace from the String
    let trimmed_s = s.trim();
    println!("{}", trimmed_s);

    // to_uppercase returns a new String with all characters in uppercase
    let uper_s = s.to_uppercase();
    println!("{}", uper_s);

    // to_lowercase returns a new String with all characters in lowercase
    let lower_s = s.to_lowercase();
    println!("{}", lower_s);

    // split splits the String into an iterator of string slices based on a delimiter
    s.split_whitespace().for_each(|word| println!("{}", word));
    println!("Length: {}", s.len());
    println!("{}", s);

    // String Concatenation
    let s6 = String::from("Hello, ");
    let s7 = String::from("Rust!");
    // String must be first operand and &str must be second operand
    let s8 = s6 + &s7; // s6 is moved here and cannot be used anymore
    println!("{}", s8);

    let tick = String::from("Tick");
    let tack = String::from("Tack");
    let toe = String::from("Toe");

    let ttt = format!("{}-{}-{}", tick, tack, toe);
    println!("{}", ttt);

    let s11 = ["First", "Second"].concat();
    println!("{}", s11);

    let s12 = ["First", "Second"].join(" ");
    println!("{}", s12);

    let s13 = format!("{} {}", "First", "Second");
    println!("{}", s13);

    let s14  = concat!("First", "Second");
    println!("{}", s14);


    // Indexing and Slicing Strings

    let s15 = String::from("🦀🦀🦀🦀🦀");

    // println!("{}", &s15[0]);   // This will not compile because Rust does not allow indexing into a String with an integer index due to the variable byte length of UTF-8 characters.
    
    // However, you can slice a String using a range of byte indices, but you must ensure that the range is valid and does not split a character in half.
    println!("{}", &s15[..4]);

    // Iteration over characters and bytes 

    // Iterating over bytes of a string
    for b in "नमस्ते".bytes() {
        print!("{} ", b);
    }
    println!();

    // Iterating over characters of a string
    // ( 'न',  'म', 'स', '  ् ',  'त', '  े '   )
    for c in "नमस्ते".chars() {
        print!("{}  ", c);
    }
    println!();

    // Iterating over graphemes of a string
    for c in "नमस्ते".graphemes(true) {
        print!("{}", c);
    }
    println!();


    // Deref coercion - string slices can be coerced to &str when passed to functions that expect &str 
    // This is because String implements the Deref trait, which allows it to be treated as a &str when needed.

    let s21 = String::from("Rust");
    let s22 =  "Hellow World";

    my_function(&s21);
    my_function(s22);

}

fn my_function(s: &str) -> String{
    format!("The string is: {}", s)
}    