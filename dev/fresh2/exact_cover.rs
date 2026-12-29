//! Dancing links over index vectors: sudoku, pentomino tilings and n-queens on one solver.

use std::ops::ControlFlow;

struct Dlx {
    left: Vec<u32>,
    right: Vec<u32>,
    up: Vec<u32>,
    down: Vec<u32>,
    col: Vec<u32>,
    row_of: Vec<u32>,
    size: Vec<u32>,
    rows: u32,
    nodes_visited: u64,
}

impl Dlx {
    /// The first `primary` columns must be covered exactly once, the others at most once.
    fn new(primary: usize, secondary: usize) -> Self {
        let n = (primary + secondary + 1) as u32;
        let ids: Vec<u32> = (0..n).collect();
        let mut d = Dlx {
            left: ids.clone(),
            right: ids.clone(),
            up: ids.clone(),
            down: ids.clone(),
            col: ids,
            row_of: vec![u32::MAX; n as usize],
            size: vec![0; n as usize],
            rows: 0,
            nodes_visited: 0,
        };
        for i in 0..=primary {
            d.right[i] = if i == primary { 0 } else { i as u32 + 1 };
            d.left[i] = if i == 0 { primary as u32 } else { i as u32 - 1 };
        }
        d
    }

    fn add_row(&mut self, cols: &[usize]) -> u32 {
        let row = self.rows;
        self.rows += 1;
        let first = self.col.len() as u32;
        for (i, &c) in cols.iter().enumerate() {
            let c = c + 1;
            let node = first + i as u32;
            let last = first + cols.len() as u32 - 1;
            self.left.push(if i == 0 { last } else { node - 1 });
            self.right.push(if node == last { first } else { node + 1 });
            let above = self.up[c];
            self.up.push(above);
            self.down.push(c as u32);
            self.down[above as usize] = node;
            self.up[c] = node;
            self.col.push(c as u32);
            self.row_of.push(row);
            self.size[c] += 1;
        }
        row
    }

    fn cover(&mut self, c: usize) {
        let (l, r) = (self.left[c], self.right[c]);
        self.right[l as usize] = r;
        self.left[r as usize] = l;
        let mut i = self.down[c] as usize;
        while i != c {
            let mut j = self.right[i] as usize;
            while j != i {
                let (u, d) = (self.up[j], self.down[j]);
                self.down[u as usize] = d;
                self.up[d as usize] = u;
                self.size[self.col[j] as usize] -= 1;
                j = self.right[j] as usize;
            }
            i = self.down[i] as usize;
        }
    }

    fn uncover(&mut self, c: usize) {
        let mut i = self.up[c] as usize;
        while i != c {
            let mut j = self.left[i] as usize;
            while j != i {
                self.size[self.col[j] as usize] += 1;
                let (u, d) = (self.up[j] as usize, self.down[j] as usize);
                self.down[u] = j as u32;
                self.up[d] = j as u32;
                j = self.left[j] as usize;
            }
            i = self.up[i] as usize;
        }
        let (l, r) = (self.left[c] as usize, self.right[c] as usize);
        self.right[l] = c as u32;
        self.left[r] = c as u32;
    }

    fn solve<F>(&mut self, found: &mut F) -> ControlFlow<()>
    where
        F: FnMut(&[u32]) -> ControlFlow<()>,
    {
        let mut stack = Vec::new();
        self.search(&mut stack, found)
    }

    fn search<F>(&mut self, stack: &mut Vec<u32>, found: &mut F) -> ControlFlow<()>
    where
        F: FnMut(&[u32]) -> ControlFlow<()>,
    {
        self.nodes_visited += 1;
        if self.right[0] == 0 {
            return found(stack);
        }
        let mut c = self.right[0] as usize;
        let mut j = self.right[c] as usize;
        while j != 0 {
            if self.size[j] < self.size[c] {
                c = j;
            }
            j = self.right[j] as usize;
        }
        if self.size[c] == 0 {
            return ControlFlow::Continue(());
        }
        self.cover(c);
        let mut flow = ControlFlow::Continue(());
        let mut r = self.down[c] as usize;
        while r != c {
            stack.push(self.row_of[r]);
            let mut j = self.right[r] as usize;
            while j != r {
                self.cover(self.col[j] as usize);
                j = self.right[j] as usize;
            }
            flow = self.search(stack, found);
            let mut j = self.left[r] as usize;
            while j != r {
                self.uncover(self.col[j] as usize);
                j = self.left[j] as usize;
            }
            stack.pop();
            if flow.is_break() {
                break;
            }
            r = self.down[r] as usize;
        }
        self.uncover(c);
        flow
    }
}

type Grid = [[u8; 9]; 9];

fn parse_grid(s: &str) -> Option<Grid> {
    let mut g = Grid::default();
    let cells: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if cells.len() != 81 {
        return None;
    }
    for (i, b) in cells.into_iter().enumerate() {
        g[i / 9][i % 9] = match b {
            b'.' => 0,
            b'1'..=b'9' => b - b'0',
            _ => return None,
        };
    }
    Some(g)
}

fn sudoku(grid: &Grid, limit: usize) -> (Vec<Grid>, u64) {
    let mut d = Dlx::new(324, 0);
    let mut moves = vec![];
    for (r, row) in grid.iter().enumerate() {
        for (c, &given) in row.iter().enumerate() {
            for v in 0..9 {
                if given != 0 && given as usize != v + 1 {
                    continue;
                }
                let b = r / 3 * 3 + c / 3;
                d.add_row(&[r * 9 + c, 81 + r * 9 + v, 162 + c * 9 + v, 243 + b * 9 + v]);
                moves.push((r, c, v as u8 + 1));
            }
        }
    }
    let mut out = Vec::new();
    let _ = d.solve(&mut |rows| {
        let mut g = [[0; 9]; 9];
        for &i in rows {
            let (r, c, v) = moves[i as usize];
            g[r][c] = v;
        }
        out.push(g);
        if out.len() >= limit { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    });
    (out, d.nodes_visited)
}

fn show(g: &Grid) {
    for (r, row) in g.iter().enumerate() {
        if r % 3 == 0 && r > 0 {
            println!("------+-------+------");
        }
        let parts: Vec<String> =
            row.chunks(3).map(|c| c.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")).collect();
        println!("{}", parts.join(" | "));
    }
}

fn queens(n: usize) -> usize {
    let diagonals = 2 * n - 1;
    let mut d = Dlx::new(2 * n, 2 * diagonals);
    for r in 0..n {
        for c in 0..n {
            d.add_row(&[r, n + c, 2 * n + r + c, 2 * n + diagonals + r + n - 1 - c]);
        }
    }
    let mut count = 0;
    let done = d.solve(&mut |_| {
        count += 1;
        ControlFlow::Continue(())
    });
    assert!(done.is_continue());
    count
}

const PIECES: [(char, &[(i32, i32)]); 6] = [
    ('I', &[(0, 0), (0, 1), (0, 2), (0, 3), (0, 4)]),
    ('L', &[(0, 0), (1, 0), (2, 0), (3, 0), (3, 1)]),
    ('P', &[(0, 0), (0, 1), (1, 0), (1, 1), (2, 0)]),
    ('U', &[(0, 0), (0, 2), (1, 0), (1, 1), (1, 2)]),
    ('V', &[(0, 0), (1, 0), (2, 0), (2, 1), (2, 2)]),
    ('Y', &[(0, 1), (1, 0), (1, 1), (2, 1), (3, 1)]),
];

fn orientations(cells: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>> {
    let mut all: Vec<Vec<(i32, i32)>> = Vec::new();
    let mut cur = cells.to_vec();
    for i in 0..8 {
        let (mr, mc) = cur.iter().fold((i32::MAX, i32::MAX), |(a, b), &(r, c)| (a.min(r), b.min(c)));
        let mut norm: Vec<_> = cur.iter().map(|&(r, c)| (r - mr, c - mc)).collect();
        norm.sort_unstable();
        all.push(norm);
        cur = if i == 3 {
            cells.iter().map(|&(r, c)| (r, -c)).collect()
        } else {
            cur.into_iter().map(|(r, c)| (c, -r)).collect()
        };
    }
    all.sort();
    all.dedup();
    all
}

fn tile(height: i32, width: i32) -> (usize, Option<String>) {
    let mut d = Dlx::new(PIECES.len() + (height * width) as usize, 0);
    let mut placed = Vec::new();
    for (p, (name, cells)) in PIECES.iter().enumerate() {
        for shape in orientations(cells) {
            for r0 in 0..height {
                for c0 in 0..width {
                    let abs: Option<Vec<usize>> = shape
                        .iter()
                        .map(|&(r, c)| {
                            let (r, c) = (r + r0, c + c0);
                            (r < height && c < width).then_some((r * width + c) as usize)
                        })
                        .collect();
                    if let Some(abs) = abs {
                        let cols: Vec<usize> =
                            std::iter::once(p).chain(abs.iter().map(|x| x + PIECES.len())).collect();
                        d.add_row(&cols);
                        placed.push((*name, abs));
                    }
                }
            }
        }
    }
    let mut n = 0;
    let mut first = None;
    d.solve(&mut |rows| {
        n += 1;
        first.get_or_insert_with(|| {
            let mut board = vec!['?'; (height * width) as usize];
            for &i in rows {
                let (name, cells) = &placed[i as usize];
                cells.iter().for_each(|&c| board[c] = *name);
            }
            board.chunks(width as usize).map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("\n")
        });
        ControlFlow::Continue(())
    });
    (n, first)
}

fn main() {
    let puzzle = "
        53..7.... 6..195... .98....6.
        8...6...3 4..8.3..1 7...2...6
        .6....28. ...419..5 ....8..79";
    let grid = parse_grid(puzzle).expect("81 cells");
    let (solutions, visited) = sudoku(&grid, 10);
    println!("{} solution(s), {visited} nodes", solutions.len());
    show(&solutions[0]);

    let mut loose = grid;
    loose[0] = [0; 9];
    loose[1] = [0; 9];
    let (many, _) = sudoku(&loose, 25);
    println!("{} solutions without the first two rows (limit 25)", many.len());
    let mut wrong = grid;
    wrong[0][2] = 5;
    println!("contradiction: {:?}", sudoku(&wrong, 1).0.len());
    println!("{:?}", parse_grid("12x"));

    println!("queens: {:?}", (1..=7).map(queens).collect::<Vec<_>>());
    println!("orientations: {:?}", PIECES.map(|(n, c)| (n, orientations(c).len())));
    let (n, first) = tile(5, 6);
    println!("{n} tilings of 5x6\n{}", first.as_deref().unwrap_or("none"));
}
