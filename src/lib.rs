/// working with a rectangular grid, each cell holds some grains of sand
/// cells are stored in row by row in a single vec, the cell at the colum x and row y lives at index y * width * + x

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<u32>,
}

///creates an empty grid with the given width and height
impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "gird must not be mpty");

        Grid {
            width,
            height,
            cells: vec![0; width * height],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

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

    // spills the cell at x,y once,\. it losees 4 grains and each neighbor top bottom left right gains a grain
    fn topple(&mut self, x: usize, y: usize) {
        let i = self.index(x, y);
        assert!( self.cells[i] >= 4, "cannot topple cells({x}, {y}) with fewee than 4 grains");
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
}

#[cfg(test)]
mod tests;
