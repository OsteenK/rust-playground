// src/utils/formatter.rs
pub fn shout(text: &str) -> String {
    text.to_uppercase()
}

pub fn whisper(text: &str) -> String {
    text.to_lowercase()
}

// =============================================================================
// LEARNING NOTES — Q&A SESSION (stemmed from this file)
// =============================================================================
//
// Q: shout and whisper — are these predefined Rust functions?
// -----------------------------------------------------------
// No. They are custom names I made up. The actual Rust built-ins are:
//
//   text.to_uppercase()  // built into Rust — converts whole string to UPPERCASE
//   text.to_lowercase()  // built into Rust — converts whole string to lowercase
//
// The function names mean nothing to Rust. Could be named anything:
//   pub fn banana(text: &str) -> String { text.to_uppercase() }  // same result
//
// Pattern is always:
//   pub fn YOUR_CHOSEN_NAME(params) -> return_type { logic }
//
// ---------------------------------------------------------------------------
// Q: Does text.to_uppercase() make the WHOLE text uppercase?
// ---------------------------------------------------------------------------
// Yes, every character:
//
//   "hello world".to_uppercase()  // "HELLO WORLD"
//   "hello WORLD".to_uppercase()  // "HELLO WORLD"
//   "hElLo WoRlD".to_uppercase()  // "HELLO WORLD"
//
// ---------------------------------------------------------------------------
// Q: What if I wanted only the FIRST letter uppercase?
// ---------------------------------------------------------------------------
// Rust has no built-in for that. You do it manually:
//
//   pub fn capitalize(text: &str) -> String {
//       let mut chars = text.chars();
//       match chars.next() {
//           None        => String::new(),
//           Some(first) => first.to_uppercase().to_string() + chars.as_str(),
//       }
//   }
//
//   capitalize("hello world")  // "Hello world"
//   capitalize("manenos")      // "Manenos"
//
//   - text.chars()         — splits string into individual characters
//   - chars.next()         — grabs the first character
//   - first.to_uppercase() — uppercases just that one character
//   - + chars.as_str()     — glues the rest of the string back unchanged
//   - match handles the edge case where string is empty (None)
//
// ---------------------------------------------------------------------------
// Q: What is `mut`?
// ---------------------------------------------------------------------------
// mut = mutable = the variable is ALLOWED TO CHANGE.
//
// In Rust, variables are FROZEN by default:
//
//   let name = "manenos";
//   name = "other";       // ERROR — cannot change it
//
// Adding mut unfreezes it:
//
//   let mut name = "manenos";
//   name = "other";       // WORKS
//
// Rust freezes by default for safety — accidental mutation is a common bug.
// If a variable changes, you must say so upfront with `mut`.
//
// In the capitalize example `let mut chars = text.chars()` needs mut because
// chars.next() CONSUMES the first character — it modifies chars as it reads.
// Without mut, Rust won't allow calling .next() on it.
//
// ---------------------------------------------------------------------------
// Q: If I set mut name = "manenos" then later name = "other" — is name now "other"?
// ---------------------------------------------------------------------------
// Yes. Same variable, new value. Old value is replaced:
//
//   let mut name = "manenos";
//   println!("{}", name);  // manenos
//   name = "other";
//   println!("{}", name);  // other
//
// ---------------------------------------------------------------------------
// Q: Does mut work the same in every scenario?
// ---------------------------------------------------------------------------
// Yes — same rule for numbers, booleans, structs, anything:
//
//   let mut score = 0;
//   score = 10;             // now 10
//   score = score + 5;      // now 15
//
//   let mut is_active = true;
//   is_active = false;      // now false
//
//   let mut name = "manenos";
//   name = "other";         // now "other"
//
// If the value needs to change at any point, add mut when you declare it.
//
// ---------------------------------------------------------------------------
// Q: If code above uses the variable, then I change it below — which value
//    does the code above see?
// ---------------------------------------------------------------------------
// Rust reads TOP TO BOTTOM. Code sees whatever the variable holds AT THAT MOMENT:
//
//   let mut name = "manenos";
//
//   println!("{}", name);        // manenos  ← before the change
//
//   name = "other";
//
//   println!("{}", name);        // other    ← after the change
//
// Real example:
//
//   let mut name = "manenos";
//   greetings::say_hello(name);  // Hello, manenos!
//   name = "other";
//   greetings::say_hello(name);  // Hello, other!
//
// Code above the change sees the old value. Code below sees the new value.
//
// =============================================================================
