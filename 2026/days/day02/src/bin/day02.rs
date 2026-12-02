use anyhow::Result;
use day02::{part_1, part_2, part_2_max};
use utils::run_part;

fn main() -> Result<()> {
    // Read input for the current day (automatically found relative to the crate)
    let input_path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = utils::read_input_from_file(input_path)?;

    run_part("Part 1", || part_1(&input).unwrap());
    run_part("Part 2", || part_2(&input).unwrap());
    run_part("Part 2 max", || part_2_max(&input).unwrap());

    Ok(())
}
