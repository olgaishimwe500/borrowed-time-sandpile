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

/// Builds a grid from rows of grain counts, top row first.
fn from_rows(rows: &[&[u32]]) -> Grid {
    let mut grid = Grid::new(rows[0].len(), rows.len());
    for (y, row) in rows.iter().enumerate() {
        for (x, &n) in row.iter().enumerate() {
            grid.add_grains(x, y, n);
        }
    }
    grid
}

fn is_stable(grid: &Grid) -> bool {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.get(x, y) >= 4 {
                return false;
            }
        }
    }
    true
}

#[test]
fn stabilize_leaves_every_cell_below_four() {
    let mut grid = Grid::new(9, 9);
    grid.add_grains(4, 4, 200);
    grid.stabilize();
    assert!(is_stable(&grid));
}

#[test]
fn stable_grid_has_no_avalanche() {
    let mut grid = from_rows(&[&[3, 3], &[3, 3]]);
    assert_eq!(grid.stabilize(), 0);
}

#[test]
fn three_by_three_example() {
    let mut grid = from_rows(&[&[0, 3, 0], &[2, 3, 1], &[0, 1, 0]]);
    grid.add_grains(1, 1, 1);
    let topples = grid.stabilize();
    let expected = from_rows(&[&[1, 0, 1], &[3, 1, 2], &[0, 2, 0]]);
    assert_eq!(grid, expected);
    assert_eq!(topples, 2);
}
#[test]
fn grains_are_conserved_away_from_edges() {
    let mut grid = Grid::new(21, 21);
    grid.add_grains(10, 10, 50);
    grid.stabilize();
    assert_eq!(total(&grid), 50); // too few grains to reach the edge
}
#[test]
fn image_has_one_pixel_per_cell() {
    let mut grid = Grid::new(4, 3);
    grid.add_grains(2, 1, 3);
    let img = grid.to_image(10);
    assert_eq!(img.dimensions(), (40, 30));
    assert_eq!(img.get_pixel(25, 15).0, grain_color(3)); // inside cell (2, 1)
    assert_eq!(img.get_pixel(20, 15).0, [255, 255, 255]); // grid line
}

#[test]
fn order_of_adding_does_not_matter() {
    let mut a = Grid::new(10, 10);
    a.add_grains(3, 3, 20);
    a.stabilize();
    a.add_grains(6, 5, 20);
    a.stabilize();

    let mut b = Grid::new(10, 10);
    b.add_grains(6, 5, 20);
    b.stabilize();
    b.add_grains(3, 3, 20);
    b.stabilize();

    let mut c = Grid::new(10, 10);
    c.add_grains(3, 3, 20);
    c.add_grains(6, 5, 20);
    c.stabilize();

    assert_eq!(a, b);
    assert_eq!(a, c);
}
#[test]
fn total_grains_counts_every_cell() {
    let mut grid = Grid::new(3, 3);
    grid.add_grains(0, 0, 2);
    grid.add_grains(2, 1, 5);
    assert_eq!(grid.total_grains(), 7);
}

#[test]
fn histogram_puts_sizes_in_the_right_bins() {
    let sizes = [0, 0, 1, 3, 4, 7, 15, 30, 60, 100, 500];
    let counts = avalanche_histogram(&sizes);
    assert_eq!(counts, [2, 1, 2, 1, 1, 1, 1, 2]);
}

#[test]
fn histogram_counts_every_avalanche() {
    let sizes = [0, 5, 12, 0, 99, 1000];
    let counts = avalanche_histogram(&sizes);
    assert_eq!(counts.iter().sum::<usize>(), sizes.len());
}
