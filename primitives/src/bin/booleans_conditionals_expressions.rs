fn main() {
    let mut going = true;

    let number_of_cats: u32 = 2;

    if going {
        println!("Kofi is going");
        going = false
    } else if !going {
        println!("Kofi is not going");
    }

    if !going {
        println!("hw3 Kofi, wank) ooooo, hmmm, waank)")
    }

    let message = if number_of_cats == 1 {
        "Just one cat"
    } else if number_of_cats >= 2 && number_of_cats < 3 {
        "Just two cats"
    } else {
        "So many cats"
    };

    println!("---------Message------------ {}", message)
}
