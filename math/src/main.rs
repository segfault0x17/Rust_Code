fn main() {
    
    let b: i32 = -15;
    let c = b.abs();
    
    println!("The absolute value is: {}", c);
    let d: f32 = 36.0;
    
    println!("The square root of {} is: {}", d, d.sqrt());
    let e: i32 = 64;
    
    println!("The square root of {} is: {}", e, e.isqrt());
    let f: i32 = 81;
    
    println!("The power of {} is: {}", f, f.pow(3));
    
    let x: i32 = 5;
    let y: i32 = 10;
    let a = x.min(y);
    let z = x.max(y);
    println!("The min value is: {}", a);
    println!("The max value is: {}", z);

    let g: f64 = 4.6;
    let g1: f64 = 4.4;
    println!("nearest integer to {}: {}", g, g.round());
    println!("nearest integer to {}: {}", g1, g1.round());
    println!("floor of {}: {}", g, g.floor());
    println!("ceil of {}: {}", g, g.ceil());
}
