#![allow(dead_code)]
#![allow(unused_variables)]

fn main() {
    open_store(122);
    blocks_in_function();
}

fn open_store(neighbors_kids: i32) -> i32 {
    println!("Opening store...");
    bake_pizza(neighbors_kids);
    sell_pizza(neighbors_kids);

    // implicit return
    neighbors_kids + 1
}

fn bake_pizza(neighbors_kids: i32) -> i32 {
    println!("Baking pizza...");
    make_profit(neighbors_kids);

    // explicit return
    return neighbors_kids + 1;
}

fn sell_pizza(mut neighbors_kids: i32) {
    println!("Selling pizza...");
    neighbors_kids += 1;
    println!("Neighbors kids: {}", neighbors_kids);
}

fn make_profit(neighbors_kids: i32) {
    println!("Making profit...");

    // unit is a empty tuple, it's default return of function
    let result = ();

    let unit = my_function();
}

fn my_function() {}

fn blocks_in_function() {
    let multiplier = 3;

    let calculations = {
        let multiplier = 5;
        multiplier * multiplier
    };

    println!("Multiplier: {}", multiplier);
    println!("Calculations: {}", calculations);
}
