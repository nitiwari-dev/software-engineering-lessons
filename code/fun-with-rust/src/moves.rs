pub fn run() {
    let original = String::from("owned data");
    let new_owner = original; // Ownership moves; `original` is no longer usable.

    println!("The new owner has: {new_owner}");

    // Integers implement Copy, so assignment copies the value instead of moving it.
    let first_count = 3;
    let second_count = first_count;
    println!("Both copied integers are usable: {first_count} and {second_count}");
}
