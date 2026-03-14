fn main() {
    println!("--- Temperature Converter ---");

    let mut unit = String::new();
    let mut input = String::new();
    let cv: Converter;
    println!("What unit are you converting FROM? (C or F)");

    std::io::stdin().read_line(&mut unit)
        .expect("Failed to read line");

    match unit.trim().to_uppercase().as_str() {
        "C" => {cv = c_to_f; println!("Input is in Celsius.")},
        "F" => {cv = f_to_c; println!("Input is in Fahrenheit.")},
        _ => {
            println!("Not a valid temperature unit, exiting.");
            std::process::exit(0);
        }
    }

    println!("Enter a temperature to convert.");

    std::io::stdin().read_line(&mut input)
        .expect("Failed to read line");

    let input: i32 = match input.trim().parse() {
        // this was unexpectedly difficult
        // this line is going to unpack the Result given by .parse()
        // so we need to take the t given in the Ok and put it into the let input
        // and we can't get rid of the let because we need the i32 type hint, I think
        Ok(t) => t,
        Err(_) => std::process::exit(0),
    };

    cv(input)

}

type Converter = fn(i32);

fn f_to_c(f: i32) {
    let c = (f - 32) * 5 / 9;
    println!("{}F is {}C", f, c);
}

fn c_to_f(c: i32) {
    let f = c * 9 / 5 + 32;
    println!("{}C is {}F", c, f);
}