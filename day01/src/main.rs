use aoc_day01::*;

fn main() {
    let values = parse_input(INPUT_FILE);
    let most_common = get_most_common::<3>(&values);
    println!("Most common IDs: {:#?}", most_common);
    let product: u64 = most_common.iter().product();
    println!("Product: {product}");

    let least_common = get_least_common::<3>(&values);
    println!("Least common IDs: {:#?}", least_common);
    let product: u64 = least_common.iter().product();
    println!("Product: {product}");
}
