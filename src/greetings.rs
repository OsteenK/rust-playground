// src/greetings.rs
// `pub` means "public" — visible outside this file

// =============================================================================
// LEARNING NOTES — Q&A SESSION
// =============================================================================
//
// Q: Why write name: &str ?
// -------------------------
// The `&` means "borrow" the string, not take ownership of it.
//
// Rust has strict ownership rules — every value has exactly ONE owner.
// When you pass a value to a function WITHOUT `&`, ownership MOVES into
// the function and the caller loses it:
//
//   fn say_hello(name: String) { ... }  // BAD — moves the string in
//
//   let name = String::from("Manenos");
//   say_hello(name);        // ownership moved here
//   println!("{}", name);  // ERROR: name no longer exists
//
// With `&` you just lend it — the function reads it and gives it back:
//
//   fn say_hello(name: &str) { ... }    // GOOD — borrows the string
//
//   let name = String::from("Manenos");
//   say_hello(&name);       // just lend it
//   println!("{}", name);  // WORKS: you still own it
//
// Think of it like a book:
//   No `&`   → you hand the book to the function. It's gone from your hands.
//   With `&` → you let the function read the book. You keep it.
//
// ---------------------------------------------------------------------------
// Q: Why &str and not &String ?
// ---------------------------------------------------------------------------
// `&str` accepts BOTH string literals and String variables:
//
//   say_hello("Manenos");    // string literal — works
//   say_hello(&my_string);   // String variable — also works
//
// `&String` would only accept String variables, not literals.
// So &str is more flexible — use it whenever you only need to READ a string.
//
// ---------------------------------------------------------------------------
// Q: If the error fires and I call say_hello — do I get "name" or "Manenos"?
// ---------------------------------------------------------------------------
// You'd get "Manenos" (the actual string value), NOT the word "name".
// BUT — you never get anything at all. Rust catches this at COMPILE TIME.
// The program refuses to build. It never runs.
//
// Rust's compiler error looks like:
//
//   error[E0382]: borrow of moved value: `name`
//     | let name = String::from("Manenos");
//     |     ---- move occurs because `name` has type `String`
//     | say_hello(name);
//     |           ---- value moved here
//     | println!("{}", name);
//     |                ^^^^ value borrowed here after move
//
// This is Rust's superpower — use-after-free bugs are IMPOSSIBLE at runtime
// because the compiler rejects them before the program ever executes.
// Compare to C where you'd get a crash or corrupted memory unpredictably.
//
// ---------------------------------------------------------------------------
// Q: Does this mean I'll use borrow (&) a lot?
// ---------------------------------------------------------------------------
// Yes — constantly. `&` is the default way to pass things in Rust.
//
// Simple rule:
//   Reading something       → &T       (borrow)
//   Modifying something     → &mut T   (mutable borrow)
//   Taking ownership        → T        (move — consuming or storing it)
//
// 90% of the time you're just reading, so & is everywhere.
//
//   fn print_name(name: &str) { ... }        // just reading  — &
//   fn add_title(name: &mut String) { ... }  // modifying     — &mut
//   fn save_name(name: String) { ... }       // storing forever — T
//
// You'll get a feel for which one based on what the function DOES with it.
//   Just looks at it  → &
//   Changes it        → &mut
//   Needs to keep it  → no &
//
// =============================================================================
pub fn say_hello(name: &str) {
    println!("Hello, {}!", name);
}

pub fn say_goodbye(name: &str) {
    println!("Goodbye, {}!", name);
}

// No `pub` = private, only usable inside this file
fn secret_greeting() {
    println!("This stays inside greetings.rs");
}
