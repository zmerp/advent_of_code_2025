fn main() {
    let input = include_str!("../../input/input-1.txt");

    let mut pos = 50;
    let mut zero_count = 0;
    for line in input.lines() {
        if line.is_empty() {
            break;
        }

        let (direction, value) = line.split_at(1);

        let sign: i32 = if direction == "L" { -1 } else { 1 };
        let value: i32 = value.parse().unwrap();

        for _ in 0..value {
            pos = (pos + sign).rem_euclid(100);

            if pos == 0 {
                zero_count += 1;
            }
        }
    }

    println!("{zero_count}");
}
