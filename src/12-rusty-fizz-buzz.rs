enum FizzBuzzOutput {
    FizzBuzz,
    Fizz,
    Buzz,
    Number(u32)
}

fn fizz_buzz(n: u32) -> FizzBuzzOutput {
    if n % 15 == 0 {
        return FizzBuzzOutput::FizzBuzz;
    } else if n % 3 == 0 {
        return FizzBuzzOutput::Fizz;
    } else if n % 5 == 0 {
        return FizzBuzzOutput::Buzz;
    }

    FizzBuzzOutput::Number(n)
}

fn main() {
    for i in 1..=100 {
        match fizz_buzz(i) {
            FizzBuzzOutput::FizzBuzz => println!("FizzBuzz"),
            FizzBuzzOutput::Fizz => println!("Fizz"),
            FizzBuzzOutput::Buzz => println!("Buzz"),
            FizzBuzzOutput::Number(n) => println!("{}", n),
        }
    }
}
