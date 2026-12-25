fn main() {
    println!("Create a vector of 5 elements");
    let mut fruits = vec!["mango", "apple", "banana", "grapes", "orange"];
    println!("Vector: {:?}", fruits); // {:?} is a placeholder for the vector to be printed
    fruits.push("watermelon");
    println!("Updated vector: {:?}\n", fruits);

    println!("Access Vector: The first element of the vector is: {}\n", fruits[0]);

    println!("Remove an element from the vector: {:?}", fruits.pop());
    println!("Vector after pop: {:?}", fruits);

    fruits.insert(3, "melon");
    println!("Add in a specific position: {:?}\n", fruits);

    println!("remove the first item from the vector: {:?}", fruits.remove(0));
    println!("Vector: {:?}", fruits);

    println!("This vector has {} elements\n", fruits.len());

    for fruit in &fruits {
        println!("{}", fruit);
    }

    println!("\nWhen you loop through a vector without &, the values are moved out, 
and you can no longer use the vector. But when you borrow the vector using &, 
you can still use it later in your program.");
}
