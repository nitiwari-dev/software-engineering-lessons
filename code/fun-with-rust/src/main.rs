mod borrowing;
mod functions;
mod moves;
mod ownership;
mod slices;
mod variables;

fn main() {
    println!("=== Variables ===");
    variables::run();

    println!("\n=== Functions ===");
    functions::run();

    println!("\n=== Ownership ===");
    ownership::run();

    println!("\n=== Moves ===");
    moves::run();

    println!("\n=== Borrowing ===");
    borrowing::run();

    println!("\n=== Slices ===");
    slices::run();
}
