// Integer data type belong under Scalar data type


// Length	                Signed	    Unsigned
// 8-bit	                i8	        u8
// 16-bit	                i16	        u16
// 32-bit	                i32	        u32
// 64-bit	                i64	        u64
// 128-bit	                i128	    u128
// Architecture-dependent	isize	    usize/


// For Signed variant value formula =>  −(2^(n − 1)) to 2^(n − 1) − 1  It may be negative or positive
// For Unsigned variant value formula =>  0 to 2^(n) − 1  Only positive 


fn main(){

    let mut x = 10;
    x = 20;
    println!("{}",x);

    let y = 10;             // In rust all variable are immutable by default
    println!("{}",y);

    unsigned();
    signed();
    constent();


}

fn unsigned(){

    println!("This is UnSigned value");

    let a:u8 = 20;
    println!("{}",a);

    let b:u16 = 30;
    println!("{}",b);

    let c:u32 = 40;
    println!("{}",c);

    let d:u64 = 50;
    println!("{}",d);

    let e:u128 = 60;
    println!("{}",e);

}

fn signed(){

    println!("This is Signed value");

    let a:i8 = 20;
    println!("{}",a);

    let b:i16 = 30;
    println!("{}",b);

    let c:i32 = 40;
    println!("{}",c);

    let d:i64 = 50;
    println!("{}",d);

    let e:i128 = 60;
    println!("{}",e);

}

fn constent(){

    println!("This is Constant value");

    const NUMBER_OF_BONES:u32 = 208;
    println!("{}",NUMBER_OF_BONES);

}