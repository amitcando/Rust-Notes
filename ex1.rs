// Convert temperatures between Fahrenheit and Celsius.

fn main(){
    println!("98.6°F is {}°C",ftoc(98.6 as f64));
    println!("25°C is {}°F",ctof(25 as f64));
}

// Fahrenheit to Celsius (°F to °C)

fn ftoc(f:f64) -> f64{
    (5.0 / 9.0)*(f-32.0)
}

// Celsius to Fahrenheit (°C to °F)

fn ctof(c:f64) -> f64{
    (9.0 / 5.0)*c + 32.0
}