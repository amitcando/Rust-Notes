// Generate the nth Fibonacci number.

fn main() {
    find_number(6);
    find_sequence(6);
}

// Find the nth Fibonacci number.

fn find_number(n: i128) {
    if n < 0 {
        println!("You entered a negative number");
        return;
    }

    let mut a: i128 = 0;
    let mut b: i128 = 1;

    for _ in 0..n {
        let c = a + b;
        a = b;
        b = c;
    }

    println!("Number is {a}");
}

// Generate the Fibonacci sequence.

fn find_sequence(n: i128) {
    if n < 0 {
        println!("You entered a negative number");
        return;
    }

    let mut a: i128 = 0;
    let mut b: i128 = 1;

    for _ in 0..=n {
        print!("{a} ");

        let c = a + b;
        a = b;
        b = c;
    }

    println!();
}