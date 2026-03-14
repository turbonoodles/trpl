fn main() {

    let condition = false;
    let number = if condition {13} else {67};
    println!("The value of number is {number}");

    if number < 5
    {
        println!("Condition was true")
    }
    else
    {  
        println!("Condition was false")
    }

    if number % 4 == 0 {
        println!("number is divisible by 4")
    } else if number % 3 == 0 {
        println!("number is divisible by 3")
    } else if number % 2 == 0 {
        println!("number is divisible by 2")
    } else {
        println!("number is not divisible by 4, 3, or 2")
    }

    let mut counter = 0;
    let result = loop{
        println!("again!");
        counter += 1;
        if counter == 5 { break counter * 2 };
    };
    println!("the result is {result}");
    
    let mut counter = 0; 
    'counting_up: loop{
        println!("count = {counter}");
        let mut remaining = 10;

        loop{
            println!("remaining = {remaining}");

            if remaining == 6 {
                break;
            }

            if counter == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        counter += 1;
    }
    println!("the end count is {counter}");

    let mut countdown = 10;
    while countdown > 0 {
        println!("{countdown}");
        countdown -=1;
    }
    println!("LIFTOFF!!!!!");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;
    while index < 5 {
        println!{"the value is {}", a[index]};
        index += 1;
    }

    for x in a {
        println!("the value is {x}")
    }

    for i in (1..10).rev() {
        println!("{i}")
    }
    println!("LIFTOFF AGAIN!!!!!")

}
