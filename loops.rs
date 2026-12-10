// Rust has three kinds of loops: loop, while, and for.

fn main(){
    
    // Infinite loops

    //  loop {
    //     println!("again!");
    // }

    let mut counter = 0;

    let result = loop {             // Loop inside let statement
        counter += 1;

        println!("{counter}");

        if counter == 10 {
            break counter * 2;      // break keyword used to stop loop
        }

        
    };

    println!("The result is {result}");
}




fn break_example() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;                          // Break the inner loop
            }
            if count == 2 {
                break 'counting_up;             // Break the outer loop
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}