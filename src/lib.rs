/// working with a rectangular grid, each cell holds some grains of sand
/// cells are stored in row by row in a single vec, the cell at the colum x and row y lives at index y * width  + x

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u32>,
}

///creates an empty grid with the given width and height
impl Grid {
    ///creates an empty grid with the given width and heigh
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "gird must not be empty");

        Grid {
            width,
            height,
            cells: vec![0; width * height],
        }
    }
    ///returns the width of the grid, num of col
    pub fn width(&self) -> usize {
        self.width
    }
    ///return the height of the grid, num of rows
    pub fn height(&self) -> usize {
        self.height
    }
    ///returns the numb of grains at col x and row y
    pub fn get(&self, x: usize, y: usize) -> u32 {
        self.cells[self.index(x, y)]
    }

    fn index(&self, x: usize, y: usize) -> usize {
        assert!(
            x < self.width && y < self.height,
            "({x}, {y}) is outside a {}x{} grid",
            self.width,
            self.height
        );
        y * self.width + x
    }
    /// adds n grains of sand to the cell at the column x and row y
    pub fn add_grains(&mut self, x: usize, y: usize, n: u32) {
        let i = self.index(x, y);
        self.cells[i] += n;
    }
    ///total num of grain on grid
    pub fn total_grains(&self) -> u64 {
        self.cells.iter().map(|&c| u64::from(c)).sum()
    }

    /// spills the cell at x,y once, it loses 4 grains and each neighbor top bottom left right gains a grain
    fn topple(&mut self, x: usize, y: usize) {
        let i = self.index(x, y);
        assert!(
            self.cells[i] >= 4,
            "cannot topple cells({x}, {y}) with fewee than 4 grains"
        );
        self.cells[i] -= 4;

        //lefy
        if x > 0 {
            self.cells[y * self.width + (x - 1)] += 1;
        }
        //right
        if x + 1 < self.width {
            self.cells[y * self.width + (x + 1)] += 1;
        }
        //up
        if y > 0 {
            self.cells[(y - 1) * self.width + x] += 1;
        }
        //down
        if y + 1 < self.height {
            self.cells[(y + 1) * self.width + x] += 1;
        }
    }
    /// stablizes the cells. every cell should have less than 4 grains
    pub fn stabilize(&mut self) -> u64 {
        let mut topples = 0;
        loop {
            let mut changed = false;
            for y in 0..self.height {
                for x in 0..self.width {
                    while self.get(x, y) >= 4 {
                        self.topple(x, y);
                        topples += 1;
                        changed = true;
                    }
                }
            }

            if !changed {
                return topples;
            }
        }
    }

    ///each cell is cell size * cell size squre
    pub fn to_image(&self, cell_size: u32) -> image::RgbImage {
        let w = self.width as u32 * cell_size;
        let h = self.height as u32 * cell_size;
        image::RgbImage::from_fn(w, h, |px, py| {
            let on_line = px % cell_size == 0 || py % cell_size == 0;
            if on_line {
                image::Rgb([255, 255, 255])
            } else {
                let x = (px / cell_size) as usize;
                let y = (py / cell_size) as usize;
                image::Rgb(grain_color(self.get(x, y)))
            }
        })
    }
}

pub const AVALANCHE_BINS: [(u64, u64); 8] = [
    (0, 0),
    (1, 1),
    (2, 4),
    (5, 9),
    (10, 19),
    (20, 49),
    (50, 99),
    (100, u64::MAX),
];

pub fn avalanche_histogram(size: &[u64]) -> [usize; 8] {
    let mut counts = [0; 8];
    for &size in size {
        for (i, &(low, high)) in AVALANCHE_BINS.iter().enumerate() {
            if (low..=high).contains(&size) {
                counts[i] += 1;
                break;
            }
        }
    }
    counts
}

///return the color used for a cell holding grains
pub fn grain_color(grains: u32) -> [u8; 3] {
    match grains {
        0 => [20, 24, 40],
        1 => [60, 110, 180],
        2 => [235, 180, 70],
        3 => [200, 60, 50],
        _ => [255, 255, 255],
    }
}
impl std::fmt::Display for Grid {
    /// Prints the grain count of every cell, one row per line.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                write!(f, "{} ", self.get(x, y))?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
