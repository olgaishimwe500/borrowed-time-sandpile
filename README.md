## Borrowed Time: Sandpile Avalanches
Borrowed time is a rust similation of the abelian sandpile, a simple cellular automaton that shows emergent behavior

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

## Sources
The sandpile model is from Bak, Tang and Wiesenfed "Self-organized criticality: An explanation of 1/f noise" Physical Reviwe Letters 59

## License
-Apache License, Version 2.0
