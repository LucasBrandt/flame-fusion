// The program looks at addresses, so references are cells: those a pattern binds have to be too.
enum Entry<T> {
    Vacant(usize),
    Occupied(T),
}

struct Slab<T> {
    entries: Vec<Entry<T>>,
}

impl<T> Slab<T> {
    fn get(&self, key: usize) -> Option<&T> {
        match self.entries.get(key) {
            Some(Entry::Occupied(value)) => Some(value),
            _ => None,
        }
    }

    fn free(&self) -> Option<usize> {
        self.entries.iter().find_map(|e| match e {
            Entry::Vacant(next) => Some(*next),
            _ => None,
        })
    }
}

fn is_same<T>(a: &T, b: &T) -> bool {
    a as *const T as usize == b as *const T as usize
}

fn main() {
    let words = Slab { entries: vec![Entry::Occupied("foo"), Entry::Vacant(7), Entry::Occupied("bar")] };
    assert_eq!(words.get(0), Some(&"foo"));
    println!("{:?} {:?} {}", words.get(1), words.free(), words.get(2) == Some(&"bar"));
    let numbers = Slab { entries: vec![Entry::Occupied(5u8), Entry::Occupied(6)] };
    println!("{:?} {}", numbers.get(0), Some(&6) == numbers.get(1));
    let n = 3;
    println!("{}", is_same(&n, &n));
}
