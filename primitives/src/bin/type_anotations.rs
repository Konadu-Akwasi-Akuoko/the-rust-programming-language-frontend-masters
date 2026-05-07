fn multiply_two_decimal_numbers(float_a: f64, float_b: f64) -> f64 {
    return float_a * float_b;
}

fn main() {
    const A: f64 = 32.9392932;
    const B: f64 = 45.4583433;
    println!(
        "A({}) multiplied by B({}) is: {}",
        A,
        B,
        multiply_two_decimal_numbers(A, B)
    );
}
