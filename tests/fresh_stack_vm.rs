// exit: 9
//! Assembler and virtual machine; the instruction set is declared by one macro.

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufWriter, Write};

macro_rules! instructions {
    ($( $(#[$doc:meta])* $code:literal $name:ident $mnemonic:literal $operand:tt $pops:literal -> $pushes:literal; )*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        enum Op { $( $(#[$doc])* $name = $code ),* }

        impl Op {
            const TABLE: &'static [(Op, &'static str, bool, usize, usize)] =
                &[$( (Op::$name, $mnemonic, instructions!(@operand $operand), $pops, $pushes) ),*];

            fn decode(byte: u8) -> Option<Op> {
                match byte {
                    $( $code => Some(Op::$name), )*
                    _ => None,
                }
            }

            fn info(self) -> &'static (Op, &'static str, bool, usize, usize) {
                Self::TABLE.iter().find(|row| row.0 == self).unwrap()
            }
        }
    };
    (@operand _) => { false };
    (@operand i32) => { true };
}

instructions! {
    /// Stops the machine.
    0x00 Halt "halt" _ 0 -> 0;
    0x01 Push "push" i32 0 -> 1;
    0x02 Pop "pop" _ 1 -> 0;
    0x03 Dup "dup" _ 1 -> 2;
    0x04 Swap "swap" _ 2 -> 2;
    0x05 Over "over" _ 2 -> 3;
    0x10 Add "add" _ 2 -> 1;
    0x11 Sub "sub" _ 2 -> 1;
    0x12 Mul "mul" _ 2 -> 1;
    0x13 Div "div" _ 2 -> 1;
    0x14 Mod "mod" _ 2 -> 1;
    0x18 Lt "lt" _ 2 -> 1;
    0x19 Eq "eq" _ 2 -> 1;
    0x1a Not "not" _ 1 -> 1;
    /// Unconditional jump.
    0x20 Jmp "jmp" i32 0 -> 0;
    0x21 Jz "jz" i32 1 -> 0;
    0x22 Call "call" i32 0 -> 0;
    0x23 Ret "ret" _ 0 -> 0;
    0x30 Load "load" i32 0 -> 1;
    0x31 Store "store" i32 1 -> 0;
    0x40 Print "print" _ 1 -> 0;
    0x41 Putc "putc" _ 1 -> 0;
}

#[derive(Debug, PartialEq)]
enum Trap {
    StackUnderflow(Op),
    StackOverflow,
    DivideByZero,
    Overflow { op: Op, lhs: i32, rhs: i32 },
    BadOpcode(u8),
    BadAddress(i32),
    OutOfFuel,
}

#[derive(Debug)]
struct Fault {
    pc: usize,
    trap: Trap,
    stack: Vec<i32>,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {:04x}: ", self.pc)?;
        match &self.trap {
            Trap::StackUnderflow(op) => write!(f, "stack underflow in {}", op.info().1),
            Trap::Overflow { op, lhs, rhs } => write!(f, "{lhs} {} {rhs} overflows", op.info().1),
            other => write!(f, "{other:?}"),
        }?;
        if !self.stack.is_empty() {
            write!(f, " with stack {:?}", self.stack)?;
        }
        Ok(())
    }
}

fn assemble(src: &str) -> Result<Vec<u8>, String> {
    let mnemonics: HashMap<&str, Op> = Op::TABLE.iter().map(|&(op, name, ..)| (name, op)).collect();
    let mut labels: HashMap<&str, i32> = HashMap::new();
    let mut fixups: Vec<(usize, &str, usize)> = vec![];
    let mut code: Vec<u8> = vec![];
    for (no, line) in src.lines().enumerate() {
        let no = no + 1;
        let mut rest = line.split_once(';').map_or(line, |(code, _)| code).trim();
        if let Some((label, after)) = rest.split_once(':') {
            if labels.insert(label.trim(), code.len() as i32).is_some() {
                return Err(format!("line {no}: label {label} defined twice"));
            }
            rest = after.trim_start();
        }
        let mut words = rest.split_ascii_whitespace();
        let Some(name) = words.next() else { continue };
        let op = *mnemonics.get(name).ok_or_else(|| format!("line {no}: unknown instruction {name:?}"))?;
        code.push(op as u8);
        match (op.info().2, words.next()) {
            (true, Some(arg)) => {
                let value = if let Some(c) = arg.strip_prefix('\'').and_then(|a| a.chars().next()) {
                    c as i32
                } else if let Ok(v) = arg.parse() {
                    v
                } else {
                    fixups.push((code.len(), arg, no));
                    0
                };
                code.extend_from_slice(&value.to_le_bytes());
            }
            (true, None) => return Err(format!("line {no}: {name} needs an operand")),
            (false, Some(extra)) => return Err(format!("line {no}: unexpected {extra:?} after {name}")),
            (false, None) => {}
        }
    }
    for (at, label, no) in fixups {
        let target = labels.get(label).ok_or(format!("line {no}: undefined label {label}"))?;
        code[at..at + 4].copy_from_slice(&target.to_le_bytes());
    }
    Ok(code)
}

fn disassemble(code: &[u8], out: &mut impl Write) -> io::Result<()> {
    let mut pc = 0;
    while pc < code.len() {
        write!(out, "{pc:04x}  ")?;
        match Op::decode(code[pc]) {
            None => {
                writeln!(out, "??? {:#04x}", code[pc])?;
                pc += 1;
            }
            Some(op) => {
                let (_, name, has_arg, pops, pushes) = op.info();
                if *has_arg {
                    let arg = i32::from_le_bytes(code[pc + 1..pc + 5].try_into().unwrap());
                    write!(out, "{name:<6}{arg:<8}")?;
                    pc += 5;
                } else {
                    write!(out, "{name:<14}")?;
                    pc += 1;
                }
                writeln!(out, "; {pops} -> {pushes}")?;
            }
        }
    }
    Ok(())
}

struct Vm<'c, W> {
    code: &'c [u8],
    stack: Vec<i32>,
    calls: Vec<usize>,
    globals: [i32; 16],
    pc: usize,
    fuel: u64,
    out: W,
}

impl<'c, W: Write> Vm<'c, W> {
    const MAX_STACK: usize = 64;

    fn new(code: &'c [u8], fuel: u64, out: W) -> Self {
        Vm { code, stack: Vec::new(), calls: vec![], globals: [0; 16], pc: 0, fuel, out }
    }

    fn run(mut self) -> Result<(Vec<i32>, u64), Fault> {
        let start = self.fuel;
        loop {
            let pc = self.pc;
            match self.step() {
                Ok(true) => {}
                Ok(false) => return Ok((self.stack, start - self.fuel)),
                Err(trap) => return Err(Fault { pc, trap, stack: self.stack }),
            }
        }
    }

    fn step(&mut self) -> Result<bool, Trap> {
        self.fuel = self.fuel.checked_sub(1).ok_or(Trap::OutOfFuel)?;
        let byte = *self.code.get(self.pc).ok_or(Trap::BadAddress(self.pc as i32))?;
        let op = Op::decode(byte).ok_or(Trap::BadOpcode(byte))?;
        let &(_, _, has_arg, pops, pushes) = op.info();
        if self.stack.len() < pops {
            return Err(Trap::StackUnderflow(op));
        }
        if self.stack.len() - pops + pushes > Self::MAX_STACK {
            return Err(Trap::StackOverflow);
        }
        let arg = if has_arg {
            let bytes = self.code.get(self.pc + 1..self.pc + 5).ok_or(Trap::BadAddress(self.pc as i32 + 1))?;
            i32::from_le_bytes(bytes.try_into().unwrap())
        } else {
            0
        };
        self.pc += if has_arg { 5 } else { 1 };
        let mut args = [0i32; 2];
        for slot in args[..pops].iter_mut().rev() {
            *slot = self.stack.pop().unwrap();
        }
        let [a, b] = args;
        let arith = |r: Option<i32>| r.ok_or(Trap::Overflow { op, lhs: a, rhs: b });
        match op {
            Op::Halt => return Ok(false),
            Op::Push => self.stack.push(arg),
            Op::Pop => {}
            Op::Dup => self.stack.extend([a, a]),
            Op::Swap => self.stack.extend([b, a]),
            Op::Over => self.stack.extend([a, b, a]),
            Op::Add => self.stack.push(arith(a.checked_add(b))?),
            Op::Sub => self.stack.push(arith(a.checked_sub(b))?),
            Op::Mul => self.stack.push(arith(a.checked_mul(b))?),
            Op::Div | Op::Mod if b == 0 => return Err(Trap::DivideByZero),
            Op::Div => self.stack.push(arith(a.checked_div(b))?),
            Op::Mod => self.stack.push(arith(a.checked_rem(b))?),
            Op::Lt => self.stack.push((a < b) as i32),
            Op::Eq => self.stack.push((a == b).into()),
            Op::Not => self.stack.push(i32::from(a == 0)),
            Op::Jmp => self.pc = arg as usize,
            Op::Jz => {
                if a == 0 {
                    self.pc = arg as usize
                }
            }
            Op::Call => {
                self.calls.push(self.pc);
                self.pc = arg as usize;
            }
            Op::Ret => match self.calls.pop() {
                Some(back) => self.pc = back,
                None => return Ok(false),
            },
            Op::Load => {
                let v = usize::try_from(arg).ok().and_then(|i| self.globals.get(i));
                self.stack.push(*v.ok_or(Trap::BadAddress(arg))?);
            }
            Op::Store => *self.globals.get_mut(arg as usize).ok_or(Trap::BadAddress(arg))? = a,
            Op::Print => writeln!(self.out, "{a}").unwrap(),
            Op::Putc => write!(self.out, "{}", char::from_u32(a as u32).unwrap_or('\u{fffd}')).unwrap(),
        }
        Ok(true)
    }
}

const PRIMES: &str = "
        push 2          ; candidate
        store 0
next:   load 0
        push 40
        lt
        jz done
        push 2
        store 1
trial:  load 1
        dup
        mul
        load 0
        swap
        lt              ; n < d*d ?
        not
        jz prime
        load 0
        load 1
        mod
        jz advance
        load 1
        push 1
        add
        store 1
        jmp trial
prime:  load 0
        print
advance: load 0
        push 1
        add
        store 0
        jmp next
done:   halt
";

const FACT: &str = "
        push 10
        call fact
        print
        push 13
        call fact
        print
        halt
fact:   dup
        jz base
        dup
        push -1
        add
        call fact
        mul
        ret
base:   pop
        push 1
        ret
";

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let code = assemble(FACT).unwrap();
    disassemble(&code, &mut out)?;

    let programs = [
        ("primes", PRIMES),
        ("factorial", FACT),
        ("text", "push 'H\nputc\npush 'i\nputc\npush 9731\nputc\npush -1\nputc\npush 10\nputc\npush 7\ndup\nhalt"),
        ("underflow", "push 1\nadd"),
        ("divide", "push 5\npush 0\ndiv"),
        ("min / -1", "push -2147483648\npush -1\ndiv"),
        ("runaway", "l: push 1\njmp l"),
        ("loop", "l: jmp l"),
        ("bad address", "push 3\nload 99"),
        ("falls off", "push 1"),
        ("wild jump", "jmp -4"),
        ("syntax 1", "push 1\nfrobnicate"),
        ("syntax 2", "jmp nowhere"),
        ("syntax 3", "a: a: halt"),
        ("syntax 4", "x: halt\nx: halt"),
        ("syntax 5", "\n\npush"),
        ("syntax 6", "add 4"),
    ];
    let mut failed = 0;
    for (name, src) in programs {
        writeln!(out, "-- {name}")?;
        let code = match assemble(src) {
            Ok(code) => code,
            Err(e) => {
                writeln!(out, "{e}")?;
                continue;
            }
        };
        match Vm::new(&code, 5_000, &mut out).run() {
            Ok((stack, used)) => writeln!(out, "ok after {used} steps, stack {stack:?}")?,
            Err(fault) => {
                failed += 1;
                writeln!(out, "{:.90}", fault.to_string())?
            }
        }
    }
    let junk = [0x01, 1, 0, 0, 0, 0x77, 0x01, 2];
    let fault = Vm::new(&junk, 10, io::sink()).run().unwrap_err();
    writeln!(out, "{fault} / {:?}", fault.trap)?;
    out.flush()?;
    drop(out);
    std::process::exit(failed)
}
