pub fn run() {
    // Bindings are immutable by default. Add `mut` when reassignment is needed.
    let language = "Rust";
    let mut year = 2021;
    year += 1;

    // Shadowing creates a new binding with the same name.
    let year = year.to_string();

    const MAX_LESSONS: usize = 6;
    println!("Learning {language} in {year}; this demo has {MAX_LESSONS} lessons.");
}
