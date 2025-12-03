use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input/input-2.txt");

    let mut invalid_ids = HashSet::new();
    for range in input.trim().split(',') {
        let mut range = range.split('-');
        let start = range.next().unwrap().parse::<usize>().unwrap();
        let end = range.next().unwrap().parse::<usize>().unwrap();

        for id in start..=end {
            let id_string = id.to_string();

            let (half1, half2) = id_string.split_at(id_string.len() / 2);
            if half1 == half2 {
                invalid_ids.insert(id);
            }
        }
    }

    println!("{}", invalid_ids.iter().sum::<usize>());
}
