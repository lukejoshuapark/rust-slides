fn add_five(num: &mut i32) {
    *num += 5;
}

fn main() {
    let mut value = 10;
    add_five(&mut value);
    println!("Value after adding five: {}", value);
}
