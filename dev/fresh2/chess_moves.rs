// Chess rules: FEN, legal move generation, perft counts and algebraic notation.

use std::fmt::{self, Write};
use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Color { White, Black }

impl std::ops::Not for Color {
    type Output = Color;
    fn not(self) -> Color {
        match self { Color::White => Color::Black, Color::Black => Color::White }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
enum Kind { Pawn, Knight, Bishop, Rook, Queen, King }

impl Kind {
    fn letter(self) -> char { b"PNBRQK"[self as usize] as char }
}

type Piece = (Color, Kind);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Square(i8);

impl Square {
    fn new(file: i8, rank: i8) -> Option<Square> {
        ((0..8).contains(&file) && (0..8).contains(&rank)).then(|| Square(rank * 8 + file))
    }
    const fn file(self) -> i8 { self.0 & 7 }
    const fn rank(self) -> i8 { self.0 >> 3 }
    fn offset(self, (df, dr): (i8, i8)) -> Option<Square> {
        Square::new(self.file() + df, self.rank() + dr)
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", (b'a' + self.file() as u8) as char, self.rank() + 1)
    }
}
impl fmt::Debug for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(self, f) }
}
impl FromStr for Square {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match *s.as_bytes() {
            [f @ b'a'..=b'h', r @ b'1'..=b'8'] => Ok(Square((r - b'1') as i8 * 8 + (f - b'a') as i8)),
            _ => Err(format!("bad square {s:?}")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Move { from: Square, to: Square, promote: Option<Kind> }

#[derive(Clone)]
struct Board {
    cells: [Option<Piece>; 64],
    turn: Color,
    castle: u8,
    en_passant: Option<Square>,
    halfmove: u16,
    fullmove: u16,
}

const KNIGHT: [(i8, i8); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const DIAGONAL: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];
const STRAIGHT: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

impl FromStr for Board {
    type Err = String;
    fn from_str(s: &str) -> Result<Board, String> {
        let fields: Vec<&str> = s.split(' ').collect();
        let [placement, turn, castle, ep, rest @ ..] = fields.as_slice() else {
            return Err(format!("expected at least 4 fields, got {}", fields.len()));
        };
        let mut cells = [None; 64];
        let ranks: Vec<_> = placement.split('/').collect();
        if ranks.len() != 8 {
            return Err(format!("{} ranks", ranks.len()));
        }
        for (r, row) in ranks.iter().enumerate() {
            let mut file = 0usize;
            for c in row.chars() {
                if let Some(d) = c.to_digit(10) {
                    file += d as usize;
                    continue;
                }
                let kind = match c.to_ascii_uppercase() {
                    'P' => Kind::Pawn, 'N' => Kind::Knight, 'B' => Kind::Bishop,
                    'R' => Kind::Rook, 'Q' => Kind::Queen, 'K' => Kind::King,
                    _ => return Err(format!("unknown piece {c:?}")),
                };
                let color = if c.is_uppercase() { Color::White } else { Color::Black };
                *cells.get_mut((7 - r) * 8 + file).ok_or("rank too long")? = Some((color, kind));
                file += 1;
            }
            if file != 8 {
                return Err(format!("rank {} has {file} files", 8 - r));
            }
        }
        let num = |i: usize, default: u16| rest.get(i).map_or(Ok(default), |s| s.parse::<u16>().map_err(|e| e.to_string()));
        Ok(Board {
            cells,
            turn: match *turn { "w" => Color::White, "b" => Color::Black, t => return Err(format!("turn {t}")) },
            castle: castle.chars().filter_map(|c| "KQkq".find(c)).fold(0, |m, i| m | 1 << i),
            en_passant: if *ep == "-" { None } else { Some(ep.parse()?) },
            halfmove: num(0, 0)?,
            fullmove: num(1, 1)?,
        })
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.cells[rank * 8 + file] {
                    None => empty += 1,
                    Some((color, kind)) => {
                        if empty > 0 { write!(f, "{empty}")?; empty = 0; }
                        let l = kind.letter();
                        f.write_char(if color == Color::White { l } else { l.to_ascii_lowercase() })?;
                    }
                }
            }
            if empty > 0 { write!(f, "{empty}")?; }
            if rank > 0 { f.write_char('/')?; }
        }
        let castle: String = "KQkq".chars().enumerate().filter(|(i, _)| self.castle >> i & 1 == 1).map(|(_, c)| c).collect();
        write!(f, " {} {} ", if self.turn == Color::White { 'w' } else { 'b' }, if castle.is_empty() { "-" } else { &castle })?;
        match self.en_passant { Some(s) => write!(f, "{s}")?, None => f.write_str("-")? }
        write!(f, " {} {}", self.halfmove, self.fullmove)
    }
}

impl Board {
    fn at(&self, s: Square) -> Option<Piece> { self.cells[s.0 as usize] }

    fn squares(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        self.cells.iter().enumerate().filter_map(|(i, c)| c.map(|p| (Square(i as i8), p)))
    }

    fn attacked(&self, target: Square, by: Color) -> bool {
        let dir = if by == Color::White { -1 } else { 1 };
        if [(-1, dir), (1, dir)].iter().any(|&d| target.offset(d).and_then(|s| self.at(s)) == Some((by, Kind::Pawn))) {
            return true;
        }
        if KNIGHT.iter().filter_map(|&d| target.offset(d)).any(|s| self.at(s) == Some((by, Kind::Knight))) {
            return true;
        }
        for (dirs, slider) in [(DIAGONAL, Kind::Bishop), (STRAIGHT, Kind::Rook)] {
            for d in dirs {
                let mut dist = 0;
                let mut cur = target.offset(d);
                while let Some(s) = cur {
                    dist += 1;
                    if let Some((c, k)) = self.at(s) {
                        if c == by && (k == slider || k == Kind::Queen || (k == Kind::King && dist == 1)) {
                            return true;
                        }
                        break;
                    }
                    cur = s.offset(d);
                }
            }
        }
        false
    }

    fn in_check(&self, color: Color) -> bool {
        self.squares().find(|&(_, p)| p == (color, Kind::King)).is_some_and(|(k, _)| self.attacked(k, !color))
    }

    fn pseudo_moves(&self) -> Vec<Move> {
        let mut out = Vec::with_capacity(48);
        let me = self.turn;
        for (from, (_, kind)) in self.squares().filter(|(_, p)| p.0 == me) {
            let mut slide = |dirs: &[(i8, i8)], far: bool| {
                for &d in dirs {
                    let mut cur = from.offset(d);
                    while let Some(to) = cur {
                        match self.at(to) {
                            Some((c, _)) if c == me => break,
                            hit => out.push(Move { from, to, promote: None }) == () && hit.is_some(),
                        };
                        if self.at(to).is_some() || !far { break; }
                        cur = to.offset(d);
                    }
                }
            };
            match kind {
                Kind::Knight => slide(&KNIGHT, false),
                Kind::Bishop => slide(&DIAGONAL, true),
                Kind::Rook => slide(&STRAIGHT, true),
                Kind::Queen => { slide(&DIAGONAL, true); slide(&STRAIGHT, true) }
                Kind::King => {
                    slide(&DIAGONAL, false);
                    slide(&STRAIGHT, false);
                    let (home, shift) = if me == Color::White { (4, 0) } else { (60, 2) };
                    if from.0 == home && !self.attacked(from, !me) {
                        let free = |s: &[i8]| s.iter().all(|&i| self.cells[(home + i) as usize].is_none());
                        if self.castle >> shift & 1 == 1 && free(&[1, 2]) && !self.attacked(Square(home + 1), !me) {
                            out.push(Move { from, to: Square(home + 2), promote: None });
                        }
                        if self.castle >> shift & 2 == 2 && free(&[-1, -2, -3]) && !self.attacked(Square(home - 1), !me) {
                            out.push(Move { from, to: Square(home - 2), promote: None });
                        }
                    }
                }
                Kind::Pawn => {
                    let (dir, start, last) = match me { Color::White => (1, 1, 7), Color::Black => (-1, 6, 0) };
                    let mut push = |to: Square| {
                        if to.rank() == last {
                            for k in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                                out.push(Move { from, to, promote: Some(k) });
                            }
                        } else {
                            out.push(Move { from, to, promote: None });
                        }
                    };
                    if let Some(one) = from.offset((0, dir)).filter(|&s| self.at(s).is_none()) {
                        push(one);
                        if let Some(two) = one.offset((0, dir)).filter(|&s| from.rank() == start && self.at(s).is_none()) {
                            push(two);
                        }
                    }
                    for df in [-1, 1] {
                        let Some(to) = from.offset((df, dir)) else { continue };
                        if self.at(to).is_some_and(|(c, _)| c != me) || self.en_passant == Some(to) {
                            push(to);
                        }
                    }
                }
            }
        }
        out
    }

    fn play(&self, m: Move) -> Board {
        let mut b = self.clone();
        let (color, kind) = b.cells[m.from.0 as usize].take().expect("no piece to move");
        let captured = b.cells[m.to.0 as usize].replace((color, m.promote.unwrap_or(kind)));
        b.en_passant = None;
        b.halfmove += 1;
        if kind == Kind::Pawn || captured.is_some() { b.halfmove = 0; }
        match kind {
            Kind::Pawn if self.en_passant == Some(m.to) => b.cells[(m.from.rank() * 8 + m.to.file()) as usize] = None,
            Kind::Pawn if (m.from.0 - m.to.0).abs() == 16 => b.en_passant = Some(Square((m.from.0 + m.to.0) / 2)),
            Kind::King if m.to.0 - m.from.0 == 2 => b.cells.swap(m.to.0 as usize + 1, m.to.0 as usize - 1),
            Kind::King if m.from.0 - m.to.0 == 2 => b.cells.swap(m.to.0 as usize - 2, m.to.0 as usize + 1),
            _ => {}
        }
        for s in [m.from, m.to] {
            b.castle &= !match s.0 { 0 => 2, 4 => 3, 7 => 1, 56 => 8, 60 => 12, 63 => 4, _ => 0 };
        }
        if color == Color::Black { b.fullmove += 1; }
        b.turn = !color;
        b
    }

    fn legal_moves(&self) -> Vec<(Move, Board)> {
        self.pseudo_moves().into_iter().map(|m| (m, self.play(m))).filter(|(_, b)| !b.in_check(self.turn)).collect()
    }

    fn perft(&self, depth: u32) -> u64 {
        match depth {
            0 => 1,
            1 => self.legal_moves().len() as u64,
            _ => self.legal_moves().iter().map(|(_, b)| b.perft(depth - 1)).sum(),
        }
    }

    fn san(&self, m: Move) -> String {
        let (_, kind) = self.at(m.from).unwrap();
        let legal = self.legal_moves();
        let after = &legal.iter().find(|(x, _)| *x == m).expect("legal").1;
        let mut s = String::new();
        if kind == Kind::King && (m.from.0 - m.to.0).abs() == 2 {
            s += if m.to > m.from { "O-O" } else { "O-O-O" };
        } else {
            let takes = self.at(m.to).is_some() || (kind == Kind::Pawn && m.from.file() != m.to.file());
            if kind == Kind::Pawn {
                if takes { s.push((b'a' + m.from.file() as u8) as char); }
            } else {
                s.push(kind.letter());
                let rivals: Vec<Square> = legal.iter().map(|(x, _)| *x)
                    .filter(|x| x.to == m.to && x.from != m.from && self.at(x.from).map(|p| p.1) == Some(kind))
                    .map(|x| x.from).collect();
                let name = m.from.to_string();
                if !rivals.is_empty() {
                    s += match (rivals.iter().any(|r| r.file() == m.from.file()), rivals.iter().any(|r| r.rank() == m.from.rank())) {
                        (false, _) => &name[..1],
                        (true, false) => &name[1..],
                        (true, true) => &name,
                    };
                }
            }
            if takes { s.push('x'); }
            write!(s, "{}", m.to).unwrap();
            if let Some(k) = m.promote { write!(s, "={}", k.letter()).unwrap(); }
        }
        if after.in_check(after.turn) { s.push(if after.legal_moves().is_empty() { '#' } else { '+' }); }
        s
    }
}

fn main() {
    let positions = [
        ("start", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 3),
        ("kiwipete", "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 2),
        ("endgame", "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 3),
        ("promotions", "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1", 2),
    ];
    for (name, fen, depth) in positions {
        let b: Board = fen.parse().unwrap();
        assert_eq!(b.to_string(), fen);
        println!("{name:<11}{:?}", (1..=depth).map(|d| b.perft(d)).collect::<Vec<_>>());
    }

    let mut b: Board = positions[0].1.parse().unwrap();
    let game = "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5c6 d7c6 e1g1 c8g4 h2h3 h7h5 h3g4 h5g4 f3e5 d8h4 f2f3 g4g3 d1e2 h4h1";
    let mut line = String::new();
    for (i, w) in game.split(' ').enumerate() {
        let m = Move { from: w[..2].parse().unwrap(), to: w[2..4].parse().unwrap(), promote: None };
        if i % 2 == 0 { let _ = write!(line, "{}. ", i / 2 + 1); }
        match b.legal_moves().into_iter().find(|(x, _)| *x == m) {
            Some((_, next)) => { line += &b.san(m); line.push(' '); b = next; }
            None => { println!("{w} is illegal here"); break; }
        }
    }
    println!("{}", line.trim_end());
    println!("{b}");

    let promo: Board = positions[3].1.parse().unwrap();
    let mut names: Vec<String> = promo.legal_moves().iter().map(|(m, _)| promo.san(*m)).collect();
    names.sort();
    println!("{}", names.join(" "));
    let ambiguous: Board = "4k3/8/8/8/R6R/8/8/R3K3 w Q - 5 40".parse().unwrap();
    let sans: Vec<_> = ambiguous.legal_moves().iter().map(|(m, _)| ambiguous.san(*m)).filter(|s| s.starts_with(['R', 'O'])).collect();
    println!("{}", sans.join(" "));

    for bad in ["", "8/8/8/8 w - -", "9/8/8/8/8/8/8/8 w - -", "8/8/8/8/8/8/8/7x w - -", "8/8/8/8/8/8/8/8 x - -", "8/8/8/8/8/8/8/8 w - z9", "8/8/8/8/8/8/8/8 w - - 1 -1"] {
        println!("{:?}", bad.parse::<Board>().map(|b| b.to_string()));
    }
}
