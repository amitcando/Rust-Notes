fn main(){

     let tup: (i32, f64, u8) = (500, 6.4, 1);       // with explicit type annotation
     let (x, y, z) = tup;

    println!("The value of x is: {x} and y is: {y} and z is: {z}");

    tu();
    ttup();

}

fn tu(){

    let tup = (500, 6.4, 1);                // without explicit type annotation
    let (x, y, z) = tup;

    println!("The value of x is: {x} and y is: {y} and z is: {z}");

}

fn ttup() {

    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;                 // This is the second method to access tuple value

    let six_point_four = x.1;

    let one = x.2;

    println!("{} {} {}",five_hundred,six_point_four, one);

}