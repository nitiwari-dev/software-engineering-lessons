pub fn run() {
    greet("Rust learner");

    let sum = add(12, 30);
    println!("12 + 30 = {sum}");

    // The final expression is returned without the `return` keyword.
    println!("First character: {:?}", first_character("rust"));
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn add(left: i32, right: i32) -> i32 {
    left + right
}

fn first_character(text: &str) -> Option<char> {
    text.chars().next()
}
