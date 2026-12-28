use std::fmt;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Dead,
    Alive,
}
struct World {
    w: usize,
    h: usize,
    cells: Vec<Vec<Cell>>,
}
impl World {
    fn from_str(s: &str) -> World {
        let cells: Vec<Vec<Cell>> = s
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| if c == '#' { Cell::Alive } else { Cell::Dead })
                    .collect()
            })
            .collect();
        World {
            w: cells[0].len(),
            h: cells.len(),
            cells,
        }
    }
    fn neighbors(&self, y: usize, x: usize) -> usize {
        let mut n = 0;
        for dy in [self.h - 1, 0, 1] {
            for dx in [self.w - 1, 0, 1] {
                if dy == 0 && dx == 0 {
                    continue;
                }
                if self.cells[(y + dy) % self.h][(x + dx) % self.w] == Cell::Alive {
                    n += 1;
                }
            }
        }
        n
    }
    fn step(&mut self) {
        let mut next = self.cells.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                next[y][x] = match (self.cells[y][x], self.neighbors(y, x)) {
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    (Cell::Dead, 3) => Cell::Alive,
                    _ => Cell::Dead,
                };
            }
        }
        self.cells = next;
    }
}
impl fmt::Display for World {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.cells {
            let line: String = row
                .iter()
                .map(|&c| if c == Cell::Alive { '#' } else { '.' })
                .collect();
            writeln!(f, "{}", line)?;
        }
        Ok(())
    }
}
fn main() {
    let mut w = World::from_str(".#...\n..#..\n###..\n.....\n.....");
    for i in 0..5 {
        println!("gen {}\n{}", i, w);
        w.step();
    }
}
