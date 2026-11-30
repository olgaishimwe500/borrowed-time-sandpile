use borrowed_time::Grid;

fn main() {
    // The 3x3 example:
    // 0 3 0
    // 2 3 1
    // 0 1 0
    let mut grid = Grid::new(3, 3);
    grid.add_grains(1, 0, 3);
    grid.add_grains(0, 1, 2);
    grid.add_grains(1, 1, 3);
    grid.add_grains(2, 1, 1);
    grid.add_grains(1, 2, 1);
    println!("start:\n{grid}");

    grid.add_grains(1, 1, 1);
    println!("add 1 to center:\n{grid}");

    let topples = grid.stabilize();
    println!("result after {topples} topples:\n{grid}");
}
