fn main() {
    
    let mut birds_received = 0;
    
    for day in 1..13 {
        println!("On the {}{} day of Christmas, my true love gave to me:", day, number_ordinal(day));
        for n in (1..day+1).rev() {
            println!("{}", gift(n));
            birds_received += birds(n);
        }
        println!("");
    }

    println!("I received a total of {} birds.", birds_received);
}

fn gift(n: i32) -> String {
    let s:&str = match n {
        1 => "A partridge in a pear tree.",
        2 => "Two turtle doves.",
        3 => "Three French hens.",
        4 => "Four calling birds.",
        5 => "Five golden rings.",
        6 => "Six geese a-laying.",
        7 => "Seven swans a swimming.",
        8 => "Eight maids a milking.",
        9 => "Nine ladies dancing.",
        10 => "Ten lords a-leaping.",
        11 => "Eleven pipers piping.",
        12 => "Twelve drummers drumming.",
        _ => "",
    };
    s.to_string()
}

fn number_ordinal(n: i32) -> String {
    let s:&str = match n % 15 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    s.to_string()
}

fn birds(n: i32) -> i32 {
    match n {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        6 => 6,
        7 => 7,
        _ => 0,
    }
}