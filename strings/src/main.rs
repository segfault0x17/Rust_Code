fn main() {
    // &str type is a string slice, which is a reference to a string. It is immutable and has a fixed size.
    let string_slice: &str = "hello, world!";
    println!("string slice: {}", string_slice);
    println!("=========================================");
    println!("Create a string");
    println!("Version 1: Using String::from()");
    let my_String1 = String::from("Hello world");
    println!("----------------------------------------");
    println!("Version 2: Using to_string()");
    let my_String2 = "Hello world".to_string();
    println!("String 2: {}", my_String2);
    println!("----------------------------------------");
    println!("Version 3: Using format! macro");
    let my_String3 = format!("Hello, {}!", "world");
    println!("String 3: {}", my_String3);

    println!("=========================================");

    println!("String update");
    let mut my_string = String::from("Hello");
    my_string.push_str(" world");
    println!("{}", my_string);

    println!("=========================================");

    println!("String concatenation");
    let string1 = String::from("Hello");
    let string2 = String::from(" world");
    println!("+ operator");
    let concatenated_string = string1 + &string2; // string1 is moved here
    println!("Concatenated string: {}", concatenated_string);
    println!("----------------------------------------");
    println!("Using format! macro");
    let string3 = String::from("Hello");
    let string4 = String::from(" world");
    let concatenated_string2 = format!("{}{}", string3, string4);
    println!("Concatenated string 2: {}", concatenated_string2);

    println!("=========================================");

    println!("String length");
    let name = String::from("Hello world");
    println!("Length: {} bytes", name.len());
}
