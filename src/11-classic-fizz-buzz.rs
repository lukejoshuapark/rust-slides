fn fizz_buzz(n: u32) {
    if n % 15 == 0 {
        println!("FizzBuzz");
    } else if n % 3 == 0 {
        println!("Fizz");
    } else if n % 5 == 0 {
        println!("Buzz");
    } else {
        println!("{}", n);
    }
}

fn main() {
    for i in 1..=100 {
        fizz_buzz(i);
    }
}
