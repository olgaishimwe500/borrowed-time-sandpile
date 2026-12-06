use borrowed_time::Grid;
use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// width and heigh of the 10x10 grid
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u8).range(1..=10))]
    size: u8,
    ///number of grains that gets grop
    #[arg(long, default_value_t = 60)]
    grains: u32,
    ///display final grid into terminal
    #[arg(long)]
    ascii: bool,
    /// saves the ginal grid as an image
    #[arg(long)]
    png: Option<String>,
}

fn main() {
    let args = Args::parse();
    let size = usize::from(args.size);
    let mut grid = Grid::new(size, size);
    let center = size /2;
    
    grid.add_grains(center, center, args.grains);
    let topples = grid.stabilize();

    if args.ascii {
        println!("{grid}");
    }
    if let Some(path) = &args.png {
        match grid.to_image(40).save(path) {
            Ok(()) => println!("saved {path}"),
            Err(e) => eprintln!("Could not save {path}: {e}"),
        }
    }
    println!("{} grains, {topples} topples", args.grains);
}
