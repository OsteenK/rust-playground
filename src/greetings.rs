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
// OWNERSHIP — DEEP DIVE
// =============================================================================
//
// THE CORE RULE (say it once, remember it forever):
//   Every value has exactly one owner. When the owner is done, the value is gone.
//
// ---------------------------------------------------------------------------
// What is an "owner"?
// ---------------------------------------------------------------------------
// A variable. That's all. When you write:
//
//   let name = String::from("Manenos");
//
// `name` is the owner of that string. Not Rust. Not memory. `name`.
//
// ---------------------------------------------------------------------------
// What does "gone" mean?
// ---------------------------------------------------------------------------
// When the owner goes out of scope (the `}` that closes its block), Rust
// automatically frees the memory. No garbage collector. No manual free().
// Just automatic cleanup at the closing brace.
//
//   fn main() {
//       let name = String::from("Manenos");  // name is born, owns the string
//       println!("{}", name);
//   }   // ← name dies here. String is freed. Memory released.
//
// You never have to think about freeing memory. Rust does it the moment
// the owner leaves scope.
//
// ---------------------------------------------------------------------------
// The Move — ownership transfers
// ---------------------------------------------------------------------------
// When you assign one variable to another, ownership MOVES. The old variable is dead.
//
//   let a = String::from("hello");
//   let b = a;               // ownership MOVED to b
//
//   println!("{}", a);       // ERROR — a is dead, b owns it now
//   println!("{}", b);       // WORKS
//
// Think of it like a deed to a house. You can only have one owner at a time.
// When you sign it over to `b`, you no longer own it. `a` is just an empty name.
//
// WHY? To prevent double-free bugs.
// If both `a` and `b` pointed to the same memory:
//   - when `a` goes out of scope → memory freed
//   - when `b` goes out of scope → memory freed AGAIN
// That's freeing the same memory twice — a classic C bug that causes crashes
// and security holes. Rust's solution: only one owner. Only one cleanup.
//
// ---------------------------------------------------------------------------
// The Move into functions
// ---------------------------------------------------------------------------
// Same rule applies when calling functions:
//
//   fn eat(s: String) {
//       println!("{}", s);
//   }   // s dies here, string is freed
//
//   fn main() {
//       let name = String::from("Manenos");
//       eat(name);               // ownership MOVED into eat()
//       println!("{}", name);    // ERROR — name is dead
//   }
//
// eat() consumed name. It's gone. This feels harsh — which is exactly
// why borrowing exists.
//
// ---------------------------------------------------------------------------
// Borrowing (&) — use without taking
// ---------------------------------------------------------------------------
// Borrowing lets a function READ a value without owning it.
// Ownership stays with the original variable.
//
//   fn read(s: &String) {
//       println!("{}", s);
//   }   // s (the borrow) dies here, but the STRING is still alive
//
//   fn main() {
//       let name = String::from("Manenos");
//       read(&name);             // lend it
//       println!("{}", name);    // WORKS — you still own it
//   }
//
// The function gets a reference (a pointer to the data), uses it, then
// the reference disappears. The actual string stays alive because `name` owns it.
//
// ---------------------------------------------------------------------------
// Mutable borrowing (&mut) — borrow AND change
// ---------------------------------------------------------------------------
// Regular & is read-only. To let a function MODIFY your value, lend with &mut:
//
//   fn add_exclamation(s: &mut String) {
//       s.push_str("!");
//   }
//
//   fn main() {
//       let mut name = String::from("Manenos");  // must be mut too
//       add_exclamation(&mut name);
//       println!("{}", name);   // "Manenos!"
//   }
//
// Two things required:
//   1. The variable must be declared `mut`
//   2. You pass it as `&mut`
//
// ---------------------------------------------------------------------------
// The one rule of mutable borrowing
// ---------------------------------------------------------------------------
// You can only have ONE mutable borrow at a time.
//
//   let mut name = String::from("Manenos");
//
//   let a = &mut name;
//   let b = &mut name;   // ERROR — can't have two mutable borrows
//
// WHY? If two parts of your code could modify the same value simultaneously,
// you'd get data races — unpredictable bugs where one change overwrites another.
// Rust makes this impossible at compile time.
//
// ---------------------------------------------------------------------------
// Immutable borrows — you can have many
// ---------------------------------------------------------------------------
// Unlike mutable borrows, you can have as many read-only borrows as you want:
//
//   let name = String::from("Manenos");
//
//   let a = &name;
//   let b = &name;
//   let c = &name;   // all fine — everyone's just reading
//
//   println!("{} {} {}", a, b, c);  // WORKS
//
// Reading simultaneously is safe. Nobody's changing anything, no conflict.
//
// ---------------------------------------------------------------------------
// The rule you can't break — no mixing & and &mut
// ---------------------------------------------------------------------------
// You cannot mix mutable and immutable borrows at the same time:
//
//   let mut name = String::from("Manenos");
//
//   let reader = &name;          // immutable borrow
//   let writer = &mut name;      // ERROR — can't mutate while someone's reading
//
// WHY? Imagine writer changes the string while reader is mid-read.
// reader would see corrupted or unexpected data. Rust blocks this entirely.
//
// ---------------------------------------------------------------------------
// Summary — the 3 borrow rules
// ---------------------------------------------------------------------------
//   1. Only ONE &mut borrow at a time       → prevents conflicting writes
//   2. Can't mix & and &mut                 → prevents reading corrupted data
//   3. Borrows can't outlive the owner      → prevents dangling pointers
//
// ---------------------------------------------------------------------------
// The big picture — what ownership gives you
// ---------------------------------------------------------------------------
//   Double-free crash          → only one owner, freed once
//   Use-after-free crash       → compiler rejects it at build time
//   Data race                  → only one &mut borrow allowed
//   Garbage collector pauses   → no GC needed, cleanup is automatic and instant
//   Null pointer crash         → Rust has no null (uses Option<T> instead)
//
// Every one of these bugs is IMPOSSIBLE to ship in Rust.
// The compiler catches them all before the program ever runs.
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
