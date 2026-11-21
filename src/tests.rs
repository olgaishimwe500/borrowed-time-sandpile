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
