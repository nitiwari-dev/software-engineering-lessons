pub fn run() {
    let mut message = String::from("hello");

    print_message(&message); // An immutable borrow lets a function read the value.
    add_world(&mut message); // A mutable borrow lets a function change it.
    println!("After the mutable borrow: {message}");
}

fn print_message(message: &String) {
    println!("Read through a shared reference: {message}");
}

fn add_world(message: &mut String) {
    message.push_str(", world!");
}
