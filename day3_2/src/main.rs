fn main() {
    let input = include_str!("../../input/input-3.txt");

    const DIGITS_COUNT: usize = 12;

    let mut sum = 0;
    for line in input.lines() {
        let mut rev_chars = line.chars().rev().collect::<Vec<_>>();

        let mut biggest_chars_array = rev_chars.drain(..DIGITS_COUNT).rev().collect::<Vec<_>>();

        for char in rev_chars {
            biggest_chars_array.insert(0, char);

            for i in 0..biggest_chars_array.len() - 1 {
                if biggest_chars_array[i] < biggest_chars_array[i + 1] {
                    biggest_chars_array.remove(i);
                    break;
                }
            }
            if biggest_chars_array.len() > DIGITS_COUNT {
                biggest_chars_array.pop();
            }
        }

        let num = biggest_chars_array.iter().collect::<String>();
        sum += num.parse::<u64>().unwrap();
    }

    println!("{sum}");
}
