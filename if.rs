fn main(){

    let num = 56;

    // If-else statement

    if  num > 6 {
        println!("Greater");
    } else {
        println!("Less");
    }

    // if statement

    if num > 8 {
        println!("Big");        // here if condition is false then skip this statement and move to next code
    }

    // else-if statement

    if  num == 6 {
        println!("equal");
    } else if num > 60 {
        println!("Less");
    } else {
        println!("Default");
    }


}