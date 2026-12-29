use std::cmp::{max, min, Ordering};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};
use std::fmt;
use std::ops::{Bound, Range, RangeInclusive, Sub};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Time(u16);
impl Time {
    const fn at(h: u16, m: u16) -> Time { assert!(h < 24 && m < 60); Time(h * 60 + m) }
}
impl fmt::Debug for Time { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60) } }
impl Sub for Time { type Output = Duration; fn sub(self, o: Time) -> Duration { Duration::from_secs(60 * u64::from(self.0.saturating_sub(o.0))) } }
impl std::str::FromStr for Time {
    type Err = Box<dyn std::error::Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [h, m] = s.splitn(2, ':').map(|p| p.parse::<u16>()).collect::<Result<Vec<_>, _>>()?.try_into().map_err(|v: Vec<u16>| format!("{} parts in {s}", v.len()))?;
        if h >= 24 || m >= 60 { return Err(format!("no such time {s}").into()); }
        Ok(Time::at(h, m))
    }
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
struct Busy { spans: BTreeMap<Time2, Time2> }
type Time2 = u16;
impl Busy {
    fn add(&mut self, r: Range<u16>) {
        let (mut lo, mut hi) = (r.start, r.end);
        if lo >= hi { return; }
        let touching: Vec<u16> = self.spans.range(..=hi).rev().take_while(|(_, e)| **e >= lo).map(|(s, _)| *s).collect();
        for s in touching {
            let e = self.spans.remove(&s).unwrap();
            lo = min(lo, s);
            hi = max(hi, e);
        }
        self.spans.insert(lo, hi);
    }
    fn remove(&mut self, r: Range<u16>) {
        let hit: Vec<(u16, u16)> = self.spans.range((Bound::Unbounded, Bound::Excluded(r.end))).filter(|(_, e)| **e > r.start).map(|(a, b)| (*a, *b)).collect();
        for (s, e) in hit {
            self.spans.remove(&s);
            if s < r.start { self.spans.insert(s, r.start); }
            if e > r.end { self.spans.insert(r.end, e); }
        }
    }
    fn contains(&self, t: u16) -> bool { self.spans.range(..=t).next_back().is_some_and(|(_, e)| *e > t) }
    fn gaps(&self, within: RangeInclusive<u16>) -> Vec<Range<u16>> {
        let (start, end) = within.into_inner();
        let mut at = start;
        let mut out = Vec::new();
        for (&s, &e) in &self.spans {
            if s > at && at < end { out.push(at..s.min(end)); }
            at = at.max(e);
        }
        if at < end { out.push(at..end); }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Meeting { from: Time, to: Time, who: BTreeSet<&'static str>, title: String }
impl Ord for Meeting { fn cmp(&self, o: &Self) -> Ordering { o.to.cmp(&self.to).then_with(|| o.title.cmp(&self.title)) } }
impl PartialOrd for Meeting { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

fn rooms(meetings: &[Meeting]) -> HashMap<&str, usize> {
    let mut order: Vec<&Meeting> = meetings.iter().collect();
    order.sort_by_key(|m| (m.from, m.to));
    let mut running: BinaryHeap<(std::cmp::Reverse<Time>, usize)> = BinaryHeap::new();
    let mut free = BTreeSet::new();
    let mut out = HashMap::new();
    let mut next = 1;
    for m in order {
        while let Some(&(std::cmp::Reverse(end), room)) = running.peek() {
            if end > m.from { break; }
            running.pop();
            free.insert(room);
        }
        let room = free.pop_first().unwrap_or_else(|| { next += 1; next - 1 });
        running.push((std::cmp::Reverse(m.to), room));
        out.insert(m.title.as_str(), room);
    }
    out
}
fn conflicts<'m>(meetings: &'m [Meeting]) -> impl Iterator<Item = (&'m str, &'m str, Vec<&'static str>)> + 'm {
    meetings.iter().enumerate().flat_map(move |(i, a)| meetings[i + 1..].iter().filter_map(move |b| {
        let both: Vec<_> = a.who.intersection(&b.who).copied().collect();
        (a.from < b.to && b.from < a.to && !both.is_empty()).then(|| (&a.title[..], &*b.title, both))
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = "standup 9:00 9:15 ann,bob,cy\nreview 9:10 10:30 bob,di\nlunch 12:00 13:00 ann,di\nplanning 10:30 12:15 cy,di\n1:1 12:30 12:45 ann,eve\nretro 15:00 16:00 ann,bob,cy,di,eve";
    let meetings = text.lines().map(|l| {
        let mut w = l.split(' ');
        let mut next = move || w.next().ok_or_else(|| format!("short line {l:?}"));
        Ok(Meeting { title: next()?.to_string(), from: next()?.parse()?, to: next()?.parse()?, who: next()?.split(',').collect() })
    }).collect::<Result<Vec<Meeting>, Box<dyn std::error::Error>>>()?;
    for c in conflicts(&meetings) { println!("{c:?}"); }
    let mut r: Vec<_> = rooms(&meetings).into_iter().collect();
    r.sort();
    println!("{r:?}");
    let mut busy: BTreeMap<&str, Busy> = BTreeMap::new();
    for m in &meetings { for w in &m.who { busy.entry(w).or_default().add(m.from.0..m.to.0); } }
    for (w, b) in &busy { println!("{w:<4}{:?}", b.gaps(540..=960).into_iter().filter(|g| g.len() >= 60).map(|g| (Time(g.start), Time(g.end))).collect::<Vec<_>>()); }
    let mut all = busy.values().fold(Busy::default(), |mut all, b| { b.spans.iter().for_each(|(s, e)| all.add(*s..*e)); all });
    println!("{:?} {} {}", all.spans, all.contains(555), all.contains(840));
    all.remove(600..640);
    println!("{:?}", all.spans.iter().map(|(a, b)| (Time(*a), Time(*b))).collect::<Vec<_>>());
    let heap: BinaryHeap<Meeting> = meetings.iter().cloned().collect();
    println!("{:?}", heap.into_sorted_vec().iter().rev().map(|m| &m.title).collect::<Vec<_>>());
    let total: Duration = meetings.iter().map(|m| m.to - m.from).sum();
    println!("{total:?} {:?} {:.2}h", total / 6, total.as_secs_f64() / 3600.0);
    for bad in ["25:00", "7", "7:x", "1:2:3", ""] { println!("{bad:?} {}", bad.parse::<Time>().unwrap_err()); }
    Ok(())
}
