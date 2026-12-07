use borrowed_time::Grid;
use clap::{Parser, ValueEnum};
use rand::RngExt;
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// width and heigh of the grid (1 - 10)
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u8).range(1..=10))]
    size: u8,
    /// number of grains to drop
    #[arg(long, default_value_t = 60)]
    grains: u32,
    /// where to drop grains
    #[arg(long, value_enum, default_value_t = Mode::Center)]
    mode: Mode,
    /// display final grid into terminal
    #[arg(long)]
    ascii: bool,
    /// saves the final grid as an image
    #[arg(long)]
    png: Option<String>,
}

///different ways that grains can be dropped on the grid
#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    /// drop all the grain on the center cell then stabilize
    Center,
    /// drop grains one at a time on a random cell, stabilize after each
    Random,
}

///drop all grains in the return. return number of tooples
fn run_center(grid: &mut Grid, grains: u32) -> u64 {
    let center_x = grid.width() / 2;
    let center_y = grid.height() / 2;
    grid.add_grains(center_x, center_y, grains);
    grid.stabilize()
}

/// drop grains one at a time on a rand cells and return the size of the avalanche
fn run_random(grid: &mut Grid, grains: u32) -> Vec<u64> {
    let mut rng = rand::rng();
    let mut sizes = Vec::new();
    for _ in 0..grains {
        let x = rng.random_range(0..grid.width());
        let y = rng.random_range(0..grid.height());
        grid.add_grains(x, y, 1);
        sizes.push(grid.stabilize());
    }
    sizes
}

fn main() {
    let args = Args::parse();
    let size = usize::from(args.size);
    let mut grid = Grid::new(size, size);
    // let center = size /2;

    match args.mode {
        Mode::Center => {
            let topples = run_center(&mut grid, args.grains);
            println!("{} grains on the center: {topples} topples.", args.grains);
        }
        Mode::Random => {
            let sizes = run_random(&mut grid, args.grains);
            let quite = sizes.iter().filter(|&&s| s == 0).count();
            let largest = sizes.iter().max().copied().unwrap_or(0);
            println!("{} random grains dropped", sizes.len());
            println!("{quite} caused no avalanche, the Largest avalanche : {largest} topples");
        }
    }
    // grid.add_grains(center, center, args.grains);
    // let topples = grid.stabilize();

    if args.ascii {
        println!("{grid}");
    }
    if let Some(path) = &args.png {
        match grid.to_image(40).save(path) {
            Ok(()) => println!("saved {path}"),
            Err(e) => eprintln!("Could not save {path}: {e}"),
        }
    }
    // println!("{} grains, {topples} topples", args.grains);
}
