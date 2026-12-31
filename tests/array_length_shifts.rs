// An array's length is a whole expression: the `>>` in there closes nothing.
pub const MIB_LOG: usize = 4;
pub const MIB: usize = 1 << MIB_LOG;
#[derive(Clone, Debug)]
pub struct A { x: [u8; MIB >> 1], y: [u8; MIB] }
fn f(n: [u8; MIB >> 2]) -> usize { n.len() }
fn main() { let a = A { x: [1; MIB >> 1], y: [0; MIB] }; println!("{} {:?}", a.x.len(), a); println!("{}", f([0; 4])); let _: [u8; MIB>>2] = [0u8; 4]; let v: Vec<[u8; MIB >> 3]> = vec![[1, 2]]; println!("{:?}", v); }
const _: [bool; (MIB > 3) as usize] = [true];
const _: [u8; if MIB == 16 { 2 } else { 3 }] = [0; 2];
