fn main() {

    for n in 0..20 {
        println!("F({}) = {}", n, fib(n));
    }
}

fn fib(n: i64) -> i64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n - 1) + fib(n - 2),
    }
}
