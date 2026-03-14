use rand::Rng;
use rand::thread_rng;
use std::collections::HashMap;

fn main() {
    let mut numbers: Vec<i32> = Vec::new();
    for _i in 1..=12 {
        numbers.push(thread_rng().gen_range(1..=100));
    }

    println!("The working set is: {:?}", numbers);
    println!("The median is {}.", median(&numbers));
    println!("The mode is {}.", mode(&numbers));

}

fn median(v: &Vec<i32>) -> i32 {
    let mut sorted = v.clone();
    sorted.sort();
    if v.len() % 2 == 0 {
        let x1 = sorted[v.len()/2-1];
        let x2 = sorted[v.len()/2];
        println!("Even length; selected {} and {}", x1, x2);
        return ( x1 + x2 )/2
    }
    else {
        return sorted[v.len()/2]
    }
}

fn mode(v: &Vec<i32>) -> i32 {
    let mut map = HashMap::new();
    for i in v {
        let count = map.entry(i).or_insert(0);
        *count += 1;
    }
    let mut mode = 0;
    for i in map.keys() {
        if (map.get(i).copied().unwrap() > mode) && (map.get(i).copied().unwrap() > 1) { 
            mode = **i;
        }
    }
    return mode
}