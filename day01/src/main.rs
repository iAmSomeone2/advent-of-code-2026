use std::collections::BTreeMap;

fn get_most_common<const COUNT: usize>(ids: &[u64]) -> [u64; COUNT] {
    let mut most_common: [Option<(u64, usize)>; COUNT] = [None; COUNT];
    let mut id_counts: BTreeMap<u64, usize> = BTreeMap::new();
    for id in ids {
        let id_count = id_counts.entry(*id).or_insert(0);
        *id_count += 1;

        let entry_point = most_common.iter_mut().find(|item| {
            if let Some(value) = item {
                *id_count > value.1
            } else {
                true
            }
        });

        if let Some(entry_point) = entry_point {
            *entry_point = Some((*id, *id_count));
        }
    }

    let mut result = [0; COUNT];
    for i in 0..COUNT {
        result[i] = most_common[i].unwrap().0;
    }

    result.sort_unstable();
    result
}

fn parse_input(input: &'static str) -> Vec<u64> {
    let line_count = input.lines().count();

    let values: Vec<u64> = input
        .lines()
        .map(str::parse::<u64>)
        .filter_map(Result::ok)
        .collect();

    if values.len() != line_count {
        panic!("Failed to parse all lines of input!");
    }

    values
}

const INPUT_FILE: &str = include_str!("../input.txt");

fn main() {
    let values = parse_input(INPUT_FILE);
    let most_common = get_most_common::<3>(&values);
    println!("Most common IDs: {:#?}", most_common);
    let product: u64 = most_common.iter().product();
    println!("Product: {product}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_IDS: &[u64] = &[
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    const MOST_COMMON_IDS: [u64; 3] = [76, 57, 43];
    const EXPECTED_PRODUCT: u64 = 186276;

    #[test]
    fn test_get_most_common() {
        let mut expected = MOST_COMMON_IDS;
        expected.sort_unstable();

        let actual = get_most_common::<3>(TEST_IDS);
        assert_eq!(actual, expected);

        let actual_product = actual
            .iter()
            .cloned()
            .reduce(|acc, val| acc * val)
            .unwrap_or_default();
        assert_eq!(actual_product, EXPECTED_PRODUCT);
    }
}
