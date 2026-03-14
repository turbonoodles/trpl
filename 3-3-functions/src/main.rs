fn main() {
    println!("Hello, world!");
    label_measurement(5, "Pa");
    println!("Five! {}", five());
    println!("Six! {}", plus_one(five()));
}

fn label_measurement(x: i32, unit_label: &str)
{
    println!("The measurement is: {x}{unit_label}.")
}

fn five() -> i32 
{
    5
}

fn plus_one(x: i32) -> i32 
{
    x + 1
}