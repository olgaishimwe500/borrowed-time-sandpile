/// this file is specically for my tests alone
use super::*;
///tests the grid
#[test]
fn new_grid_empty() {
    let grid = Grid::new(5, 5);
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            assert_eq!(grid.get(x, y), 0)
        }
    }
}
#[test]
fn index_is_row_by_row() {
    let grid = Grid::new(4, 3);
    assert_eq!(grid.index(0, 0), 0);
    assert_eq!(grid.index(3, 0), 3);
    assert_eq!(grid.index(0, 1), 4);
}

fn total(grid: &Grid) -> u32 {
    let mut sum = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            sum += grid.get(x, y);
        }
    }
    sum
}

#[test]
fn add_grains_adds_to_one_cell() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(1, 2, 3);
    assert_eq!(grid.get(1, 2), 3);
    assert_eq!(total(&grid), 3);
}

#[test]
fn add_grains_accumulates() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(0, 0, 2);
    grid.add_grains(0, 0, 5);
    assert_eq!(grid.get(0, 0), 7);
}

#[test]
fn topple_center_feeds_four_neighbors() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(1, 1, 4);
    grid.topple(1, 1);
    assert_eq!(grid.get(1, 1), 0);
    assert_eq!(grid.get(1, 0), 1); // up
    assert_eq!(grid.get(1, 2), 1); // down
    assert_eq!(grid.get(0, 1), 1); // left
    assert_eq!(grid.get(2, 1), 1); // right
    assert_eq!(total(&grid), 4); // nothing lost
}

#[test]
fn topple_corner_loses_two_grains() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(0, 0, 4);
    grid.topple(0, 0);
    assert_eq!(grid.get(0, 0), 0);
    assert_eq!(grid.get(1, 0), 1);
    assert_eq!(grid.get(0, 1), 1);
    assert_eq!(total(&grid), 2); // 2 fell off the edge
}

#[test]
fn topple_edge_loses_one_grain() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(1, 0, 4); // top edge, not a corner
    grid.topple(1, 0);
    assert_eq!(total(&grid), 3);
}

#[test]
fn topple_keeps_extra_grains() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(1, 1, 6);
    grid.topple(1, 1);
    assert_eq!(grid.get(1, 1), 2);
}
