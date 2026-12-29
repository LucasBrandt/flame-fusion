//! Unix-style permissions: set operations, operators, constants and formatting.
use bitflags::bitflags;
use std::fmt;

bitflags! {
    /// Permission bits of a file.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Mode: u16 {
        const OTHER_X = 0o001;
        const OTHER_W = 0o002;
        const OTHER_R = 0o004;
        const GROUP_X = 0o010;
        const GROUP_W = 0o020;
        const GROUP_R = 0o040;
        const OWNER_X = 0o100;
        const OWNER_W = 0o200;
        const OWNER_R = 0o400;

        const OTHER = Self::OTHER_R.bits() | Self::OTHER_W.bits() | Self::OTHER_X.bits();
        const GROUP = Self::GROUP_R.bits() | Self::GROUP_W.bits() | Self::GROUP_X.bits();
        const OWNER = Self::OWNER_R.bits() | Self::OWNER_W.bits() | Self::OWNER_X.bits();
        const EXEC = Self::OTHER_X.bits() | Self::GROUP_X.bits() | Self::OWNER_X.bits();
    }
}

impl Mode {
    const DEFAULT: Mode = Mode::OWNER_R.union(Mode::OWNER_W).union(Mode::GROUP_R).union(Mode::OTHER_R);

    /// Applies one chmod clause like `g+w`, `a-x` or `o=r`.
    fn chmod(self, clause: &str) -> Result<Mode, String> {
        let at = clause.find(['+', '-', '=']).ok_or_else(|| format!("no operator in {clause:?}"))?;
        let (who, rest) = clause.split_at(at);
        let mut mask = Mode::empty();
        for c in who.chars() {
            mask |= match c {
                'u' => Mode::OWNER,
                'g' => Mode::GROUP,
                'o' => Mode::OTHER,
                'a' => Mode::all(),
                _ => return Err(format!("unknown class {c:?}")),
            };
        }
        let mut perms = Mode::empty();
        for c in rest[1..].chars() {
            perms.insert(match c {
                'r' => Mode::OWNER_R | Mode::GROUP_R | Mode::OTHER_R,
                'w' => Mode::OWNER_W | Mode::GROUP_W | Mode::OTHER_W,
                'x' => Mode::EXEC,
                _ => return Err(format!("unknown permission {c:?}")),
            });
        }
        Ok(match &rest[..1] {
            "+" => self | (perms & mask),
            "-" => self - (perms & mask),
            _ => (self - mask) | (perms & mask),
        })
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text: String = (0..9)
            .rev()
            .map(|bit| if self.bits() & (1 << bit) != 0 { ['x', 'w', 'r'][bit % 3] } else { '-' })
            .collect();
        f.pad(&text)
    }
}

fn main() {
    let mode = Mode::DEFAULT;
    println!("{mode} {:o} {mode:?}", mode.bits());
    println!("{:#o} {:b} {:x} {:X}", mode, mode, mode, mode);

    let a = Mode::OWNER | Mode::GROUP_R;
    let b = Mode::GROUP | Mode::OWNER_X;
    println!("a|b {}\na&b {}\na^b {}\na-b {}\n!a  {}", a | b, a & b, a ^ b, a - b, !a);
    println!("named {} {} {} {} {}", a.union(b), a.intersection(b), a.symmetric_difference(b), a.difference(b), a.complement());
    println!("contains={} intersects={} empty={} all={}", a.contains(b), a.intersects(b), (a & Mode::OTHER).is_empty(), Mode::all().is_all());
    println!("ordering {:?} {}", a.cmp(&b), Mode::empty() < Mode::OTHER_X);

    let mut m = Mode::empty();
    m.insert(Mode::EXEC);
    m.toggle(Mode::GROUP);
    m.set(Mode::OTHER_R, true);
    m.set(Mode::OWNER_X, false);
    m.remove(Mode::OTHER_X);
    println!("{m} {m:?}");
    m ^= Mode::all();
    m &= !Mode::OWNER;
    m -= Mode::OTHER_W;
    println!("[{m:>12}] {m:?} {:?}", Mode::empty());

    let mut current = Mode::DEFAULT;
    for clause in ["a+x", "go-rx", "u=rw", "g=", "o+rwx", "ug=x", "z+r", "a+q", "rwx"] {
        match current.chmod(clause) {
            Ok(next) => {
                println!("{clause:<6} {current} -> {next} (changed {:?})", current ^ next);
                current = next;
            }
            Err(e) => println!("{clause:<6} {e}"),
        }
    }
    if current.intersects(Mode::OTHER_W) {
        eprintln!("refusing world-writable file: {current}");
        std::process::exit(77);
    }
}
