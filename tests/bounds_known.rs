// Checks that can be left out, next to those that look like it but cannot.
use std::panic::catch_unwind;

fn count_up(limit: u8) -> u32 {
    let (mut i, mut n) = (0u8, 0);
    while i < limit {
        i += 1;
        n += i as u32;
    }
    n
}

fn too_far(limit: u8) -> u8 {
    let mut i = 250u8;
    while i <= limit {
        i += 1; // at 255 this is too much
    }
    i
}

fn twice(limit: u8) -> u8 {
    let mut i = 249u8;
    while i < limit {
        i += 1;
        i += 5;
    }
    i
}

fn inner(n: u8) -> u8 {
    let mut i = 253u8;
    if i < n {
        for _ in 0..3 {
            i += 1; // only the first time is it known to be less
        }
    }
    i
}

fn behind(list: &[i32], n: usize) -> i32 {
    let mut i = 0;
    let mut sum = 0;
    while i < list.len() {
        sum += list[i];
        i += n;
        sum += list[i];
    }
    sum
}

fn others(a: &[i32], b: &[i32]) -> i32 {
    let n = a.len();
    let mut sum = 0;
    for i in 0..n {
        sum += a[i] * b[i];
    }
    sum
}

fn early(i: usize, list: &[u8]) -> usize {
    if i == 0 || i > list.len() {
        return i - 1 + list.len();
    }
    list[i - 1] as usize + i - 1
}

fn lent(mut n: u8) -> u8 {
    if n < 200 {
        let r = &mut n;
        *r += 150;
        n += 100;
    }
    n
}

fn in_a_closure(mut n: u8) -> u8 {
    if n < 254 {
        let mut up = || n += 1;
        up();
        up();
        up();
    }
    n
}

fn negative(x: i32) -> (i32, i32, i32) {
    let y = x % 10;
    (y / 3, y % 3, (y + 20) / 3)
}

fn shifted(x: u8, by: u32) -> (u8, u16, u32) {
    (x << 1, (x as u16) << 8, ((x & 15) as u32) << (by % 40))
}

fn past(table: &[u8; 16], x: u32) -> u8 {
    table[(x & 31) as usize + 3]
}

fn main() {
    std::panic::set_hook(Box::new(|info| println!("line {}", info.location().unwrap().line())));
    println!("{} {}", count_up(255), count_up(3));
    println!("{:?} {:?}", too_far(254), catch_unwind(|| too_far(255)).is_err());
    println!("{:?} {:?}", twice(249), catch_unwind(|| twice(251)).is_err());
    println!("{:?} {:?}", inner(253), catch_unwind(|| inner(254)).is_err());
    println!("{:?}", catch_unwind(|| behind(&[1, 2, 3], 1)).is_err());
    println!("{:?} {:?}", others(&[1, 2], &[3, 4, 5]), catch_unwind(|| others(&[1, 2], &[3])).is_err());
    println!("{} {} {:?}", early(2, &[7, 8, 9]), early(4, &[1]), catch_unwind(|| early(0, &[])).is_err());
    println!("{:?} {:?} {:?}", lent(0), lent(201), catch_unwind(|| lent(50)).is_err());
    println!("{:?} {:?}", in_a_closure(7), catch_unwind(|| in_a_closure(253)).is_err());
    println!("{:?} {:?}", negative(-17), negative(28));
    println!("{:?} {:?}", shifted(200, 4), catch_unwind(|| shifted(3, 35)).is_err());
    let table = [1u8; 16];
    let mask = |x: u32| table[(x & 15) as usize] + table[(x % 16) as usize];
    println!("{} {:?}", mask(77), catch_unwind(|| past(&table, 77)).is_err());
}
