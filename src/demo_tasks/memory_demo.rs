use crate::println;

pub fn demo2_run_once() {
    use alloc::vec::Vec;

    println!("Demo2: Let's allocate a Vec of 100 numbers...");
    let mut v = Vec::with_capacity(100);
    for i in 0..100 {
        v.push(i);
    }
    let sum: u64 = v.iter().sum();
    println!("Demo2: sum of [0..99] = {}", sum);
    println!("Demo2: Done. Press ESC to return to menu.");
}


