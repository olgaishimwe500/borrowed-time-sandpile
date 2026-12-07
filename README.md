# Borrowed Time: Sandpile Avalanches
Borrowed time is a rust similation of the abelian sandpile, a simple cellular automaton that shows emergent behavior

![sandpile](small.png)

## The idea
Grains of sand are dropped on the grid one at the time. you can chose to drop it right in the midlle or anywhere else on the grid.
any cell holding 4 or more grains topples; it losses 4 grains which goes to the neighboring cells, up, down, left and right.
a topple can set off its neighbors, which can see off the next cells, and the next causing a chain called an avalanche.
grains that falls off the edge of the grid are lost.

No cell knows anything about the grid or its neighboring cells, it only knows the count of grains it currently holds and where to topple.

## Planned features
-sandpile library crate: the grid, the toppling rule, and avalanche statistics
-burrowed-time command-line driver
-PNG output and terminal display for smaller grids

## How to run the program
commands that allows you to run the program:
- `cargo run -- --ascii --png small.png` prints the grid and saves the picture
- `cargo run -- --mode random --grains 5000 --png random.png` 5000 random grains dropped and saves a picture
- `cargo run -- --mode random --grains 5000` displayes the grid in terminal
- `cargo run -- --ascii` displays the grid in terminal
- `cargo run -- --help` explains each option

## What i built
- The sandpile library which included
    - Grid, add_grains, topple, stabilize, to_image, alanche_histogram, grain color, total grain
- The command-line driver which included
    - Center mode, Random mode and Png display
- the edge report and the warning texr
- avoind unsafe code

## How it works
- The rule is that when a cell hold 4 or more grains it topples to the neighboring cells
- in order to stabilize the grid the toppling should repeat until there is no other cell to topple
- the `Emergent behavior` obeserved
    - the symmetric diamond in center mode and in random when 5000 grains were dropped, 3099 caused nothing while 121 toppled
  

## what didn't work & what changed
- went for 10x10 grid as a default for a better visual and so the diamond was much more visible. initially i had went with amuch larger grid that would fit much more grain and the picture was not vissble. the trade off was important because it allowed me to show case the avalnche events.
- Initially i had opted out of Edge warning, however with a small grid, an avalanche is bound to happen espically with the center mode. therefore it was added.
- I decide to go with a more detailed text histrogram instead of graph
- bugs:
  - dues to a mix up of px and py in to_image, i cavulated the row from the horizontal pixel postions instead of the vertical one. it compiled which made it easy to miss and i did realise it the system paniced. the fixuture was simple once i figured it out by using py for the row and generating an image test it now checks a pixel inside a specific cell
  - missing ValueEnum, i derived valueEnum on my Mode enum but only imported parser in clap. the compoler couldn't find the derive, it was a simple fix yet it took so long. to fix this i went back to the top and assed ValueEnum.
  - forgetting mut and &mut, which was caught ealry one when i went to change varibales afterwards.
  - rand API change, the version of rand that was installed remaned the trait that provides the randomized range, making rand::rng not to work. therefore check what version of a crate begin used.
## what i learned
- Rust lessons: usize can't go negative (x - 1 at the edge)
- &self vs &mut self, borrowing when indexing
- why one pass of stabilize isn't enough, derive, clap, closures in from_fn

## Sources
- The sandpile model is from Bak, Tang and Wiesenfed "Self-organized criticality: An explanation of 1/f noise" Physical Reviwe Letters 59
- Crates: clap, image, rand
- AI assistance: Throughout this project AI assistance was used to create a plan and guidelines to follow, helping me stay organized and on track with the project timeline.i also used it to improve the text display, make the grid more visible, and generate unit tests.additionally, AI helped me troubleshoot and fix some bugs when I was unable to figure them out on my own

## License
-Apache License, Version 2.0
-MIT License