
// Rust code uses snake case as the conventional style for function and variable names, in which all letters are lowercase and underscores separate words.

fn main() {
    println!("Hello, world!");

    another_function();
    another_function_integer(5);
    another_function_char('A');
    another_function_bool(true);
    another_function_float(5.6);
    print_labeled_measurement(5, 'h');  // Multiple type of arugments
    test();

    let x = five();
    println!("The value of x is: {x}");

    let y = five_pluse(5);
    println!("The value of y is: {y}");
}

fn another_function() {
    println!("Another function.");
}

// Parameters

fn another_function_integer(x: i32) {
    println!("The value of x is: {x}");
}

fn another_function_char(x: char) {
    println!("The value of x is: {x}");
}

fn another_function_bool(x: bool) {
    println!("The value of x is: {x}");
}

fn another_function_float(x: f64) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

// Statements and Expressions

fn test() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is: {y}");
}

// Functions with Return Values

fn five() -> i32 {
    5
}

// There are no function calls, macros, or even let statements in the five function—just the number 5 by itself. That’s a perfectly valid function in Rust. Note that the function’s return type is specified too, as -> i32.


fn five_pluse(x:i64) -> i64{
    x + 5                       // Do not put semicolon here otherwise it's become statement
}