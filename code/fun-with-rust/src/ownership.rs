pub fn run() {
    let name = String::from("Rust");
    print_length(&name); // Borrow `name`, so it remains usable below.
    println!("The owner can still use the string: {name}");
}

fn print_length(value: &String) {
    println!("'{value}' has {} bytes.", value.len());
}
