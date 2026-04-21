fn main() {
    let greeting: &str = "Hello";
    let subject = "World";
    let name = "Akwasi Konadu Akuoko";

    let using_format = format!("{} {}, by Format", greeting, subject);

    println!("{} {}, by {}", greeting, subject, name);
    println!("{}", using_format);

    let crash_reason = "Sever is heated, want's to cool off";

    panic!("I crashed. {}", crash_reason)
}
