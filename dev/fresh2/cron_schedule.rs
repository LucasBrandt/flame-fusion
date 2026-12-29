//! Cron expressions and a discrete event scheduler for dependent jobs.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};
use std::fmt;
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Field {
    bits: u64,
    any: bool,
}

impl Field {
    fn has(&self, v: u32) -> bool {
        self.bits >> v & 1 == 1
    }
    fn next_from(&self, v: u32) -> Option<u32> {
        let rest = self.bits.checked_shr(v).unwrap_or(0);
        (rest != 0).then(|| v + rest.trailing_zeros())
    }
    fn first(&self) -> u32 {
        self.bits.trailing_zeros()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CronError {
    FieldCount(usize),
    Value { field: &'static str, text: String },
    Range { field: &'static str, value: u32, min: u32, max: u32 },
}

impl fmt::Display for CronError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CronError::FieldCount(n) => write!(f, "expected 5 fields, found {n}"),
            CronError::Value { field, text } => write!(f, "{field}: cannot understand {text:?}"),
            CronError::Range { field, value, min, max } => write!(f, "{field}: {value} is outside {min}-{max}"),
        }
    }
}

struct FieldSpec {
    name: &'static str,
    min: u32,
    max: u32,
    names: &'static [&'static str],
}

static SPECS: [FieldSpec; 5] = [
    FieldSpec { name: "minute", min: 0, max: 59, names: &[] },
    FieldSpec { name: "hour", min: 0, max: 23, names: &[] },
    FieldSpec { name: "day", min: 1, max: 31, names: &[] },
    FieldSpec {
        name: "month",
        min: 1,
        max: 12,
        names: &["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"],
    },
    FieldSpec { name: "weekday", min: 0, max: 7, names: &["sun", "mon", "tue", "wed", "thu", "fri", "sat"] },
];

impl FieldSpec {
    fn number(&self, text: &str) -> Result<u32, CronError> {
        let v = match self.names.iter().position(|n| n.eq_ignore_ascii_case(text)) {
            Some(i) => i as u32 + self.min,
            None => text.parse().map_err(|_| CronError::Value { field: self.name, text: text.to_string() })?,
        };
        if v < self.min || v > self.max {
            return Err(CronError::Range { field: self.name, value: v, min: self.min, max: self.max });
        }
        Ok(v)
    }

    fn parse(&self, text: &str) -> Result<Field, CronError> {
        let mut bits = 0u64;
        for part in text.split(',') {
            let (range, step) = match part.split_once('/') {
                Some((r, s)) => match s.parse::<usize>() {
                    Ok(n) if n > 0 => (r, n),
                    _ => return Err(CronError::Value { field: self.name, text: part.into() }),
                },
                None => (part, 1),
            };
            let (lo, hi) = if range == "*" {
                (self.min, self.max)
            } else if let Some((a, b)) = range.split_once('-') {
                (self.number(a)?, self.number(b)?)
            } else {
                let v = self.number(range)?;
                (v, if step > 1 { self.max } else { v })
            };
            bits = (lo..=hi).step_by(step).fold(bits, |acc, v| acc | 1 << v);
        }
        if self.max == 7 && bits & 0x80 != 0 {
            bits = bits & 0x7f | 1;
        }
        Ok(Field { bits, any: text == "*" })
    }
}

/// Minutes since 2000-01-01 00:00 (a Saturday).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Stamp(u32);

fn month_len(year: u32, month: u32) -> u32 {
    [31, if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        [month as usize - 1]
}

impl Stamp {
    fn new(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> Stamp {
        let days: u32 = (2000..year).map(|y| 337 + month_len(y, 2)).sum::<u32>()
            + (1..month).map(|m| month_len(year, m)).sum::<u32>()
            + day
            - 1;
        Stamp((days * 24 + hour) * 60 + minute)
    }
    fn parts(self) -> (u32, u32, u32, u32, u32) {
        let mut days = self.0 / 1440;
        let mut year = 2000;
        while days >= 337 + month_len(year, 2) {
            days -= 337 + month_len(year, 2);
            year += 1;
        }
        let mut month = 1;
        while days >= month_len(year, month) {
            days -= month_len(year, month);
            month += 1;
        }
        (year, month, days + 1, self.0 / 60 % 24, self.0 % 60)
    }
    fn weekday(self) -> u32 {
        (self.0 / 1440 + 6) % 7
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, mo, d, h, mi) = self.parts();
        write!(f, "{} {y}-{mo:02}-{d:02} {h:02}:{mi:02}", &"SunMonTueWedThuFriSat"[self.weekday() as usize * 3..][..3])
    }
}

#[derive(Clone)]
struct Cron {
    fields: [Field; 5],
    source: String,
}

impl std::str::FromStr for Cron {
    type Err = CronError;
    fn from_str(s: &str) -> Result<Self, CronError> {
        let s = match s {
            "@hourly" => "0 * * * *",
            "@daily" => "0 0 * * *",
            "@weekly" => "0 0 * * 0",
            other => other,
        };
        let parts: Vec<&str> = s.split_whitespace().collect();
        let parts: [&str; 5] = parts.try_into().map_err(|v: Vec<&str>| CronError::FieldCount(v.len()))?;
        let mut fields = [Field { bits: 0, any: false }; 5];
        for ((slot, spec), text) in fields.iter_mut().zip(&SPECS).zip(parts) {
            *slot = spec.parse(text)?;
        }
        Ok(Cron { fields, source: s.to_string() })
    }
}

impl Cron {
    fn day_matches(&self, t: Stamp) -> bool {
        let [_, _, dom, _, dow] = &self.fields;
        let (_, _, d, ..) = t.parts();
        match (dom.any, dow.any) {
            (true, true) => true,
            (false, true) => dom.has(d),
            (true, false) => dow.has(t.weekday()),
            (false, false) => dom.has(d) || dow.has(t.weekday()),
        }
    }

    fn after(&self, t: Stamp) -> Option<Stamp> {
        let mut t = Stamp(t.0 + 1);
        let limit = t.0 + 1440 * 366 * 5;
        while t.0 < limit {
            let (y, mo, _, h, mi) = t.parts();
            if !self.fields[3].has(mo) {
                t = if mo == 12 { Stamp::new(y + 1, 1, 1, 0, 0) } else { Stamp::new(y, mo + 1, 1, 0, 0) };
                continue;
            }
            let midnight = t.0 - t.0 % 1440;
            if !self.day_matches(t) {
                t = Stamp(midnight + 1440);
                continue;
            }
            match self.fields[1].next_from(h) {
                None => t = Stamp(midnight + 1440),
                Some(nh) if nh > h => t = Stamp(midnight + nh * 60),
                Some(_) => match self.fields[0].next_from(mi) {
                    Some(nm) => return Some(Stamp(midnight + h * 60 + nm)),
                    None => t = Stamp(midnight + (h + 1) * 60 + if h < 23 { self.fields[0].first() * 0 } else { 0 }),
                },
            }
        }
        None
    }

    fn upcoming(&self, from: Stamp) -> impl Iterator<Item = Stamp> + '_ {
        std::iter::successors(self.after(from), move |&t| self.after(t))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Idle,
    Waiting,
    Running,
    Failed,
}

struct Job {
    name: String,
    cron: Option<Cron>,
    minutes: u32,
    state: RefCell<State>,
    runs: RefCell<u32>,
    fails_on: Option<u32>,
    parents: RefCell<Vec<Weak<Job>>>,
    children: RefCell<Vec<Rc<Job>>>,
}

impl Drop for Job {
    fn drop(&mut self) {
        println!("  drop {} after {} runs", self.name, self.runs.borrow());
    }
}

#[derive(Default)]
struct Scheduler {
    jobs: BTreeMap<String, Rc<Job>>,
    log: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
enum Event {
    Finish(String),
    Start(String),
}

impl Scheduler {
    fn job(&mut self, name: &str, cron: &str, minutes: u32, after: &[&str], fails_on: Option<u32>) -> Result<(), CronError> {
        let job = Rc::new(Job {
            name: name.to_string(),
            cron: if cron.is_empty() { None } else { Some(cron.parse()?) },
            minutes,
            state: RefCell::new(State::Idle),
            runs: RefCell::default(),
            fails_on,
            parents: RefCell::new(Vec::new()),
            children: RefCell::new(vec![]),
        });
        for parent in after.iter().filter_map(|p| self.jobs.get(*p)) {
            parent.children.borrow_mut().push(job.clone());
            job.parents.borrow_mut().push(Rc::downgrade(parent));
        }
        self.jobs.insert(name.to_string(), job);
        Ok(())
    }

    fn simulate(&mut self, from: Stamp, until: Stamp, workers: usize) {
        let mut queue: BinaryHeap<Reverse<(Stamp, Event)>> = BinaryHeap::new();
        for (name, job) in &self.jobs {
            if let Some(t) = job.cron.as_ref().and_then(|c| c.after(from)) {
                queue.push(Reverse((t, Event::Start(name.clone()))));
            }
        }
        let mut ready: BTreeSet<(u32, String)> = BTreeSet::new();
        let mut busy = 0;
        while let Some(Reverse((now, event))) = queue.pop() {
            if now > until {
                break;
            }
            match event {
                Event::Start(name) => {
                    let job = &self.jobs[&name];
                    if let Some(next) = job.cron.as_ref().and_then(|c| c.after(now)) {
                        queue.push(Reverse((next, Event::Start(name.clone()))));
                    }
                    if *job.state.borrow() <= State::Idle || *job.state.borrow() == State::Failed {
                        *job.state.borrow_mut() = State::Waiting;
                        ready.insert((job.minutes, name));
                    } else {
                        self.log.push(format!("{now} skip   {name} ({:?})", job.state.borrow()));
                    }
                }
                Event::Finish(name) => {
                    busy -= 1;
                    let job = self.jobs[&name].clone();
                    *job.runs.borrow_mut() += 1;
                    let failed = job.fails_on == Some(*job.runs.borrow());
                    job.state.replace(if failed { State::Failed } else { State::Idle });
                    self.log.push(format!("{now} {} {name}", if failed { "FAILED" } else { "done  " }));
                    if !failed {
                        for child in job.children.borrow().iter() {
                            let runs = *child.runs.borrow();
                            let all = child.parents.borrow().iter().filter_map(Weak::upgrade).all(|p| *p.runs.borrow() > runs);
                            if all && *child.state.borrow() == State::Idle {
                                child.state.replace(State::Waiting);
                                ready.insert((child.minutes, child.name.clone()));
                            }
                        }
                    }
                }
            }
            while busy < workers {
                let Some((minutes, name)) = ready.pop_first() else { break };
                self.jobs[&name].state.replace(State::Running);
                self.log.push(format!("{now} start  {name}"));
                queue.push(Reverse((Stamp(now.0 + minutes), Event::Finish(name))));
                busy += 1;
            }
        }
    }
}

fn main() {
    let start = Stamp::new(2024, 2, 27, 22, 58);
    println!("now {start}");
    for expr in ["*/15 * * * *", "0 9-17/4 * * mon-fri", "30 4 1,15 * 5", "0 0 29 2 *", "5 23 * jan,Dec SUN", "@weekly", "0 0 31 */2 *", "59 23 31 12 7", "10/20 5 * * *"] {
        let c: Cron = expr.parse().unwrap();
        let next: Vec<String> = c.upcoming(start).take(4).map(|t| t.to_string()).collect();
        println!("{expr:<22} {}", next.join(" | "));
    }
    let never: Cron = "0 0 30 2 *".parse().unwrap();
    println!("{:<22} {:?}", never.source, never.after(start).map(|t| t.0));
    for expr in ["* * * *", "60 * * * *", "* * * foo *", "*/0 * * * *", "a-b * * * *", "* * 0 * *", "1-2-3 * * * *"] {
        println!("{expr:<16} {}", expr.parse::<Cron>().err().unwrap());
    }

    let mut s = Scheduler::default();
    s.job("fetch", "*/20 23,0 * * *", 25, &[], None).unwrap();
    s.job("clean", "0 23 * * *", 10, &[], Some(1)).unwrap();
    s.job("index", "", 7, &["fetch"], None).unwrap();
    s.job("report", "", 3, &["fetch", "index"], Some(2)).unwrap();
    s.job("mail", "", 1, &["report"], None).unwrap();
    println!("{:?}", s.job("broken", "x", 1, &[], None));
    s.simulate(start, Stamp(start.0 + 180), 2);
    for line in &s.log {
        println!("{line}");
    }
    let mut by_action: HashMap<&str, Vec<&str>> = HashMap::new();
    for l in &s.log {
        let mut w = l.split_whitespace().skip(3);
        by_action.entry(w.next().unwrap()).or_default().push(w.next().unwrap());
    }
    let mut counts: Vec<_> = by_action.iter().map(|(k, v)| (v.len(), *k)).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    println!("{counts:?}");
    let fetch = Rc::downgrade(&s.jobs["fetch"]);
    println!("strong {} weak {}", Rc::strong_count(&s.jobs["report"]), Rc::weak_count(&s.jobs["fetch"]));
    s.jobs.remove("mail");
    println!("removed mail");
    s.jobs.remove("fetch");
    println!("fetch alive: {}", fetch.upgrade().is_some());
    drop(s);
    println!("done");
}
