// Sorting by a comparison of the program's own, items of a type that contains itself.
#[derive(Debug, Clone)]
enum Tree {
    Leaf(u8),
    Node(String, Vec<Tree>),
    Boxed(Box<Tree>),
}
impl Tree {
    fn weight(&self) -> usize {
        match self {
            Tree::Leaf(n) => *n as usize,
            Tree::Node(name, below) => name.len() + below.iter().map(|t| t.weight()).sum::<usize>(),
            Tree::Boxed(t) => t.weight() + 1,
        }
    }
}
fn main() {
    let mut list = vec![Tree::Node("root".into(), vec![Tree::Leaf(9), Tree::Leaf(2)]), Tree::Boxed(Box::new(Tree::Leaf(3))), Tree::Leaf(5), Tree::Leaf(4)];
    list.sort_by_key(|t| t.weight());
    println!("{:?}", list);
    let mut calls = 0;
    list.sort_unstable_by(|a, b| {
        calls += 1;
        b.weight().cmp(&a.weight())
    });
    println!("{:?} {}", list, calls);
}
