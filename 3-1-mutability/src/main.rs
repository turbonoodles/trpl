fn main() {

    const HOURS_TO_SECONDS: u32 = 60*60;

    let mut x = 24;
    println!("In {x} hours ...");
    x *= HOURS_TO_SECONDS;
    println!("... there are {x} seconds.");
}
