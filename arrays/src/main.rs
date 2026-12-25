fn main() {
    println!("Creating an array of 5 elements");
    let mut numbers = [1, 2, 3, 4, 5];
    println!("Array: {:?}", numbers); // {:?} is a placeholder for the array to be printed

    println!("Print first element of the array: {}\n", numbers[0]);

    numbers[2] = 50;

    println!("update array: {:?}\n", numbers);

    println!("This array has {} elements\n", numbers.len());

    println!("Iterating through the array using a for loop:");
    let fruits = ["mango", "apple", "banana"];
    for fruit in fruits {
        println!("{}", fruit);
    }
}
