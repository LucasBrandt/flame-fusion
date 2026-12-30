"""Text and lists cut up: every method of `str` that takes a pattern (a char, a text, some chars, a closure) and every iterator over parts
of a slice, taken from both ends, by `nth`, cloned half way, changed through `_mut`; indexes and ranges that do not fit; and slices matched
with `[a, .., b]`. What rustc says no to (a text as a pattern from behind) goes out.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{borrow::Cow, collections::*, panic};
fn it2<I: Iterator>(mut it: I) -> (Option<I::Item>, Option<I::Item>, (usize, Option<usize>), Vec<I::Item>) { let a = it.next(); let h = it.size_hint(); let b = it.nth(1); (a, b, h, it.collect()) }
fn ends<I: DoubleEndedIterator>(mut it: I) -> (Option<I::Item>, Option<I::Item>, Option<I::Item>, (usize, Option<usize>), Vec<I::Item>) { let (a, b) = (it.next_back(), it.next()); let c = it.nth_back(1); let h = it.size_hint(); (a, b, c, h, it.rev().collect()) }
fn turns<I: DoubleEndedIterator>(mut it: I) -> Vec<I::Item> { let mut v = vec![]; loop { match it.next() { Some(x) => v.push(x), None => break } match it.next_back() { Some(x) => v.push(x), None => break } } v.extend(it.next()); v }
fn again<I: Iterator + Clone>(mut it: I) -> (usize, Option<I::Item>, Vec<I::Item>) { it.next(); let c = it.clone(); (c.count(), it.clone().last(), it.collect()) }
fn deep(v: &[i32]) -> i32 { match v { [] => 0, [x] => *x, [a, rest @ .., b] if a == b => 100 + deep(rest), [a, b, rest @ ..] if a < b => deep(rest) + a, [first @ .., _] => 1 + deep(first) } }
fn parts<'a>(v: &'a [&'a str]) -> String { match v { ["a", ..] => "starts a".into(), [.., "b" | "é"] => "ends".into(), [x, y] if x.len() == y.len() => format!("{x}{y}"), [_, mid @ .., _] => mid.concat(), other => format!("{other:?}") } }
'''


class Cuts:
    def __init__(s, seed):
        s.r = random.Random(seed)

    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p
    def small(s): return s.c(0, 1, 1, 2, 2, 3, 4)

    def raw(s, most=9): return "".join(s.c("a", "b", "a", ",", " ", "é", "A", "1", "\\n", "ß", "😀", "-", "ab", "aa", "\\u{301}") for _ in range(s.r.randrange(most)))
    def text(s):
        if s.yes(.25): p = s.raw(3); return '"' + p * s.r.randrange(1, 5) + '"'
        return '"' + s.raw() + '"'
    def ch(s): return "'" + s.c("a", "b", ",", " ", "é", "1", "\\n", "😀", "A") + "'"

    def pat(s): # of text
        k = s.r.randrange(14)
        if k < 4: return s.ch()
        if k < 7: return s.c('"a"', '"ab"', '"aa"', '","', '"é"', '""', '"aba"', '"\\n"', '" "', '"b"')
        if k == 7: return f"&{s.c('String::from', 'String::from')}(\"{s.raw(3)}\")"
        if k == 8: return f"[{s.ch()}, {s.ch()}]"
        if k == 9: return f"&[{s.ch()}, {s.ch()}, {s.ch()}][..]"
        if k == 10: return s.c("char::is_alphabetic", "char::is_whitespace", "char::is_numeric", "char::is_uppercase")
        if k == 11: return s.c("|c: char| c.is_ascii()", "|c: char| c > 'a'", "|c: char| c.len_utf8() > 1", "|c| c == 'a' || c == ','", "|_| true", "|_: char| false")
        if k == 12: return f"&[{s.ch()}, {s.ch()}]"
        return f'"{s.raw(3)}"'

    def ways(s, it): # an iterator, taken apart
        return s.c(f"{it}.collect::<Vec<_>>()", f"{it}.collect::<Vec<_>>()", f"it2({it})", f"it2({it})", f"ends({it})", f"ends({it})", f"turns({it})", f"again({it})", f"{it}.rev().collect::<Vec<_>>()", f"{it}.{s.c('count()', 'last()', f'nth({s.small()})', f'nth_back({s.small()})', 'size_hint()', 'len()', 'next_back()')}",
            f"{it}.{s.c('skip', 'take', 'step_by')}({s.c(1, 2, 3)}).collect::<Vec<_>>()", f"{it}.rev().skip(1).step_by(2).collect::<Vec<_>>()", f"{it}.enumerate().map(|(i, x)| (x, i)).collect::<Vec<_>>()", f"{it}.zip({it}.skip(1)).last()", f"{{ let mut p = {it}.peekable(); p.next(); (p.peek().is_some(), p.count()) }}")

    def cut(s, t): # text into an iterator
        k = s.r.randrange(24)
        p = s.pat()
        if k < 6: return f"{t}.{s.c('split', 'rsplit', 'split_inclusive', 'split_terminator', 'rsplit_terminator', 'split')}({p})"
        if k < 9: return f"{t}.{s.c('splitn', 'rsplitn')}({s.small()}, {p})"
        if k < 13: return f"{t}.{s.c('matches', 'rmatches', 'match_indices', 'rmatch_indices')}({p})"
        return f"{t}." + s.c("chars()", "char_indices()", "bytes()", "lines()", "split_whitespace()", "split_ascii_whitespace()", "char_indices().rev()", "encode_utf16()", "chars().map(char::len_utf8)", "escape_debug()", "bytes().rev()")

    def of_text(s):
        t = s.text()
        k = s.r.randrange(22)
        if k < 10: return s.ways(s.cut(t))
        n, p = s.r.randrange(12), s.pat()
        return s.c(f"{t}.{s.c('find', 'rfind', 'contains', 'starts_with', 'ends_with', 'split_once', 'rsplit_once', 'strip_prefix', 'strip_suffix', 'trim_matches', 'trim_start_matches', 'trim_end_matches')}({p})", f"{t}.{s.c('find', 'rfind', 'split_once', 'rsplit_once', 'trim_matches', 'strip_suffix')}({p})",
            f"{t}.replace({p}, {s.text()})", f"{t}.replacen({p}, {s.text()}, {s.small()})", f"{t}.{s.c('trim', 'trim_start', 'trim_end', 'to_uppercase', 'to_lowercase', 'to_ascii_uppercase')}()", f"&{t}[{s.c(f'{n}..', f'..{n}', f'{n}..{n + 2}', f'{n}..={n}', f'..={n}')}]", f"{t}.{s.c(f'split_at({n})', f'split_at_checked({n})', f'get({n}..)', f'get(..{n})', f'is_char_boundary({n})')}",
            f"{{ let mut x = String::from({t}); {s.c(f'x.insert({n}, {s.ch()});', f'x.insert_str({n}, {s.text()});', f'x.remove({n});', f'x.truncate({n});', f'x.drain(..{n});', f'x.replace_range({n}..{n + 1}, {s.text()});', f'let y = x.split_off({n}); x.push_str(&y); x.push_str(&y);', 'x.retain(char::is_alphabetic);', 'x.pop();')} x }}", f"{t}.chars().rev().collect::<String>()", f"{t}.cmp({s.text()})", f"{t}.parse::<i32>().is_ok()",
            f"parts(&{t}.split({s.ch()}).collect::<Vec<_>>())", f"parts(&{t}.split({s.ch()}).collect::<Vec<_>>())", f"{t}.split({s.ch()}).map(|x| x.split({s.pat()}).count()).collect::<Vec<_>>()", f"{t}.split({s.pat()}).map(str::trim).collect::<Vec<_>>().{s.c('join', 'join')}({s.text()})", f"{{ let mut c = {t}.chars(); c.next(); c.next_back(); (c.as_str(), c.clone().count()) }}", f"{{ let mut c = {t}.char_indices(); c.next(); c.next_back(); (c.offset(), c.as_str()) }}")

    def items(s): return ", ".join(str(s.r.randrange(6)) for _ in range(s.r.randrange(8)))
    def list(s): return f"[{s.items()}]" if s.yes(.5) else f"vec![{s.items()}]"
    def test(s): return s.c("|x| *x == 2", "|x| x % 2 == 0", "|&x| x > 3", "|_| true", "|x| *x == 0", "|_| false")

    def cut_list(s, v):
        n = s.c(1, 2, 2, 3, 3, 4, 0)
        k = s.r.randrange(12)
        if k < 4: return f"{v}.{s.c('chunks', 'rchunks', 'chunks_exact', 'rchunks_exact', 'windows')}({n})"
        if k < 7: return f"{v}.{s.c('split', 'rsplit', 'split_inclusive')}({s.test()})"
        if k == 7: return f"{v}.{s.c('splitn', 'rsplitn')}({s.small()}, {s.test()})"
        if k == 8: return f"{v}.chunk_by({s.c('|a, b| a == b', '|a, b| a <= b', '|a, b| a + 1 == *b', '|_, _| false')})"
        return f"{v}." + s.c("iter()", "iter().copied()", f"iter().skip({n})", f"iter().rev().take({n})", "iter().chain(&[7, 8])", "iter().cloned().filter(|x| x % 2 == 1)", f"array_windows::<{max(n, 1)}>()", f"as_chunks::<{max(n, 1)}>().0.iter()")

    def of_list(s):
        v = "(" + s.list() + " as " + "[i32; 0])" if False else None
        x = s.list()
        lead = f"let mut v: Vec<i32> = vec![{s.items()}];"
        n, m = s.r.randrange(8), s.r.randrange(8)
        k = s.r.randrange(24)
        if k < 9: return f"{{ {lead} {s.ways(s.cut_list('v')).replace(chr(118) + '.iter().chain(&[7, 8])', 'v.iter().chain(&[7, 8])')}.to_owned() }}".replace(".to_owned() }", " }") if False else s.wrapped(s.ways(s.cut_list("V")))
        w = f"vec![{s.items()}]"
        if k < 12: return f"deep(&[{s.items()}])"
        if k < 16: # changed in place
            by = s.c(f"chunks_mut({s.c(1, 2, 3)})", f"rchunks_mut({s.c(1, 2, 3)})", f"chunks_exact_mut({s.c(1, 2, 3)})", f"split_mut({s.test()})", f"split_inclusive_mut({s.test()})", "chunk_by_mut(|a, b| a <= b)", f"rsplit_mut({s.test()})", f"splitn_mut(2, {s.test()})", f"rchunks_exact_mut(2)")
            return f"{{ {lead} for (i, c) in v.{by}{s.c('', '.rev()', '.skip(1)', '.step_by(2)')}.enumerate() {{ {s.c('c.reverse();', 'c.sort();', 'if let [a, .., b] = c { std::mem::swap(a, b); }', 'if let [a, rest @ ..] = c { *a += 10; rest.fill(i as i32); }', 'c.rotate_left(c.len() / 2);', 'for x in c.iter_mut() { *x += i as i32 * 10; }', 'match c { [] => {} [x] => *x = -1, [first @ .., last] => { *last = first.len() as i32; first.reverse(); } }')} }} v }}"
        do = s.c(f"v[{n}..{m}].to_vec()", f"v[{n}..].to_vec()", f"v[..={n}].len()", f"v[{n}]", f"v.get({n}..{m}).map(|x| x.len())", f"{{ v.copy_within({n}..{m}, 0); v }}", f"{{ v.rotate_{s.c('left', 'right')}({n}); v }}", f"{{ v.swap({n}, {m}); v }}", f"{{ let (a, b) = v.split_at_mut({n}); a.swap_with_slice(b); v }}",
            f"{{ let (a, b) = v.split_at_mut({n}); if let (Some(x), Some(y)) = (a.last_mut(), b.first_mut()) {{ std::mem::swap(x, y); }} v }}", f"{{ let d: Vec<i32> = v.drain({n}..{m}).collect(); (v, d) }}", f"{{ let d: Vec<i32> = v.drain(..{n}).rev().take(1).collect(); (v, d) }}", f"{{ let d: Vec<i32> = v.splice({n}..{m}, [9, 9, 9]).collect(); (v, d) }}", f"{{ let d = v.split_off({n}); (v, d) }}",
            f"{{ v.dedup(); v }}", f"{{ v.dedup_by_key(|x| *x / 2); v }}", f"{{ v.retain({s.test()}); v }}", f"{{ v.sort(); (v.binary_search(&{n}), v.partition_point(|x| *x < {n})) }}", f"{{ v.sort_by(|a, b| b.cmp(a)); v.binary_search_by(|x| {n}.cmp(x)).is_ok() }}", f"{{ v.insert({n}, 9); v }}", f"{{ v.remove({n}); v }}", f"{{ v.swap_remove({n}); v }}", f"{{ v.truncate({n}); v.resize({m}, 5); v }}",
            f"(v.first_chunk::<2>().copied(), v.last_chunk::<3>().copied(), v.split_first(), v.split_last()) == (None, None, None, None)", f"(v.starts_with(&[{s.items()}]), v.ends_with(&[{n}]), v.strip_prefix(&[{n}]).is_some())", f"{{ v.extend_from_within({n}..); v }}", f"{{ let e: Vec<i32> = v.extract_if(.., |x| *x % 2 == 0).collect(); (v, e) }}", f"v.iter().rposition({s.test().replace('|x| *x', '|&x| x').replace('|x|', '|&x|')})", f"[&v[..], &[{s.items()}]].concat()", f"[v.clone(), v].join(&{n})", f"{{ v[{s.c(f'{n}..', f'..{n}')}].fill(7); v }}",
            f"v.repeat({s.small()})", f"{{ let [a, b, ..] = v[..] else {{ return -1 }}; a * 10 + b }}", f"if let [a, rest @ .., b] = &v[..] {{ (rest.len() as i32, a - b) }} else {{ (-1, 0) }}", f"{{ let q: VecDeque<i32> = v.into_iter().collect(); q.range({n}..{m}).copied().collect::<Vec<_>>() }}", f"v.iter().max_by_key(|x| (**x - 3).abs())" + ".copied()", f"v.first_chunk::<2>().map(|[a, b]| a * b)")
        return f"{{ {lead} {do} }}"

    # What borrows from the list has to be printed before that is gone.
    def wrapped(s, e): return "format!(\"{:?}\", " + e.replace("V.", f"vec![{s.items()}].", 1) + ")" if e.count("V.") == 1 else "{ let v = vec![" + s.items() + "]; format!(\"{:?}\", " + e.replace("V.", "v.") + ") }"

    def prog(s):
        lines = "".join(f'    println!("{i} {{:?}}", panic::catch_unwind(|| {{ {s.of_text() if s.yes(.5) else s.of_list()} }}).map_err(|e| e.downcast::<String>().map(|s| *s).or_else(|e| e.downcast::<&str>().map(|s| s.to_string())).unwrap()));\n' for i in range(90))
        return HEAD + "fn main() {\n    panic::set_hook(Box::new(|_| {}));\n" + lines + "}\n"
