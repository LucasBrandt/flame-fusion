// Loops with raw pointers, as crates write them that search or copy memory.
unsafe fn find(start: *const u8, end: *const u8, what: u8) -> Option<*const u8> {
    let mut p = start;
    unsafe {
        while p < end {
            if *p == what {
                return Some(p);
            }
            p = p.add(1);
        }
    }
    None
}

const LOW: usize = usize::MAX / 255;
const HIGH: usize = LOW * 128;

// A word at a time.
unsafe fn find_word(text: &[u8], what: u8) -> Option<usize> {
    let pattern = LOW * what as usize;
    let start = text.as_ptr();
    let mut i = 0;
    unsafe {
        while i + 8 <= text.len() {
            let x = start.add(i).cast::<usize>().read_unaligned() ^ pattern;
            if x.wrapping_sub(LOW) & !x & HIGH != 0 {
                break;
            }
            i += 8;
        }
        find(start.add(i), start.add(text.len()), what).map(|p| p.offset_from(start) as usize)
    }
}

struct Stack<T> {
    data: *mut T,
    len: usize,
    cap: usize,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { data: std::ptr::NonNull::dangling().as_ptr(), len: 0, cap: 0 }
    }

    fn push(&mut self, value: T) {
        if self.len == self.cap {
            let cap = (self.cap * 2).max(4);
            let mut bigger = std::mem::ManuallyDrop::new(Vec::with_capacity(cap));
            unsafe {
                std::ptr::copy_nonoverlapping(self.data, bigger.as_mut_ptr(), self.len);
                drop(Vec::from_raw_parts(self.data, 0, self.cap));
            }
            (self.data, self.cap) = (bigger.as_mut_ptr(), cap);
        }
        unsafe { self.data.add(self.len).write(value) };
        self.len += 1;
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(unsafe { self.data.add(self.len).read() })
    }
}

impl<T> Drop for Stack<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
        unsafe { drop(Vec::from_raw_parts(self.data, 0, self.cap)) };
    }
}

fn main() {
    let mut text = vec![b'.'; 200_000];
    text.push(b'!');
    let range = text.as_ptr_range();
    let found = unsafe { find(range.start, range.end, b'!') };
    println!("{:?}", found.map(|p| unsafe { p.offset_from(range.start) }));
    println!("{:?}", (0..4).map(|i| unsafe { find_word(&text[i..], b'!') }).collect::<Vec<_>>());
    let mut stack = Stack::new();
    for i in 0..100_000u32 {
        stack.push(i ^ 0x55);
        if i % 3 == 0 {
            stack.pop();
        }
    }
    let mut sum = 0u64;
    while let Some(x) = stack.pop() {
        sum += x as u64;
    }
    println!("{sum}");
    let mut numbers: Vec<i32> = (0..100_000).collect();
    unsafe {
        let (mut a, mut b) = (numbers.as_mut_ptr(), numbers.as_mut_ptr().add(numbers.len() - 1));
        while a < b {
            std::ptr::swap(a, b);
            a = a.add(1);
            b = b.sub(1);
        }
    }
    println!("{} {}", numbers[0], numbers[99_999]);
}
