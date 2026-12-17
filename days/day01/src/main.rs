use std::collections::HashMap;
use std::str::FromStr;
use std::num::ParseIntError;

#[derive(Debug)]
struct Data {
    data: HashMap<u32, u32>
}

impl Data {
    fn new() -> Self {
        Self {
            data: HashMap::new()
        }
    }

    fn add_number(&mut self, number: u32) {
        *self.data.entry(number).or_insert(0) += 1;
    }

    fn top_3(&self) -> u32 {
        let mut entries: Vec<(u32, u32)> = self.data
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect();

        entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        entries
            .into_iter()
            .take(3)
            .map(|(k, _)| k)
            .product()
    }

    fn bottom_3(&self) -> u32 {
        let mut entries: Vec<(u32, u32)> = self.data
            .iter()
            .map(|(&k, &v)| (k, v))
            .collect();

        entries.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        entries
            .into_iter()
            .rev()
            .take(3)
            .map(|(k, _)| k)
            .product()
    }
}

impl FromStr for Data {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        s
            .lines()
            .try_fold(Data::new(), |mut data, line| {
                let number: u32 = line.trim().parse()?;
                data.add_number(number);
                Ok(data)
            })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = common::Args::read_input();
    let data: Data = input.parse()?;

    println!("{}", data.top_3());
    println!("{}", data.bottom_3());

    Ok(())
}
