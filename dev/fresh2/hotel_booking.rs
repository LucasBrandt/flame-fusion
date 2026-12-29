//! Room bookings: overlapping stays, pricing rules, waiting list. Laid out in modules, with unit tests.

mod dates {
    use std::fmt;

    /// Day number inside one season; the hotel is closed in winter.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Day(pub u16);

    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Stay {
        from: Day,
        to: Day,
    }

    impl Stay {
        /// `to` is the day of departure.
        pub fn new(from: u16, to: u16) -> Option<Stay> {
            if from < to { Some(Stay { from: Day(from), to: Day(to) }) } else { None }
        }
        pub fn nights(&self) -> impl DoubleEndedIterator<Item = Day> + ExactSizeIterator + use<> {
            (self.from.0..self.to.0).map(Day)
        }
        pub fn overlaps(&self, other: &Stay) -> bool {
            self.from < other.to && other.from < self.to
        }
        pub fn from(&self) -> Day {
            self.from
        }
        pub fn to(&self) -> Day {
            self.to
        }
    }

    impl fmt::Debug for Stay {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}..{}", self.from.0, self.to.0)
        }
    }

    impl Day {
        pub fn is_weekend(self) -> bool {
            matches!(self.0 % 7, 5 | 6)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn touching_stays_do_not_overlap() {
            let a = Stay::new(1, 4).unwrap();
            assert!(!a.overlaps(&Stay::new(4, 5).unwrap()));
            assert!(a.overlaps(&Stay::new(3, 5).unwrap()));
            assert!(a.overlaps(&a));
        }

        #[test]
        fn empty_stays_are_refused() {
            assert_eq!(Stay::new(4, 4), None);
            assert!(Stay::new(5, 4).is_none());
        }
    }
}

mod pricing {
    use super::dates::Stay;
    use super::rooms::{Class, Room};

    pub trait Rule {
        fn name(&self) -> String;
        /// Change to the running total in cents.
        fn adjust(&self, room: &Room, stay: &Stay, guests: u8, subtotal: i64) -> i64;
    }

    pub struct Weekend(pub i64);
    pub struct LongStay {
        pub nights: usize,
        pub percent: i64,
    }
    pub struct ExtraGuest;

    impl Rule for Weekend {
        fn name(&self) -> String {
            "weekend".into()
        }
        fn adjust(&self, _: &Room, stay: &Stay, _: u8, _: i64) -> i64 {
            stay.nights().filter(|d| d.is_weekend()).count() as i64 * self.0
        }
    }
    impl Rule for LongStay {
        fn name(&self) -> String {
            format!("{}+ nights -{}%", self.nights, self.percent)
        }
        fn adjust(&self, _: &Room, stay: &Stay, _: u8, subtotal: i64) -> i64 {
            if stay.nights().len() >= self.nights { -(subtotal * self.percent / 100) } else { 0 }
        }
    }
    impl Rule for ExtraGuest {
        fn name(&self) -> String {
            String::from("extra guests")
        }
        fn adjust(&self, room: &Room, stay: &Stay, guests: u8, _: i64) -> i64 {
            let included = match room.class {
                Class::Single => 1,
                Class::Double | Class::Suite { .. } => 2,
            };
            i64::from(guests.saturating_sub(included)) * 1500 * stay.nights().len() as i64
        }
    }
    /// Closures are rules too.
    impl<F: Fn(&Room, &Stay) -> i64> Rule for (&'static str, F) {
        fn name(&self) -> String {
            self.0.to_string()
        }
        fn adjust(&self, room: &Room, stay: &Stay, _: u8, _: i64) -> i64 {
            (self.1)(room, stay)
        }
    }

    pub struct Quote {
        pub lines: Vec<(String, i64)>,
    }

    impl Quote {
        pub fn total(&self) -> i64 {
            self.lines.iter().map(|&(_, c)| c).sum()
        }
    }

    pub fn quote(rules: &[Box<dyn Rule>], room: &Room, stay: &Stay, guests: u8) -> Quote {
        let base = room.class.rate() * stay.nights().len() as i64;
        let mut lines = vec![("room".to_string(), base)];
        let mut subtotal = base;
        for r in rules {
            let change = r.adjust(room, stay, guests, subtotal);
            if change != 0 {
                subtotal += change;
                lines.push((r.name(), change));
            }
        }
        Quote { lines }
    }
}

mod rooms {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Class {
        Single,
        Double,
        Suite { bedrooms: u8 },
    }

    impl Class {
        pub const fn rate(self) -> i64 {
            match self {
                Class::Single => 60_00,
                Class::Double => 95_00,
                Class::Suite { bedrooms } => 120_00 + 45_00 * bedrooms as i64,
            }
        }
        pub fn capacity(self) -> u8 {
            match self {
                Class::Single => 1,
                Class::Double => 3,
                Class::Suite { bedrooms: b } => 2 * b + 1,
            }
        }
    }

    #[derive(Debug, Clone)]
    pub struct Room {
        pub number: u16,
        pub class: Class,
    }
}

mod hotel {
    use super::dates::{Day, Stay};
    use super::pricing::{quote, Quote, Rule};
    use super::rooms::{Class, Room};
    use std::collections::{BTreeMap, BTreeSet, VecDeque};
    use std::fmt;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct BookingId(u32);

    #[derive(Debug, Clone)]
    pub struct Request {
        pub guest: String,
        pub guests: u8,
        pub stay: Stay,
        pub class: Option<Class>,
    }

    #[derive(Debug)]
    pub struct Booking {
        pub room: u16,
        pub request: Request,
        pub price: i64,
    }

    #[derive(Debug, PartialEq)]
    pub enum Refusal {
        Full { alternatives: Vec<Stay> },
        PartyTooBig { largest: u8 },
        Closed(Day),
    }

    impl fmt::Display for Refusal {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Refusal::Full { alternatives } if alternatives.is_empty() => f.write_str("fully booked"),
                Refusal::Full { alternatives } => write!(f, "fully booked, try {alternatives:?}"),
                Refusal::PartyTooBig { largest } => write!(f, "no room for more than {largest}"),
                Refusal::Closed(Day(d)) => write!(f, "closed on day {d}"),
            }
        }
    }

    pub struct Hotel {
        rooms: Vec<Room>,
        rules: Vec<Box<dyn Rule>>,
        bookings: BTreeMap<BookingId, Booking>,
        waiting: VecDeque<Request>,
        season: std::ops::Range<u16>,
        next: u32,
    }

    impl Hotel {
        pub fn new(rooms: impl IntoIterator<Item = (u16, Class)>, season: std::ops::Range<u16>) -> Self {
            let mut rooms: Vec<Room> = rooms.into_iter().map(|(number, class)| Room { number, class }).collect();
            rooms.sort_by_key(|r| (r.class.rate(), r.number));
            Hotel { rooms, rules: vec![], bookings: BTreeMap::new(), waiting: VecDeque::new(), season, next: 1 }
        }
        pub fn rule(mut self, r: impl Rule + 'static) -> Self {
            self.rules.push(Box::new(r));
            self
        }

        fn fitting<'a>(&'a self, req: &'a Request) -> impl Iterator<Item = &'a Room> + 'a {
            self.rooms.iter().filter(move |r| r.class.capacity() >= req.guests && req.class.is_none_or(|c| c == r.class))
        }
        fn free(&self, room: &Room, stay: &Stay) -> bool {
            self.bookings.values().filter(|b| b.room == room.number).all(|b| !b.request.stay.overlaps(stay))
        }

        pub fn book(&mut self, req: Request) -> Result<(BookingId, Quote), Refusal> {
            if let Some(d) = req.stay.nights().find(|d| !self.season.contains(&d.0)) {
                return Err(Refusal::Closed(d));
            }
            if self.fitting(&req).next().is_none() {
                let largest = self.rooms.iter().map(|r| r.class.capacity()).max().unwrap_or_default();
                return Err(Refusal::PartyTooBig { largest });
            }
            let Some(room) = self.fitting(&req).find(|r| self.free(r, &req.stay)).cloned() else {
                let n = req.stay.nights().len() as u16;
                let first = req.stay.from().0;
                let alternatives = (1..=5u16)
                    .flat_map(|k| [first.checked_sub(k), first.checked_add(k)])
                    .flatten()
                    .filter_map(|f| Stay::new(f, f + n))
                    .filter(|s| self.season.contains(&s.from().0) && s.to().0 <= self.season.end)
                    .filter(|s| self.fitting(&req).any(|r| self.free(r, s)))
                    .take(2)
                    .collect();
                return Err(Refusal::Full { alternatives });
            };
            let q = quote(&self.rules, &room, &req.stay, req.guests);
            let id = BookingId(self.next);
            self.next += 1;
            self.bookings.insert(id, Booking { room: room.number, request: req, price: q.total() });
            Ok((id, q))
        }

        pub fn wait(&mut self, req: Request) {
            self.waiting.push_back(req);
        }

        pub fn cancel(&mut self, id: BookingId) -> Option<(Booking, Vec<BookingId>)> {
            let gone = self.bookings.remove(&id)?;
            let mut promoted = vec![];
            for _ in 0..self.waiting.len() {
                let r = self.waiting.pop_front()?;
                match self.book(r.clone()) {
                    Ok((id, _)) => promoted.push(id),
                    Err(_) => self.waiting.push_back(r),
                }
            }
            Some((gone, promoted))
        }

        pub fn plan(&self, days: std::ops::RangeInclusive<u16>) -> String {
            let numbers: BTreeSet<u16> = self.rooms.iter().map(|r| r.number).collect();
            let mut out = String::new();
            for n in numbers {
                out.push_str(&format!("{n:>4} "));
                for d in days.clone() {
                    let who = self.bookings.values().find(|b| b.room == n && b.request.stay.nights().any(|x| x == Day(d)));
                    out.push(who.and_then(|b| b.request.guest.chars().next()).unwrap_or('.'));
                }
                out.push('\n');
            }
            out
        }

        pub fn revenue(&self) -> i64 {
            self.bookings.values().map(|b| b.price).sum()
        }
        pub fn waiting(&self) -> usize {
            self.waiting.len()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn small() -> Hotel {
            Hotel::new([(2, Class::Double), (1, Class::Single)], 0..30)
        }
        fn req(guests: u8, from: u16, to: u16) -> Request {
            Request { guest: "T".into(), guests, stay: Stay::new(from, to).unwrap(), class: None }
        }

        #[test]
        fn cheapest_room_first() {
            let mut h = small();
            let (id, q) = h.book(req(1, 0, 2)).ok().unwrap();
            assert_eq!(h.bookings[&id].room, 1);
            assert_eq!(q.total(), 120_00);
        }

        #[test]
        fn refusals() {
            let mut h = small();
            assert_eq!(h.book(req(9, 0, 1)).err(), Some(Refusal::PartyTooBig { largest: 3 }));
            assert_eq!(h.book(req(1, 29, 31)).err(), Some(Refusal::Closed(Day(30))));
        }

        #[test]
        #[should_panic(expected = "called `Option::unwrap()`")]
        fn unknown_booking() {
            small().cancel(BookingId(7)).unwrap();
        }
    }
}

use dates::Stay;
use hotel::{Hotel, Request};
use rooms::Class;

fn euros(cents: i64) -> String {
    format!("{}{}.{:02}", if cents < 0 { "-" } else { "" }, cents.abs() / 100, cents.abs() % 100)
}

fn main() {
    let mut h = Hotel::new(
        [(201, Class::Suite { bedrooms: 2 }), (101, Class::Single), (102, Class::Double), (103, Class::Double)],
        10..60,
    )
    .rule(pricing::Weekend(12_50))
    .rule(pricing::ExtraGuest)
    .rule(pricing::LongStay { nights: 7, percent: 15 })
    .rule(("sea view", |r: &rooms::Room, s: &Stay| if r.number == 103 { 500 * s.nights().len() as i64 } else { 0 }));

    let wishes = [
        ("Ann", 1, 12, 15, None),
        ("Bob", 2, 12, 20, None),
        ("Cy", 3, 14, 16, Some(Class::Double)),
        ("Dee", 1, 13, 14, Some(Class::Single)),
        ("Eve", 5, 10, 24, None),
        ("Flo", 4, 20, 22, None),
        ("Gus", 6, 20, 22, None),
        ("Hal", 2, 58, 61, None),
        ("Ida", 2, 15, 17, Some(Class::Double)),
        ("Jo", 3, 24, 31, None),
    ];
    let mut ids = vec![];
    for (guest, guests, from, to, class) in wishes {
        let req = Request { guest: guest.to_string(), guests, stay: Stay::new(from, to).unwrap(), class };
        match h.book(req.clone()) {
            Ok((id, q)) => {
                println!("{guest:<4}{id:?} {}", euros(q.total()));
                for (what, c) in &q.lines {
                    println!("      {what:<16}{:>10}", euros(*c));
                }
                ids.push(id);
            }
            Err(why) => {
                println!("{guest:<4}{why}");
                if let hotel::Refusal::Full { .. } = why {
                    h.wait(req);
                }
            }
        }
    }
    print!("{}", h.plan(10..=31));
    println!("revenue {}, {} waiting", euros(h.revenue()), h.waiting());
    let (gone, promoted) = h.cancel(ids[1]).expect("exists");
    println!("{} left room {}, promoted {promoted:?}", gone.request.guest, gone.room);
    println!("{:?}", h.cancel(ids[1]).map(|(b, _)| b.price));
    print!("{}", h.plan(10..=31));
    println!("revenue {}, {} waiting", euros(h.revenue()), h.waiting());
    println!("{:?}", Stay::new(3, 6).unwrap().nights().rev().collect::<Vec<_>>());
}
