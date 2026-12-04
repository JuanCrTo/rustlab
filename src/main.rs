mod strings;

use std::println;
use strings::contadores;

fn main() {
    let s2: String = String::from("Rust es genial");
    contadores::contar_palabras(&s2);
    println!("{s2}");
}
