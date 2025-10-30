/*
enum Result<T, E> {
    Ok(T),
    Err(E)
}
*/


















































enum DivideError {
    DivisionByZero
}

fn divide(a: f64, b: f64) -> Result<f64, DivideError> {
    if b == 0.0 {
        Err(DivideError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}
















































struct User {
    name: String
}

enum LoadUserError {
    NetworkFailure,
    AccessForbidden
}

fn load_user_by_id(user_id: u128) -> Result<Option<User>, LoadUserError> {
    if user_id == 2 {
        return Err(LoadUserError::NetworkFailure);
    }

    if user_id == 3 {
        return Err(LoadUserError::AccessForbidden);
    }

    if user_id != 1 {
        return Ok(None);
    }

    let user = User {
        name: String::from("Alice")
    };

    Ok(Some(user))
}

















































fn main() {
    let x = divide(5.0, 0.0);
    match x {
        Err(DivideError::DivisionByZero) => println!("Division by zero!"),
        Ok(result) => println!("Result: {}", result)
    }

    match load_user_by_id(5) {
        Err(LoadUserError::NetworkFailure) => println!("Network failure!"),
        Err(LoadUserError::AccessForbidden) => println!("Access forbidden!"),
        Ok(None) => println!("No such user!"),
        Ok(Some(user)) => println!("Loaded user: {}", user.name)
    }
}
