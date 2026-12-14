use num_traits::{ToPrimitive};

fn solve<T: ToPrimitive, U: ToPrimitive>(a: T, b: U) -> f64 {
    let a_f64 = a.to_f64().unwrap();
    let b_f64 = b.to_f64().unwrap();

    (a_f64.powi(2) + b_f64.powi(2)).sqrt()
}

fn main() {
    let a: f32 = 3.0;
    let b: f64 = 4.0;
    println!("{}", solve(a, b));

    let c: i32 = 3;
    let d: u8 = 4;
    println!("{}", solve(c, d));

    let e = 3.0;
    let f = 4;
    println!("{}", solve(e, f));
}
