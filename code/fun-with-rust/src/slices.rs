pub fn run() {
    let sentence = String::from("Rust makes systems programming fun");
    let first_word = first_word(&sentence);
    let excerpt = &sentence[0..4];

    println!("First word slice: '{first_word}'");
    println!("String slice for the first four bytes: '{excerpt}'");
    println!("The original string is still available: '{sentence}'");
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
