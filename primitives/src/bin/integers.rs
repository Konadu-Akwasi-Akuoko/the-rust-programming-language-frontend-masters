fn divide_two_numbers() -> f64 {
    let a: f64 = 10.0;
    let mut b: f64 = 3.0;

    println!("a divided by b is: {} ", a / b);

    println!("But for f32 this is what you will get");

    let x: f32 = 10.0;
    let y: f32 = 3.0;

    println!("x divided by y is: {} ", x / y);

    b -= 3.00;
    a * b * (x * y) as f64
}

fn main() {
    println!("Value: {}", divide_two_numbers());
}
