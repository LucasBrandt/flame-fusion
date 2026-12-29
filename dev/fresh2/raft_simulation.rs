//! Leader election and log replication on a simulated lossy network, driven by a virtual clock.

use std::collections::{BTreeMap, BinaryHeap, HashSet, VecDeque};
use std::cmp::{Ordering, Reverse};
use std::fmt;

type Term = u32;
type NodeId = usize;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    term: Term,
    command: Command,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Command {
    Noop,
    Put(String, i64),
    Add { key: String, delta: i64 },
    Delete(String),
}

#[derive(Clone, Debug)]
enum Message {
    RequestVote { last_index: usize, last_term: Term },
    Vote(bool),
    Append { prev_index: usize, prev_term: Term, entries: Vec<Entry>, commit: usize },
    AppendReply { ok: bool, matched: usize },
}

#[derive(Clone, Debug)]
struct Envelope {
    from: NodeId,
    to: NodeId,
    term: Term,
    body: Message,
}

#[derive(Debug, Clone, PartialEq)]
enum Role {
    Follower,
    Candidate { votes: HashSet<NodeId> },
    Leader { next: Vec<usize>, matched: Vec<usize> },
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Role::Follower => "follower",
            Role::Candidate { .. } => "candidate",
            Role::Leader { .. } => "leader",
        })
    }
}

struct Node {
    id: NodeId,
    peers: usize,
    term: Term,
    voted_for: Option<NodeId>,
    log: Vec<Entry>,
    commit: usize,
    applied: usize,
    state: BTreeMap<String, i64>,
    role: Role,
    deadline: u64,
    alive: bool,
}

#[derive(Default)]
struct Outbox {
    messages: Vec<Envelope>,
    notes: Vec<String>,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

impl Node {
    fn new(id: NodeId, peers: usize) -> Node {
        Node {
            id,
            peers,
            term: 0,
            voted_for: None,
            log: vec![Entry { term: 0, command: Command::Noop }],
            commit: 0,
            applied: 0,
            state: BTreeMap::new(),
            role: Role::Follower,
            deadline: 0,
            alive: true,
        }
    }

    fn majority(&self) -> usize {
        self.peers / 2 + 1
    }

    fn last(&self) -> (usize, Term) {
        (self.log.len() - 1, self.log.last().map_or(0, |e| e.term))
    }

    fn send(&self, to: NodeId, body: Message, out: &mut Outbox) {
        out.messages.push(Envelope { from: self.id, to, term: self.term, body });
    }

    fn others(&self) -> impl Iterator<Item = NodeId> + use<> {
        let me = self.id;
        (0..self.peers).filter(move |&p| p != me)
    }

    fn tick(&mut self, now: u64, rng: &mut Rng, out: &mut Outbox) {
        if now < self.deadline {
            return;
        }
        if let Role::Leader { .. } = self.role {
            self.deadline = now + 50;
            self.broadcast(out);
            return;
        }
        self.term += 1;
        self.voted_for = Some(self.id);
        self.role = Role::Candidate { votes: HashSet::from([self.id]) };
        self.deadline = now + 150 + rng.next(150);
        out.notes.push(format!("n{} stands for term {}", self.id, self.term));
        let (last_index, last_term) = self.last();
        for p in self.others() {
            self.send(p, Message::RequestVote { last_index, last_term }, out);
        }
    }

    fn broadcast(&self, out: &mut Outbox) {
        let Role::Leader { next, .. } = &self.role else { return };
        for p in self.others() {
            let prev_index = next[p] - 1;
            let entries = self.log[next[p]..].iter().take(3).cloned().collect();
            let msg = Message::Append { prev_index, prev_term: self.log[prev_index].term, entries, commit: self.commit };
            self.send(p, msg, out);
        }
    }

    fn receive(&mut self, m: Envelope, now: u64, rng: &mut Rng, out: &mut Outbox) {
        match m.term.cmp(&self.term) {
            Ordering::Greater => {
                if self.role != Role::Follower {
                    out.notes.push(format!("n{} steps down from {} in term {}", self.id, self.role, m.term));
                }
                self.term = m.term;
                self.voted_for = None;
                self.role = Role::Follower;
            }
            Ordering::Less => {
                match m.body {
                    Message::RequestVote { .. } => self.send(m.from, Message::Vote(false), out),
                    Message::Append { .. } => self.send(m.from, Message::AppendReply { ok: false, matched: 0 }, out),
                    _ => {}
                }
                return;
            }
            Ordering::Equal => {}
        }
        match (m.body, &mut self.role) {
            (Message::RequestVote { last_index, last_term }, _) => {
                let mine = self.last();
                let current = (last_term, last_index) >= (mine.1, mine.0);
                let grant = current && self.voted_for.is_none_or(|v| v == m.from);
                if grant {
                    self.voted_for = Some(m.from);
                    self.deadline = now + 150 + rng.next(150);
                }
                self.send(m.from, Message::Vote(grant), out);
            }
            (Message::Vote(true), Role::Candidate { votes }) => {
                votes.insert(m.from);
                if votes.len() >= self.majority() {
                    out.notes.push(format!("n{} wins term {}", self.id, self.term));
                    self.log.push(Entry { term: self.term, command: Command::Noop });
                    let n = self.log.len();
                    self.role = Role::Leader { next: vec![n - 1; self.peers], matched: vec![0; self.peers] };
                    self.deadline = now;
                }
            }
            (Message::Append { prev_index, prev_term, entries, commit }, _) => {
                self.role = Role::Follower;
                self.deadline = now + 150 + rng.next(150);
                let fits = self.log.get(prev_index).is_some_and(|e| e.term == prev_term);
                let mut matched = 0;
                if fits {
                    matched = prev_index + entries.len();
                    for (i, e) in (prev_index + 1..).zip(entries) {
                        match self.log.get(i) {
                            Some(old) if old.term == e.term => {}
                            Some(_) => {
                                out.notes.push(format!("n{} drops {} entries from {i}", self.id, self.log.len() - i));
                                self.log.truncate(i);
                                self.log.push(e);
                            }
                            None => self.log.push(e),
                        }
                    }
                    self.commit = self.commit.max(commit.min(matched));
                    self.apply();
                }
                self.send(m.from, Message::AppendReply { ok: fits, matched }, out);
            }
            (Message::AppendReply { ok, matched: m2 }, Role::Leader { next, matched }) => {
                if ok {
                    matched[m.from] = matched[m.from].max(m2);
                    next[m.from] = matched[m.from] + 1;
                } else {
                    next[m.from] = (next[m.from] - 1).max(1);
                }
                matched[self.id] = self.log.len() - 1;
                let mut sorted = matched.clone();
                sorted.sort_unstable_by_key(|&x| Reverse(x));
                let candidate = sorted[self.peers / 2];
                if candidate > self.commit && self.log[candidate].term == self.term {
                    self.commit = candidate;
                    self.apply();
                }
            }
            _ => {}
        }
    }

    fn apply(&mut self) {
        while self.applied < self.commit {
            self.applied += 1;
            match &self.log[self.applied].command {
                Command::Noop => {}
                Command::Put(k, v) => drop(self.state.insert(k.clone(), *v)),
                Command::Add { key, delta } => *self.state.entry(key.to_string()).or_insert(0) += delta,
                Command::Delete(k) => { self.state.remove(k); }
            }
        }
    }
}

struct Pending(u64, u64, Envelope);
impl PartialEq for Pending { fn eq(&self, o: &Self) -> bool { (self.0, self.1) == (o.0, o.1) } }
impl Eq for Pending {}
impl PartialOrd for Pending { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for Pending { fn cmp(&self, o: &Self) -> Ordering { (o.0, o.1).cmp(&(self.0, self.1)) } }

struct Cluster {
    nodes: Vec<Node>,
    wire: BinaryHeap<Pending>,
    now: u64,
    seq: u64,
    rng: Rng,
    loss: u64,
    split: Option<Vec<NodeId>>,
    delivered: u64,
    lost: u64,
    clients: VecDeque<Command>,
}

impl Cluster {
    fn new(n: usize, seed: u64) -> Self {
        let mut rng = Rng(seed);
        let mut nodes: Vec<Node> = (0..n).map(|i| Node::new(i, n)).collect();
        nodes.iter_mut().for_each(|x| x.deadline = 150 + rng.next(150));
        Cluster { nodes, wire: BinaryHeap::new(), now: 0, seq: 0, rng, loss: 5, split: None, delivered: 0, lost: 0, clients: VecDeque::new() }
    }

    fn reachable(&self, a: NodeId, b: NodeId) -> bool {
        self.nodes[a].alive && self.nodes[b].alive && self.split.as_ref().is_none_or(|s| s.contains(&a) == s.contains(&b))
    }

    fn flush(&mut self, out: Outbox) {
        for note in out.notes {
            println!("{:>6} {note}", self.now);
        }
        for m in out.messages {
            if self.rng.next(100) < self.loss {
                self.lost += 1;
                continue;
            }
            self.seq += 1;
            let delay = 5 + self.rng.next(20);
            self.wire.push(Pending(self.now + delay, self.seq, m));
        }
    }

    fn run_until(&mut self, t: u64) {
        while self.now < t {
            self.now += 5;
            while self.wire.peek().is_some_and(|p| p.0 <= self.now) {
                let Pending(.., m) = self.wire.pop().unwrap();
                if !self.reachable(m.from, m.to) {
                    self.lost += 1;
                    continue;
                }
                self.delivered += 1;
                let mut out = Outbox::default();
                let Cluster { nodes, rng, now, .. } = self;
                nodes[m.to].receive(m, *now, rng, &mut out);
                self.flush(out);
            }
            let leader = self.leader();
            if let (Some(l), Some(c)) = (leader, self.clients.pop_front()) {
                let node = &mut self.nodes[l];
                node.log.push(Entry { term: node.term, command: c });
            }
            for i in 0..self.nodes.len() {
                if self.nodes[i].alive {
                    let mut out = Outbox::default();
                    self.nodes[i].tick(self.now, &mut self.rng, &mut out);
                    self.flush(out);
                }
            }
        }
    }

    fn leader(&self) -> Option<NodeId> {
        self.nodes.iter().filter(|n| n.alive && matches!(n.role, Role::Leader { .. })).max_by_key(|n| n.term).map(|n| n.id)
    }

    fn report(&self) {
        for n in &self.nodes {
            println!(
                "   n{} {:<9} term {} log {:>2} commit {:>2} {}{:?}",
                n.id, n.role, n.term, n.log.len() - 1, n.commit, if n.alive { "" } else { "(down) " }, n.state
            );
        }
        // safety: committed prefixes never disagree
        for (i, a) in self.nodes.iter().enumerate() {
            for b in &self.nodes[i + 1..] {
                let n = a.commit.min(b.commit);
                assert_eq!(a.log[..=n], b.log[..=n], "n{} and n{} disagree", a.id, b.id);
            }
        }
    }
}

fn main() {
    let mut c = Cluster::new(5, 0x1234_5678_9abc);
    c.clients.extend([Command::Put("x".into(), 1), Command::Put("y".into(), 10), Command::Add { key: "x".into(), delta: 41 }]);
    println!("-- election");
    c.run_until(800);
    c.report();

    let old = c.leader().expect("a leader by now");
    println!("-- partition around n{old}");
    let friend = (old + 1) % 5;
    c.split = Some(vec![old, friend]);
    let term = c.nodes[old].term;
    c.nodes[old].log.push(Entry { term, command: Command::Put("lost".to_string(), 666) });
    c.run_until(1600);
    c.clients.push_back(Command::Delete("y".to_owned()));
    c.clients.push_back(Command::Add { key: "z".to_owned(), delta: -3 });
    c.run_until(2200);
    c.report();

    println!("-- heal");
    c.split = None;
    c.run_until(3000);
    c.report();

    println!("-- crash the leader, lossy network");
    let l = c.leader().unwrap();
    c.nodes[l].alive = false;
    c.loss = 25;
    c.run_until(4500);
    c.nodes[l].alive = true;
    for i in 0..4 {
        c.clients.push_back(Command::Add { key: format!("k{}", i % 2), delta: i });
    }
    c.loss = 2;
    c.run_until(6000);
    c.report();
    let states: Vec<_> = c.nodes.iter().map(|n| &n.state).collect();
    println!("all agree: {}, delivered {}, lost {}", states.windows(2).all(|w| w[0] == w[1]), c.delivered, c.lost);
}
