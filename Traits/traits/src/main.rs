mod basket;
mod stack;
mod container;
use basket::Basket;
use stack::Stack;
use container::Container;

fn add_string<T:Container<String>>(container:&mut T, s:String) {
    container.put(s);
}

fn main() {
    let mut b1 = Basket::new(String::from("Hi there"));

    let mut b2 = Basket::new(10);
    b2.get();

    let b3 = Basket::new(true);
    b3.is_empty();

    let mut s1 = Stack::new(vec![1,2,3]);
    s1.get();

    let mut s2 = Stack::new(vec![String::from("hello")]);

    add_string(&mut s2, String::from("world"));
    add_string(&mut b1, String::from("world"));

}
