use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input/input-2.txt");

    let mut invalid_ids = HashSet::new();
    for range in input.trim().split(',') {
        let mut range = range.split('-');
        let start = range.next().unwrap().parse::<usize>().unwrap();
        let end = range.next().unwrap().parse::<usize>().unwrap();

        for id in start..=end {
            let id_chars = id.to_string().chars().collect::<Vec<_>>();

            for n_splits in 2..=id_chars.len() {
                if id_chars.len() % n_splits == 0 {
                    let mut chunks = id_chars.chunks(id_chars.len() / n_splits);
                    let first = chunks.clone().next().unwrap();

                    if chunks.all(|chunk| chunk == first) {
                        invalid_ids.insert(id);
                    }
                }
            }
        }
    }

    println!("{}", invalid_ids.iter().sum::<usize>());
}
