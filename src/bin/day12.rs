use Direction::{Left, Right};
use Mode::{Mundane, Recursive};
use aoc::prelude::*;
use rayon::prelude::*;

const OUTSIDE: u8 = b' ';
const FLOOR: u8 = b'.';
const WORKSHOP: u8 = b'T';
const RECURSIVE_EXPANSIONS: usize = 8;

const UNREACHABLE: usize = usize::MAX;

struct Schematic {
    rooms: HashMap<u8, Room>,
}

impl Schematic {
    fn from_input(input: Input) -> Self {
        let rooms = input.split("\n\n\n").map(Room::parse).collect();
        Self { rooms }
    }

    // Deployed inside out, as a room depends on the rooms deployed within it.
    fn deploy(&self, room: u8, recursive_expansions: usize) -> DeployedRoom {
        let floor = HashMap::from_iter([(FLOOR, DeployedRoom::FLOOR)]);
        let mut deployed = self.deploy_every_room(Mundane, &floor);

        for _ in 0..recursive_expansions {
            deployed = self.deploy_every_room(Recursive, &deployed);
        }
        DeployedRoom::from_layout(self.rooms[&room].layout(Recursive), &deployed)
    }

    fn deploy_every_room(&self, mode: Mode, inside: &DeployedRooms) -> DeployedRooms {
        self.rooms
            .par_iter()
            .map(|(&name, room)| (name, DeployedRoom::from_layout(room.layout(mode), inside)))
            .collect()
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Recursive,
    Mundane,
}

struct Room {
    recursive: Grid,
    mundane: Grid,
}

impl Room {
    fn parse(room: Input) -> (u8, Self) {
        let (name, layouts) = room
            .strip_prefix("Room \"")
            .and_then(|room| room.split_once("\":\n\n"))
            .unwrap();
        let (recursive, mundane) = layouts.split_once("\n\n").unwrap();
        let room = Self {
            recursive: recursive.to_grid(OUTSIDE),
            mundane: mundane.to_grid(OUTSIDE),
        };
        (name[0], room)
    }

    fn layout(&self, mode: Mode) -> &Grid {
        match mode {
            Recursive => &self.recursive,
            Mundane => &self.mundane,
        }
    }
}

type DeployedRooms = HashMap<u8, DeployedRoom>;

#[derive(Clone, Copy)]
struct DeployedRoom {
    fewest_steps: Directions<Directions<usize>>,
}

impl DeployedRoom {
    const WALL: Self = Self {
        fewest_steps: Directions::all(Directions::all(UNREACHABLE)),
    };
    const FLOOR: Self = Self {
        fewest_steps: Directions::all(Directions::all(0)),
    };

    fn from_layout(layout: &Grid, inside: &DeployedRooms) -> Self {
        let middle = layout.width() as i32 / 2;
        let centre = Point::new(middle, middle);
        let doorways = Directions::from_fn(|side| layout.position(centre + side.point() * middle));
        let fewest_steps =
            Directions::from_fn(|from| Self::dijkstra(layout, inside, &doorways, from));
        Self { fewest_steps }
    }

    // Nodes are the doorway on one side of a cell, reached after crossing that cell.
    fn dijkstra(
        layout: &Grid,
        inside: &DeployedRooms,
        doorways: &Directions<usize>,
        from: Direction,
    ) -> Directions<usize> {
        let mut steps = Grid::new(
            layout.width(),
            layout.height(),
            Directions::all(UNREACHABLE),
        );

        let crossings = |position: usize, entry: Direction| {
            let cell = inside.get(&layout[position]).unwrap_or(&DeployedRoom::WALL);
            Direction::ALL
                .into_iter()
                .map(move |exit| (cell.fewest_steps[entry][exit], position, exit))
                .filter(|&(cost, _, _)| cost != UNREACHABLE)
        };

        let mut queue = BinaryHeap::from_iter(crossings(doorways[from], from).map(Reverse));
        while let Some(Reverse((distance, position, exit))) = queue.pop() {
            if steps[position][exit] != UNREACHABLE {
                continue;
            }
            steps[position][exit] = distance;

            // The Grid Halo is solid walls so doors to that lead nowhere.
            let (next, entry) = (layout.neighbour(position, exit), exit.opposite());
            for (cost, next, exit) in crossings(next, entry) {
                if exit != entry {
                    queue.push(Reverse((distance + 1 + cost, next, exit)));
                }
            }
        }
        Directions::from_fn(|to| steps[doorways[to]][to])
    }
}

#[aoc::main]
fn solve(input: Input) -> (usize, &'static str) {
    let schematic = Schematic::from_input(input);
    let workshop = schematic.deploy(WORKSHOP, RECURSIVE_EXPANSIONS);
    let part1 = workshop.fewest_steps[Left][Right];

    // No part 2 on day 12.
    (part1, "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const SAMPLE: &str = indoc! {"
        Room \"T\":

        92tt9
        2929t
        TTt2T
        ttt29
        99t9t

        ##.##
        ##..#
        ..#..
        #...#
        ##.##


        Room \"t\":

        t9tt9
        9t2tt
        t9t9t
        tt22t
        9tt29

        ##.##
        ##..#
        ..#..
        #..##
        ##.##


        Room \"9\":

        92229
        ttt9t
        t2ttt
        t9t29
        9tt9t

        ##.##
        ###.#
        ..#..
        #.###
        ##.##


        Room \"2\":

        92299
        222t2
        222t2
        9t222
        29229

        ##.##
        #..##
        ..#..
        ##..#
        ##.##
    "};
    const SAMPLE_PART1_ANSWER: usize = 19472200;
    const SAMPLE_PART2_ANSWER: &str = "";

    aoc::check_part1!(solve, SAMPLE, SAMPLE_PART1_ANSWER);
    aoc::check_part2!(solve, SAMPLE, SAMPLE_PART2_ANSWER);
    aoc::check_actual!(solve);
}
