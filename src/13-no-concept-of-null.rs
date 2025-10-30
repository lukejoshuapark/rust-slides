/*
enum Option<T> {
    None,
    Some(T)
}
*/




















































fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}










































struct User {
    name: String
}

fn load_user_by_id(user_id: u128) -> Option<User> {
    if user_id != 1 {
        return None;
    }

    let user = User {
        name: String::from("Alice")
    };

    Some(user)
}

































fn main() {
    let x = divide(5.0, 0.0);
    match x {
        None => println!("Division by zero!"),
        Some(result) => println!("Result: {}", result)
    }

    let Some(first_user) = load_user_by_id(1) else {
        println!("First user does not exist!");
        return;
    };

    let Some(second_user) = load_user_by_id(2) else {
        println!("Second user does not exist!");
        return;
    };

    println!("First user name: {}", first_user.name);
    println!("Second user name: {}", second_user.name);
}
