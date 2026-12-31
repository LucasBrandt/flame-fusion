use pm::*;
macro_rules! via { ($e:expr, $t:ty, $($r:tt)*) => { joined!([$e] [$t] ($($r)*)) } }
macro_rules! v { ($e:expr, $t:ty, $i:ident, $l:literal, $k:tt, $p:path, $b:block, $pa:pat, $v:vis, $life:lifetime) => {
 println!("{}", text!($e[$e]$t($t)$i($i)$l{$l}$k.$k!$p($p)$b($b)$pa($pa)$v($v)$life($life)$life));
 println!("{}", text!($e $e $t $t $i $i $l $l $k $k $p $p $b $b $pa $pa $v $v $life $life));
 println!("{}", joined_text!([$e][$e][$t][$t][(x)][$i][(x)][$l][$l][(x)][$k][(x)][.][$p][(x)][$p][$p][$b][$b][(x)][$pa][(x)][$pa][$v][(x)][$v][$life][(x)][$life]));
 println!("{}", joined_text!([$e ][$e ][$t ][$t ][(x)][$i ][(x)][$l ][$l ][(x)][$k ][(x)][.][$p ][(x)][$p ][$p ][$b ][$b ][(x)][$pa ][(x)][$pa ][$v ][(x)][$v ][$life ][(x)][$life ]));
 println!("{}", joined_text!([$e,][$e][,][$i;][$t][.a][$i!][(x)][$e=][$t][!][(x)][+$e][+$i][+$t][+$t+][(x)]));
} }
fn main() {
    v!(1+2, Vec<i32>, name, 5, k, a::b, {z}, Some(_), pub, 'q);
    v!( 1 + 2 , Vec<i32> , name , 5 , + , a::b , {z} , Some(_) , pub(crate) , 'q );
    println!("{}", parsed!());
    for p in joined!((a)(b)(c)) { println!("{p}"); }
    for p in joined!([f][(x)][.y][()]) { println!("{p}"); }
    for p in joined!([f ] [ (x) ] [ .y ] [ ()]) { println!("{p}"); }
    for p in joined!((a <)(= b)(-)(> c)(<)(<)(=)) { println!("{p}"); }
    for p in joined!((a <)(= b)(- )( > c)(:)(: d)('l)(&)(& e)) { println!("{p}"); }
    for p in joined!((#)([x])(m !)(m!)({ y })(;)(1.5)("s",)(,)($)(z)) { println!("{p}"); }
    for p in joined!(q(b)r(,)(r)) { println!("{p}"); }
    for p in via!(1 + 2, Vec<i32>, x (y) z) { println!("{p}"); }
    let (a, b) = (3, 4);
    println!("{}", again!((a)(+)(b)));
    println!("{:?}", again!((a.)(max)((b))));
}
