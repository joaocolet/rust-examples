mod basket;
mod stack;
mod container;

use basket::Basket;
use stack::Stack;
use container::Container;

fn add_string<T: Container<String>>(c: &mut T, s: String) {
    c.put(s);
}

fn main() {
    let mut b1 = Basket::new(String::from("Apple"));
    let mut b2 = Basket::new(10);
    let mut b3 = Basket::new(true);

    let mut s1 = Stack::new(vec![String::from("Banana")]);
    let mut s2 = Stack::new(vec![20]);
    let mut s3 = Stack::new(vec![false]);

    add_string(&mut b1, String::from("Coconut"));
    add_string(&mut s1, String::from("Coconut"));
}
