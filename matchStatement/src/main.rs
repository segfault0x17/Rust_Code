fn main() {
    let day = 5;
    match day {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sunday"),
        _ => println!("Invalid day"),
    }
    //  using | operator to match multiple patterns
    let dia = 3;
    match dia {
        1 | 2 | 3 | 4 | 5 => println!("Weekday"),
        6 | 7 => println!("Weekend"),
        _ => println!("Invalid day"),
    }
    // using ..= operator to match a range of values
    let age = 15;
    match age {
        0..=12 => println!("Child"),
        13..19 => println!("Teenager"),
        20..=64 => println!("Adult"),
        65..=110 => println!("Senior"),
        _ => println!("Invalid age"),
    }
    // match with a return value
    let number = 7;
    let result = match number {
        1 => "One",
        2 => "Two",
        3 => "Three",
        4 => "Four",
        5 => "Five",
        6 => "Six",
        7 => "Seven",
        8 => "Eight",
        9 => "Nine",
        _ => "Invalid number",
    };
    println!("Result: {}", result);
}