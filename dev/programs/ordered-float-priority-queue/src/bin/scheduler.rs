//! Tasks by priority, and floats that can be sorted and hashed.
use ordered_float::{Float, NotNan, OrderedFloat};
use priority_queue::{DoublePriorityQueue, PriorityQueue};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Task(String);

fn nearest(points: &[(f64, f64)], k: usize) -> Vec<(f64, f64)> {
    let mut heap = BinaryHeap::new();
    for (i, (x, y)) in points.iter().enumerate() {
        heap.push((OrderedFloat(x.hypot(*y)), i));
        if heap.len() > k {
            heap.pop();
        }
    }
    heap.into_sorted_vec().into_iter().map(|(_, i)| points[i]).collect()
}

fn main() {
    let mut pq = PriorityQueue::new();
    for (name, p) in [("mail", 2), ("backup", 1), ("deploy", 9), ("lint", 4)] {
        pq.push(Task(name.into()), Reverse(p));
    }
    println!("{:?} {:?}", pq.peek(), pq.len());
    println!("{:?}", pq.change_priority(&Task("deploy".into()), Reverse(0)));
    pq.change_priority_by(&Task("lint".into()), |p| p.0 += 10);
    println!("{:?}", pq.push_increase(Task("mail".into()), Reverse(5)));
    while let Some((Task(name), Reverse(p))) = pq.pop() {
        print!("{name}:{p} ");
    }
    println!();
    let mut both: DoublePriorityQueue<&str, i32> = [("a", 5), ("b", 1), ("c", 8)].into_iter().collect();
    println!("{:?} {:?} {:?}", both.pop_min(), both.pop_max(), both.into_sorted_iter().next());

    println!("{:?}", nearest(&[(3.0, 4.0), (1.0, 1.0), (0.0, -2.0), (9.0, 9.0)], 2));
    let mut v = vec![OrderedFloat(2.5), OrderedFloat(f64::NAN), OrderedFloat(-1.0), OrderedFloat(0.0)];
    v.sort();
    println!("{v:?} {}", v[0] + 1.0);
    let set: HashSet<OrderedFloat<f32>> = [0.0, -0.0, f32::NAN, f32::NAN, 1.0].map(OrderedFloat).into_iter().collect();
    println!("{}", set.len());
    let n = NotNan::new(1.5).unwrap();
    println!("{} {:?} {}", n * 2.0, NotNan::new(f64::NAN), n.max(NotNan::new(0.5).unwrap()));
    let by: BTreeMap<NotNan<f64>, char> = [(3.0, 'c'), (1.0, 'a')].into_iter().map(|(f, c)| (NotNan::new(f).unwrap(), c)).collect();
    println!("{by:?} {}", OrderedFloat(4.0).sqrt());
    println!("{}", OrderedFloat(f64::infinity()).is_infinite());
}
