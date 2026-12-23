fn countdown(number: i32){
    if number > 0 { //number > 0, halting condition: A condition where the function stops calling itself and returns a value. 
                    //In this case, the halting condition is when the number is less than or equal to 0.    
        println!("{}", number);
        countdown(number - 1);
    } else {
        println!("Litoff!");
    }

}

fn main() {
    countdown(15);
}
