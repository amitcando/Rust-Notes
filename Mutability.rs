fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    main1();
}


fn main1() {
    let x = 5;

    let x = x + 1;  // Both x are differents

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");

    let mut spaces = "   ";
    let spaces = spaces.len();
    println!("{}",spaces);

}