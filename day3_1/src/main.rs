fn main() {
    let input = include_str!("../../input/input-3.txt");

    let mut sum = 0;
    for line in input.lines() {
        let mut rev_chars = line.chars().rev();

        let mut second_biggest_char = rev_chars.next().unwrap();
        let mut first_biggest_char = rev_chars.next().unwrap();
        for char in rev_chars {
            if char >= first_biggest_char {
                if second_biggest_char < first_biggest_char {
                    second_biggest_char = first_biggest_char;
                }
                first_biggest_char = char;
            }
        }

        let num = first_biggest_char.to_string() + &second_biggest_char.to_string();

        println!("{num}");

        sum += num.parse::<u32>().unwrap();
    }

    println!("{sum}");
}
