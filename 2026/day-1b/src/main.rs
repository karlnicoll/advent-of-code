use core::fmt;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn read_file(file_name: &str) -> HashMap<u16, u16> {

    let f = File::open(file_name).unwrap();

    // Read the file line by line to get the frequency analysis of all
    // the items.
    let mut result = HashMap::<u16, u16>::new();
    for line in BufReader::new(f).lines() {
        let i: u16 = line.unwrap().trim().parse().unwrap();
        result.entry(i).and_modify(|counter| *counter += 1).or_insert(1);
    };

    result
}

fn print_results(top6: &[TopItem]) {
    let mut rank = 1;
    for ranked in top6 {
        println!("{}: {}", rank, ranked);
        rank += 1;
    }

    println!("SUBMIT: {}", u32::from(top6[0].key) * u32::from(top6[1].key) * u32::from(top6[2].key));
}

#[derive(Clone)]
struct TopItem {
    key: u16,
    count: u16
}

impl fmt::Display for TopItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({} occurrences)", self.key, self.count)
    }
}

fn main() {
    let m = read_file("input/input.txt");

    // Easy peasy, this array is a record of the top 6 items.
    // For simplicity, we'll just walk the list frop top to bottom and
    // as better matches are found, the older ones are pushed down the
    // rank.
    let mut top6 = [
        TopItem {key: 0, count: u16::MAX},
        TopItem {key: 0, count: u16::MAX},
        TopItem {key: 0, count: u16::MAX},
        TopItem {key: 0, count: u16::MAX},
        TopItem {key: 0, count: u16::MAX},
        TopItem {key: 0, count: u16::MAX},
    ];

    for (key, count) in m {
        let mut next_insert = TopItem { key, count };
        for ranked in top6.each_mut() {
            if next_insert.count < ranked.count {
                // Product has a lower frequency, so save the current top6
                // entry, as we'll need to push it down a slot (or off the
                // bottom).
                let old_ranked = ranked.clone();
                *ranked = next_insert;
                next_insert = old_ranked;
            }
        }
    }

    print_results(&top6);
}
