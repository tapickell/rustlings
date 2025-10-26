// primitive_types3.rs
// Create an array with at least 100 elements in it where the ??? is.
// Execute `rustlings hint primitive_types3` or use the `hint` watch subcommand for a hint.


use std::convert::TryInto;

fn main() {
    let a: [i32; 101] = (0..=100).collect::<Vec<_>>()
        .try_into().expect("Iterator size mismatch");
    
    if a.len() >= 100 {
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
    }
}
