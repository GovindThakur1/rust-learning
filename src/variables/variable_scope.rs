/*
   Variable scope
   A scope is a region of code that has access to a variable.
*/
pub fn variable_scope() {
    let x: i32 = 5;

    {
        let y: i32 = 6;
        println!("x = {}, y = {}", x, y);
    }

    println!("x = {}", x);
}
