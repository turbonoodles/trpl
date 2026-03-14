fn is_vowel (letter: char) -> bool
{
    let vowels = vec!['a', 'e', 'i', 'o', 'u'];
    for v in vowels
    {
        if v == letter { return true }
    };
    return false
}

fn piglatinize_word (word: String) -> String
{
    let mut pig = String::new();
    let sword = String::from(word);

    if is_vowel(sword.chars().nth(0).expect("len=0")) { 
        pig.push(sword.chars().nth(0).unwrap()); 
    }

    for ch in sword.chars().skip(1)
    {
        pig.push(ch);
    }

    // now add the piglatin
    pig.push('-');
    if is_vowel(sword.chars().nth(0).expect("len=0")) { 
        pig.push('h'); 
    }
    else { 
        pig.push(sword.chars().nth(0).expect("len=0")); 
    }

    pig.push('a');
    pig.push('y');
    return pig
}

fn piglatinize (sentence: String) -> String
{
    let mut piglet =  String::new();
    let mut pig = String::new();
    for letter in sentence.chars()
    {
        if letter != ' ' {
            piglet.push(letter);
        }
        else {
            pig.push_str(&piglatinize_word(piglet));
            pig.push(' ');
            piglet = "".to_string();
        }
    }
    if piglet.len() != 0
    {
        pig.push_str(&piglatinize_word(piglet));
    }
    return pig
}

fn main() {
    println!("{}", piglatinize_word(String::from("first")));
    println!("{}", piglatinize_word(String::from("apple")));
    println!("{}", piglatinize(String::from("The quick brown fox jumps over the lazy dog")));
}
