use std::cell::Cell;
struct It<'a>(u32, &'a Cell<u32>);
impl<'a> Iterator for It<'a> { type Item = u32;
 fn next(&mut self) -> Option<u32> { println!("next {}", self.0); if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } }
 fn size_hint(&self) -> (usize, Option<usize>) { self.1.set(self.1.get()+1); println!("hint {}", self.0); (self.0 as usize, Some(self.0 as usize)) } }
fn main() {
 let c = Cell::new(0);
 macro_rules! t { ($n:literal, $e:expr) => { println!("-- {}", $n); let r = $e; println!("{:?} {}", r, c.get()); } }
 t!("collect", It(3,&c).collect::<Vec<_>>());
 t!("collect0", It(0,&c).collect::<Vec<_>>());
 t!("collect6", It(6,&c).collect::<Vec<_>>());
 t!("map", It(3,&c).map(|x| x+1).collect::<Vec<_>>());
 t!("filter", It(3,&c).filter(|x| x%2==0).collect::<Vec<_>>());
 t!("deque", It(3,&c).collect::<std::collections::VecDeque<_>>());
 t!("btree", It(3,&c).collect::<std::collections::BTreeSet<_>>());
 t!("hash", It(3,&c).collect::<std::collections::HashSet<_>>().len());
 t!("hashmap", It(3,&c).map(|x|(x,x)).collect::<std::collections::HashMap<_,_>>().len());
 t!("heap", It(3,&c).collect::<std::collections::BinaryHeap<_>>().len());
 t!("list", It(3,&c).collect::<std::collections::LinkedList<_>>());
 t!("string", It(3,&c).map(|x| (b'a'+x as u8) as char).collect::<String>());
 t!("strings", It(3,&c).map(|x| x.to_string()).collect::<String>());
 t!("opt", It(3,&c).map(Some).collect::<Option<Vec<_>>>());
 t!("res", It(3,&c).map(|x| if x > 0 { Ok(x) } else { Err(x) }).collect::<Result<Vec<_>,u32>>());
 t!("sum", It(3,&c).sum::<u32>());
 t!("zip", It(3,&c).zip(It(2,&c)).collect::<Vec<_>>());
 t!("chain", It(3,&c).chain(It(2,&c)).collect::<Vec<_>>());
 t!("take", It(3,&c).take(2).collect::<Vec<_>>());
 t!("skip", It(3,&c).skip(1).collect::<Vec<_>>());
 t!("step", It(5,&c).step_by(2).collect::<Vec<_>>());
 t!("peek", It(3,&c).peekable().collect::<Vec<_>>());
 t!("enum", It(3,&c).enumerate().collect::<Vec<_>>());
 t!("fuse", It(3,&c).fuse().collect::<Vec<_>>());
 t!("unzip", It(3,&c).map(|x|(x,x)).unzip::<_,_,Vec<_>,Vec<_>>());
 t!("partition", It(3,&c).partition::<Vec<_>,_>(|x| *x>1));
 t!("rc", It(3,&c).collect::<std::rc::Rc<[_]>>());
 t!("box", It(3,&c).collect::<Box<[_]>>());
 t!("count", It(3,&c).count());
 t!("last", It(3,&c).last());
 t!("extend", { let mut v = vec![1]; v.extend(It(3,&c)); v });
 t!("extendd", { let mut v = std::collections::VecDeque::from([1]); v.extend(It(3,&c)); v });
 t!("extends", { let mut v = String::new(); v.extend(It(3,&c).map(|x| (b'a'+x as u8) as char)); v });
 t!("splice", { let mut v = vec![1,2,3]; v.splice(1..2, It(3,&c)).collect::<Vec<_>>(); v });
 t!("flat", It(3,&c).flat_map(|x| 0..x).collect::<Vec<_>>());
 t!("flat2", vec![It(1,&c), It(2,&c)].into_iter().flatten().collect::<Vec<_>>());
 t!("scan", It(3,&c).scan(0,|a,x| {*a+=x; Some(*a)}).collect::<Vec<_>>());
 t!("takewhile", It(3,&c).take_while(|x| *x>1).collect::<Vec<_>>());
 t!("eq", It(3,&c).eq(It(3,&c)));
 t!("max", It(3,&c).max());
 t!("cmp", It(3,&c).cmp(It(2,&c)));
 t!("hint", It(3,&c).map(|x|x).skip(1).size_hint());
 t!("rev", { let v: Vec<u32> = It(3,&c).inspect(|x| println!("i{x}")).collect(); v });
 t!("cyc", It(0,&c).count());
 t!("extset", { let mut v = std::collections::HashSet::from([1]); v.extend(It(3,&c)); v.len() });
 t!("extmap", { let mut v = std::collections::HashMap::from([(1,1)]); v.extend(It(3,&c).map(|x|(x,x))); v.len() });
 t!("extheap", { let mut v = std::collections::BinaryHeap::from([1]); v.extend(It(3,&c)); v.len() });
 t!("byref", { let mut i = It(3,&c); let a = i.by_ref().take(1).collect::<Vec<_>>(); (a, i.collect::<Vec<_>>()) });
 t!("dyn", { let i: Box<dyn Iterator<Item=u32>> = Box::new(It(3,&c)); i.collect::<Vec<_>>() });
}
