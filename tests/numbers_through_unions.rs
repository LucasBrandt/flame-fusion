// Numbers that go into a union as one type and come out as another, by way of closures, as in code that does without vector
// instructions. Most of these steps are worked out while compiling (src/melt.rs), and nobody may notice.
#![allow(dead_code)]
use std::cell::Cell;

#[derive(Clone, Copy)]
union Lanes {
    d: [u32; 4],
    q: [u64; 2],
    b: [u8; 16],
    o: [u128; 1],
    w: [u16; 8],
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct V(pub [u32; 4]);

#[derive(Clone, Copy, PartialEq, Debug)]
struct Pair(u64, [u64; 2]);

impl From<V> for Lanes {
    fn from(v: V) -> Lanes {
        Lanes { d: v.0 }
    }
}

fn unpack(s: Lanes) -> V {
    unsafe { V(s.d) }
}

fn each32(v: V, f: impl Fn(u32) -> u32) -> V {
    let s: Lanes = v.into();
    let d = unsafe { s.d };
    unpack(Lanes { d: [f(d[0]), f(d[1]), f(d[2]), f(d[3])] })
}

fn both32(a: V, b: V, f: impl Fn(u32, u32) -> u32) -> V {
    let (a, b): (Lanes, Lanes) = (a.into(), b.into());
    let (x, y) = unsafe { (a.d, b.d) };
    unpack(Lanes { d: [f(x[0], y[0]), f(x[1], y[1]), f(x[2], y[2]), f(x[3], y[3])] })
}

fn both64(a: V, b: V, f: impl Fn(u64, u64) -> u64) -> V {
    let a: Lanes = a.into();
    let b: Lanes = b.into();
    let x = unsafe { a.q };
    let y = unsafe { b.q };
    let q = Lanes { q: [f(x[0], y[0]), f(x[1], y[1])] };
    unpack(q)
}

fn wide(a: V, f: impl Fn(u128) -> u128) -> V {
    let a: Lanes = a.into();
    let q = unsafe { a.q };
    let o = f(q[0] as u128 | (q[1] as u128) << 64);
    unpack(Lanes { q: [o as u64, (o >> 64) as u64] })
}

fn bytes(a: V, f: impl Fn(u8) -> u8) -> V {
    let a: Lanes = a.into();
    let b = unsafe { a.b };
    unpack(Lanes { b: [f(b[0]), b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], f(b[15])] })
}

fn halves(a: V) -> V {
    let a: Lanes = a.into();
    let w = unsafe { a.w };
    unpack(Lanes { w: [w[7], w[6], w[5], w[4], w[3], w[2], w[1], w[0]] })
}

fn one(a: V) -> V {
    let a: Lanes = a.into();
    let o = unsafe { a.o };
    unpack(Lanes { o: [o[0]] })
}

impl V {
    fn xor(self, o: V) -> V {
        both64(self, o, |x, y| x ^ y)
    }
    fn xor128(self, o: V) -> V {
        let o: Lanes = o.into();
        let q = unsafe { o.q };
        wide(self, |x| x ^ (q[0] as u128 | (q[1] as u128) << 64))
    }
    fn add(self, o: V) -> V {
        both32(self, o, |x, y| x.wrapping_add(y))
    }
    fn mask(self, o: V) -> V {
        both64(self, o, |x, y| x & y | 0xff)
    }
    fn swap(self) -> V {
        wide(self, |x| (x << 64) | (x >> 64))
    }
    fn swap_words(self) -> V {
        wide(self, |x| x.rotate_left(32))
    }
    fn odd_turn(self) -> V {
        wide(self, |x| x.rotate_right(13))
    }
    fn halfway(self) -> V {
        wide(self, |x| x >> 40)
    }
    fn left(self) -> V {
        wide(self, |x| x << 7)
    }
    fn far(self) -> V {
        wide(self, |x| x >> 96 | 5 << 70)
    }
    fn turn(self) -> V {
        each32(self, |x| x.rotate_right(7))
    }
    fn full(self) -> V {
        each32(self, |x| x.rotate_left(32))
    }
    fn mixed(self) -> V {
        each32(self, |x| (x ^ x >> 3) & 0x00ff_ff00 | x & 1)
    }
    fn twice(self) -> V {
        each32(self, |x| {
            let y = x.wrapping_add(17);
            y ^ (y << 5)
        })
    }
    fn times(self) -> V {
        each32(self, |x| x.wrapping_mul(0x9e37_79b9))
    }
    fn flags(self) -> V {
        each32(self, |x| if x > 100 { x - 100 } else { x })
    }
    fn nothing(self) -> V {
        each32(self, |x| x & 0)
    }
}

fn plus(a: V, b: V) -> V {
    both32(a, b, |x, y| x + y)
}

fn main() {
    let list = [V([1, 2, 3, 4]), V([0xffff_ffff, 0x8000_0001, 0, 0xdead_beef]), V([0x0123_4567, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210])];
    for a in list {
        for f in [V::swap, V::swap_words, V::odd_turn, V::halfway, V::left, V::far, V::turn, V::full, V::mixed, V::twice, V::times, V::flags, V::nothing] {
            print!("{:x?} ", f(a).0);
        }
        println!();
        println!("{:x?} {:x?} {:x?}", bytes(a, |x| x.wrapping_add(3)).0, halves(a).0, one(a).0);
        for b in list {
            println!("{:x?} {:x?} {:x?} {:x?}", a.xor(b).0, a.xor128(b).0, a.add(b).0, a.mask(b).0);
        }
    }

    // What changes afterwards does not change what was made from it.
    let mut a = list[2];
    let b = a.swap();
    a.0[0] = 7;
    let mut c = a.xor(b);
    c.0[3] = c.0[3].wrapping_add(1);
    println!("{:?} {:?} {:?}", a, b, c);
    a = a.swap().turn().xor(a);
    println!("{:?}", a);

    // A closure that counts is called as often as ever, and one that looks at something else sees it.
    let calls = Cell::new(0);
    let d = each32(a, |x| {
        calls.set(calls.get() + 1);
        x ^ calls.get()
    });
    println!("{:?} {}", d, calls.get());
    let key = 0x0f0f_0f0f;
    println!("{:?}", each32(a, |x| x ^ key));

    let p = Pair(5, [6, 7]);
    println!("{:?}", p);
    println!("{:?}", plus(list[0], list[0]));
    println!("{:?}", std::panic::catch_unwind(|| plus(list[1], list[0])).is_err());
}
