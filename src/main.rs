// src/main.rs — ROOT FILE
// Flat files: declare directly
mod greetings;
mod math;

// Folder modules: declare the folder name (Rust finds utils/mod.rs automatically)
mod utils;

// Bring specific things into scope
use math::add;
use utils::formatter;

fn main() {
    // flat file — math.rs
    let sum = add(3, 5);
    println!("3 + 5 = {}", sum);

    // flat file — math.rs (full path, no `use`)
    let product = math::multiply(3, 5);
    println!("3 * 5 = {}", product);

    // flat file — greetings.rs
    greetings::say_hello("Manenos");

    // nested file — utils/formatter.rs (via utils/mod.rs)
    let loud = formatter::shout("hello from formatter");
    println!("{}", loud);

    let quiet = formatter::whisper("HELLO AGAIN");
    println!("{}", quiet);
}
