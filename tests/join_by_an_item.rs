#[derive(Debug,Clone)] struct P(i32);
#[derive(Debug)] struct C(i32); impl Clone for C { fn clone(&self) -> C { println!("clone {}", self.0); C(self.0 + 100) } }
fn main(){ println!("{:?}", vec![vec![vec![1]], vec![vec![2]]].join(&vec![9])); println!("{:?}", vec![vec![vec![1]], vec![vec![2]]].join(&[vec![9], vec![8]][..]));
 let a = [vec![P(1)], vec![P(2)]]; let mut j = a.join(&P(3)); j[0].0 = 9; j[1].0 = 8; println!("{a:?} {j:?}"); let mut c = a.concat(); c[0].0 = 7; println!("{a:?} {c:?}");
 let s = [P(5), P(6)]; let mut j = a.join(&s[..]); j[1].0 = 0; println!("{s:?} {j:?}");
 println!("{:?}", [[C(1)], [C(2)], [C(3)]].join(&C(0))); println!("{:?}", [[C(1)], [C(2)]].concat()); 
 println!("{:?}", [vec![[1,2]], vec![[3,4]]].join(&[5,6])); println!("{:?}", [vec![[1,2]], vec![[3,4]]].join(&[[5,6]][..])); println!("{:?}", [&[1,2][..], &[3]].join(&0)); let v: Vec<Vec<String>> = vec![vec!["a".into()], vec!["b".into()]]; println!("{:?}", v.join(&"x".to_string()));
 let w = vec![(1,2)]; println!("{:?}", [w.clone(), w].join(&(0,0))); println!("{:?}", Vec::<Vec<i32>>::new().join(&1)); }
