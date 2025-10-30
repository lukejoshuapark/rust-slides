use std::{sync::Arc, thread};

fn main() {
    let data = vec![1, 2, 3, 4, 5];
    let shared_data = Arc::new(data);
    let thread_data = shared_data.clone();

    let handle = thread::spawn(move || {
        println!("Data from thread: {:?}", thread_data);
    });

    println!("Data from main: {:?}", shared_data);
    handle.join().unwrap();
}
