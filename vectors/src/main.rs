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
you can still use it later in your program.\n");

    let mut numbers = vec![10, 2, 34, 46, 15];
    numbers.sort();
    println!("Sorted vector: {:?}\n", numbers);

    fruits.sort();
    println!("Sorted fruits vector: {:?}\n", fruits);

    numbers.reverse();
    println!("Reverse the vector: {:?}\n", numbers);

    println!("The vector is empty: {}\n", numbers.is_empty());

    println!("The vector contains 99: {}\n", numbers.contains(&99));

    println!("The vector has an item at position: {:?}\n", numbers.iter().position(|x| *x == 34));
    // The result is Some(1), because "34" is at index 1. 

    println!("largest item: {:?}", numbers.iter().max()); 
    println!("smallest item: {:?}", numbers.iter().min());
}
