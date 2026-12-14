use Connection::{Blocked, Connected, Unknown};
use Direction::{Down, Left, Right, Up};
use aoc::prelude::*;

const OBSTRUCTION: u8 = b'#';
const TRACE_VERTICAL: u8 = b'|';
const TRACE_HORIZONTAL: u8 = b'-';
const TRACE_DOWN_RIGHT: u8 = b'F';
const TRACE_DOWN_LEFT: u8 = b'7';
const TRACE_UP_RIGHT: u8 = b'L';
const TRACE_UP_LEFT: u8 = b'J';
const TRACES: [Trace; 6] = [
    Trace::new(TRACE_VERTICAL, [Up, Down], 2),
    Trace::new(TRACE_HORIZONTAL, [Left, Right], 3),
    Trace::new(TRACE_DOWN_RIGHT, [Down, Right], 5),
    Trace::new(TRACE_DOWN_LEFT, [Down, Left], 7),
    Trace::new(TRACE_UP_RIGHT, [Up, Right], 11),
    Trace::new(TRACE_UP_LEFT, [Up, Left], 13),
];

struct Trace {
    shape: u8,
    connects: [Direction; 2],
    base_print_time: u64,
}

impl Trace {
    const fn new(shape: u8, connects: [Direction; 2], base_print_time: u64) -> Self {
        Self {
            shape,
            connects,
            base_print_time,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Connection {
    Unknown,
    Connected,
    Blocked,
}

#[derive(Debug)]
struct Contradiction;

#[derive(Clone, Copy)]
struct Tile {
    connections: Directions<Connection>,
    trace_end: usize,
}

impl Tile {
    fn base_print_time(self) -> u64 {
        TRACES
            .iter()
            .filter(|trace| {
                trace.connects.map(|direction| self.connections[direction]) == [Connected; 2]
            })
            .map(|trace| trace.base_print_time)
            .sum()
    }

    fn unknown(self) -> impl Iterator<Item = Direction> {
        Direction::ALL
            .into_iter()
            .filter(move |&direction| self.connections[direction] == Unknown)
    }

    fn count(self, connection: Connection) -> usize {
        self.connections
            .iter()
            .filter(|&&other| other == connection)
            .count()
    }
}

#[derive(Clone, Copy)]
struct Checkpoint {
    history: usize,
    missing_connections: usize,
}

struct Mainboard {
    tiles: Grid<Tile>,
    missing_connections: usize,
    queue: Vec<usize>,
    guessing: bool,
    history: Vec<(usize, Tile)>,
}

impl Mainboard {
    fn from_input(input: Input) -> Self {
        // Read in with an obstructed halo to make everything easier.
        let tiles = input.to_grid(OBSTRUCTION);
        let obstruction = Tile {
            connections: Directions::all(Blocked),
            trace_end: 0,
        };
        let mut mainboard = Self {
            tiles: Grid::new(tiles.width(), tiles.height(), obstruction),
            missing_connections: 0,
            queue: Vec::new(),
            guessing: false,
            history: Vec::new(),
        };

        // Queue up everything that's not an obstructed tile.
        mainboard.queue = tiles
            .all_positions()
            .filter(|&tile| tiles[tile] != OBSTRUCTION)
            .collect();
        mainboard.missing_connections = mainboard.queue.len();
        for &tile in &mainboard.queue {
            let connections = Directions::from_fn(|direction| {
                if tiles[tiles.neighbour(tile, direction)] == OBSTRUCTION {
                    Blocked
                } else {
                    Unknown
                }
            });
            mainboard.tiles[tile] = Tile {
                connections,
                trace_end: tile,
            };
        }
        for tile in tiles.all_positions() {
            let Some(trace) = TRACES.iter().find(|trace| trace.shape == tiles[tile]) else {
                continue;
            };
            for direction in Direction::ALL {
                let connection = if trace.connects.contains(&direction) {
                    Connected
                } else {
                    Blocked
                };
                mainboard.connect(tile, direction, connection).unwrap();
            }
        }
        mainboard
    }

    fn print_time(&self) -> u64 {
        self.tiles
            .rows()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().map(move |(x, tile)| {
                    let position_factor = 1 + y + 1000 * x;
                    tile.base_print_time() * position_factor as u64
                })
            })
            .sum()
    }

    fn amend(&mut self, tile: usize) -> &mut Tile {
        // Only track changes while guessing (to undo them).
        if self.guessing {
            self.history.push((tile, self.tiles[tile]));
        }
        &mut self.tiles[tile]
    }

    fn connect(
        &mut self,
        tile: usize,
        direction: Direction,
        connection: Connection,
    ) -> Result<(), Contradiction> {
        let current = self.tiles[tile].connections[direction];
        if current == connection {
            return Ok(());
        }
        if current != Unknown {
            return Err(Contradiction);
        }
        let neighbour = self.tiles.neighbour(tile, direction);
        self.amend(tile).connections[direction] = connection;
        self.amend(neighbour).connections[direction.opposite()] = connection;
        self.queue.extend([tile, neighbour]);
        if connection == Connected {
            self.join_traces(tile, neighbour)?;
        }
        Ok(())
    }

    fn join_traces(&mut self, tile: usize, neighbour: usize) -> Result<(), Contradiction> {
        if self.missing_connections == 0 {
            return Err(Contradiction);
        }
        self.missing_connections -= 1;
        let (end, other_end) = (self.tiles[tile].trace_end, self.tiles[neighbour].trace_end);
        // The loop can only close with the last connection, or some tiles would be left out.
        let closes_loop = end == neighbour;
        if closes_loop {
            if self.missing_connections > 0 {
                return Err(Contradiction);
            }
        } else {
            self.amend(end).trace_end = other_end;
            self.amend(other_end).trace_end = end;
        }
        Ok(())
    }

    fn deduce_traces(&mut self) {
        self.deduce().unwrap();
    }

    fn deduce(&mut self) -> Result<(), Contradiction> {
        while let Some(tile) = self.queue.pop() {
            let connected = self.tiles[tile].count(Connected);
            let possible = 4 - self.tiles[tile].count(Blocked);
            if connected > 2 || possible < 2 {
                return Err(Contradiction);
            }

            // Each tile has only two connections, so either the rest are blocked or connected.
            if connected == 2 || possible == 2 {
                let connection = if connected == 2 { Blocked } else { Connected };
                for direction in self.tiles[tile].unknown() {
                    self.connect(tile, direction, connection)?;
                }
            }
        }
        Ok(())
    }

    fn repair_loop(&mut self) {
        self.guessing = true;
        self.search(0).unwrap();
    }

    fn search(&mut self, from: usize) -> Result<(), Contradiction> {
        self.deduce()?;
        let Some((tile, direction)) = self.first_unknown(from) else {
            return Ok(());
        };
        self.guess(tile, direction, Connected)
            .or_else(|_| self.guess(tile, direction, Blocked))
    }

    fn first_unknown(&self, from: usize) -> Option<(usize, Direction)> {
        self.tiles.all_positions_from(from).find_map(|tile| {
            self.tiles[tile]
                .unknown()
                .next()
                .map(|direction| (tile, direction))
        })
    }

    // Try a connection and keep going till it all goes wrong... (then undo it).
    fn guess(
        &mut self,
        tile: usize,
        direction: Direction,
        connection: Connection,
    ) -> Result<(), Contradiction> {
        let checkpoint = self.checkpoint();
        self.connect(tile, direction, connection)
            .and_then(|()| self.search(tile))
            .inspect_err(|_| self.undo_to(checkpoint))
    }

    fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            history: self.history.len(),
            missing_connections: self.missing_connections,
        }
    }

    fn undo_to(&mut self, checkpoint: Checkpoint) {
        self.missing_connections = checkpoint.missing_connections;
        self.queue.clear();
        for (tile, previous) in self.history.drain(checkpoint.history..).rev() {
            self.tiles[tile] = previous;
        }
    }
}

#[aoc::main]
fn solve(input: Input) -> (u64, u64) {
    let mut mainboard = Mainboard::from_input(input);

    mainboard.deduce_traces();
    let part1 = mainboard.print_time();

    mainboard.repair_loop();
    let part2 = mainboard.print_time();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE_1: &str = indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "};
    const SAMPLE_2: &str = indoc! {"
        F-7
        |#|
        L-J
    "};
    const SAMPLE_3: &str = indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "};

    #[test]
    fn part1() {
        assert_eq!(solve(Input::sample(SAMPLE_1)).0, 290521);
        assert_eq!(solve(Input::sample(SAMPLE_2)).0, 50104);
        assert_eq!(solve(Input::sample(SAMPLE_3)).0, 1853455);
    }

    #[test]
    fn part2() {
        assert_eq!(solve(Input::sample(SAMPLE_1)).1, 662985);
        assert_eq!(solve(Input::sample(SAMPLE_2)).1, 50104);
        assert_eq!(solve(Input::sample(SAMPLE_3)).1, 2663193);
    }

    aoc::check_actual!(solve);
}
