// Loops and blocks inside others with the same label, and where each label is in scope.

fn main() {
    'a: for outer in 0..5 {
        'a: for inner in { break 'a; 0..1 } {
            println!("{}", inner);
        }
        println!("{}", outer);
    }
    'a: for outer in 0..3 {
        'a: while { if outer == 1 { break 'a; } false } {}
        println!("w {}", outer);
    }
    'b: loop {
        println!("once");
        'b: for x in (if true { break 'b } else { vec![1] }) { println!("{x}"); }
        println!("never");
    }
    'c: for outer in 0..3 {
        'c: for inner in { if outer == 1 { continue 'c; } 0..2 } { println!("{outer} {inner}"); if inner == 0 { continue 'c } break 'c; }
        println!("after {outer}");
    }
}
