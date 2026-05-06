/*
   Binding mutability
   1. A variable can only be used if it has been initialized.
   2. A variable can be declared as mutable or immutable.
   3. A variable is immutable by default in Rust.
   4. A variable can be declared as mutable using the keyword mut.
*/
pub fn binding_mutability() {
    let x: i32 = 5;
    let _y: i32;

    assert_eq!(x, 5);
    println!("success!")
}
