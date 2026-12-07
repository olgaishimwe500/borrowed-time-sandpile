use borrowed_time::{AVALANCHE_BINS, Grid, avalanche_histogram};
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

///drop all grains in the return. return num of topples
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

///display text histogram and summary of the avalanche sizes.
fn print_avalanche_report(sizes: &[u64]) {
    let counts = avalanche_histogram(sizes);
    let most = counts.iter().copied().max().unwrap_or(0).max(1);

    println!("Avalanche size Grains Share");
    for (&(low, high), &count) in AVALANCHE_BINS.iter().zip(counts.iter()) {
        let label = if low == 0 {
            "0 (none)".to_string()
        } else if low == high {
            format!("{low}")
        } else if high == u64::MAX {
            format!("{low} or more")
        } else {
            format!("{low} to {high}")
        };
        let share = 100.0 * count as f64 / sizes.len().max(1) as f64;
        // Scale bars so the biggest is 30 wid
        let bar_len = if count > 0 {
            (count * 30 / most).max(1)
        } else {
            0
        };
        let bar = "#".repeat(bar_len);
        println!("{label:<16} {count:>7} {share:>6.1}%  {bar}");
    }

    let total: u64 = sizes.iter().sum();
    let largest = sizes.iter().max().copied().unwrap_or(0);
    let average = total as f64 / sizes.len().max(1) as f64;
    println!();
    println!("Largest avalanche: {largest} topples");
    println!("Average avalanche: {average:.1} topples");
}

///shows how many grains fell off edge of the grid.
fn print_edge_report(grid: &Grid, grains: u32) {
    let lost = u64::from(grains) - grid.total_grains();
    if lost == 0 {
        println!("No grains fell off the edge.");
    } else {
        println!(
            "{lost} of {grains} grains fell off the edge ({} still on the grid).",
            grid.total_grains()
        );
    }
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
            print_edge_report(&grid, args.grains);
            if grid.total_grains() < u64::from(args.grains) {
                println!("Warning: the pile reached the edge");
                println!("Try fewer grains, or a bigger --size if you are below 10.");
            }
        }
        Mode::Random => {
            // let sizes = run_random(&mut grid, args.grains);
            // let quite = sizes.iter().filter(|&&s| s == 0).count();
            // let largest = sizes.iter().max().copied().unwrap_or(0);
            // println!("{} random grains dropped", sizes.len());
            // println!("{quite} caused no avalanche, the Largest avalanche : {largest} topples");
            let sizes = run_random(&mut grid, args.grains);
            println!(
                "{} random grains dropped on a {size}x{size} grid.\n",
                sizes.len()
            );
            print_avalanche_report(&sizes);
            print_edge_report(&grid, args.grains);
        }
    }

    if args.ascii {
        println!("\n\n{grid}");
    }
    if let Some(path) = &args.png {
        match grid.to_image(40).save(path) {
            Ok(()) => println!("saved {path}"),
            Err(e) => eprintln!("Could not save {path}: {e}"),
        }
    }
}
