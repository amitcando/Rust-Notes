fn main(){

    // Rust’s char type is 4 bytes in size and represents a Unicode scalar value, which means it can represent a lot more than just ASCII.

    let x = 'd';
    let z: char = 'Z';              // with explicit type annotation
    let heart_eyed_cat = '😻';

    println!("{} {} {}",x,z,heart_eyed_cat);
}