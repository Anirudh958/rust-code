fn main() {
    println!("Rust Programming");
    let x: i32 = 5;
    let _y: i32; // if you initialize a variable and do not use that variable then it gives a warning, to avoid the warning we use _ infront of variable name
    assert_eq!(x, 5);
    println!("Number");
    let mut a: i32 = 1; // in rust default the variables are immutable so to make it mutable we add mut in front of variable name
    a += 2;
    assert_eq!(a, 3);
    println!("Number 3");
    println!("{} is the number", a);
    define_x();
    let x: i32 = 42; // here the x is redeclared with a new number inside the same scope of main, this is shadowing in rust
    println!("x is {}", x);
}
fn define_x() {
    let x: &str = "name";
    println!("{} is string", x);
}

// about cargo
// We can create a project using cargo new.
// We can build a project using cargo build.
// We can build and run a project in one step using cargo run.
// We can build a project without producing a binary to check for errors using cargo check.
// Instead of saving the result of the build in the same directory as our code, Cargo stores it in the target/debug directory.