//Using a while loop to run code while a condition evaluates to true

fn main() {
    let mut number = 3;

    while number != 0 {                 // In while loops we need to add condtions before entring loops
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}


// You can choose to use the while construct to loop over the elements of a collection, such as an array.

fn arr() {
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }
}