fn main() {
    let greeting: &str = "Hello";
    let subject = "World";
    let name = "Akwasi Konadu Akuoko";

    let using_format = format!("{} {}, by Format", greeting, subject);

    println!("{} {}, by {}", greeting, subject, name);
    println!("{}", using_format);

    // let crash_reason = "Sever is heated, want's to cool off";
    // panic!("I crashed. {}", crash_reason);

    // Floats

    println!("===================FLOATS=======================");
    let x = 1.1;
    let mut y = 3.6;

    println!("x times y is: {:.2}", (x * y));

    y = 5.7;

    println!("x times y is: {:.2}", (x * y));
}
