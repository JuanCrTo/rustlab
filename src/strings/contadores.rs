pub fn contar_palabras(s: &String) -> () {
    let mut count: i32 = 0;
    let mut en_palabra: bool = false;

    for s in s.chars() {
        if s == ' ' {
            en_palabra = false;
        } else {
            if en_palabra == false {
                count += 1;
                en_palabra = true;
            }
        }
    }

    println!("{count}")
}
