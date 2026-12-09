fn main(){

    let a: [i32; 5] = [1, 2, 3, 4, 5];      // with explicit type annotation i32 is type and 5 is number of elements

    let name = ["Amit","Aman","Sumit","Hemant","Nilesh","Pankaj"];

    let months = ["January", "February", "March", "April", "May", "June", "July","August", "September", "October", "November", "December"];

    let a = [3; 5];  // we can write this statement to like this where 5 is number of elements and 3 is elements let a = [3, 3, 3, 3, 3];




    let x = name[0];
    println!("{}",x);

    println!("{}",name[1]);

    checkArrayIndex();

}

use std::io;

fn checkArrayIndex() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at index {index} is: {element}");
}