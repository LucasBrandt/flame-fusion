# Working on Verneuil

`README.md` says what it does. This says how it is put together, and how to change it safely.

## The rule

A program that compiles must behave as it does under rustc: same output, same panics, same exit
code, same drop order. If something cannot be done right, reject it with an error that says why.
A wrong answer is worse than a rejection, and "Ruby is different here" is not a reason for either.

The generated Ruby should look like something a person would write wherever the program allows it.
Machinery (cells, drop glue, borrow counting, capacity) is emitted only when the program can tell.

## The pipeline

| File | Job |
|---|---|
| `bin/verneuil-cargo` | Packages: Cargo.toml, features, versions, downloads, build scripts. Hand-written Ruby. Writes a plan. |
| `src/crates.rs` | The crates of one program: reads the plan, answers `cfg`, reads attributes. |
| `src/lexer.rs` | Tokens. Each carries a hygiene `mark`, and the crate it was written in. |
| `src/expand.rs` | One crate's files into one token stream: `mod x;`, cfg, macros that write items. |
| `src/modules.rs` | Before parsing: finds every `mod` and `use`, resolves paths to full names, across crates. |
| `src/macros.rs` | `macro_rules!`, on tokens. |
| `src/bridge.rs` | Procedural macros: starts the compiled macro crate as a Ruby process and talks to it. |
| `src/parser.rs`, `src/ast.rs` | The tree. |
| `src/prelude.rs` | Reads `std.rsi` with the same parser, a method only once its name comes up. |
| `src/infer.rs` | Type inference and trait resolution (`Cx`). Questions it cannot answer yet wait in `Pending`. |
| `src/consteval.rs` | Constants that types are made of, `const fn`s included, worked out before there are types. |
| `src/program.rs` | Which generic instances exist, what they are called, how classes are assembled. |
| `src/codegen.rs` | Expressions, statements, patterns, drops, closures (`Gen`). |
| `src/bounds.rs` | What numbers can be at a place in a function, from conditions, ranges and types: which sums need no check for overflow, which indices none for being there. |
| `src/options.rs` | Options that nobody ever sees whole (`if let Some(x) = m.get(k)`, `*m.entry(k).or_insert(0) += 1`), done without making one. |
| `src/copies.rs` | Copy structs that are only read by whoever they are lent to, so that no copy is made. |
| `src/tokens.rs` | `stringify!`: tokens back to text. |
| `src/pretty.rs` | What `assert!` says has failed: rustc prints its syntax tree, not the tokens, and breaks long lines. |
| `src/layout.rs` | Sizes, alignments, offsets and niches of types, by rustc's own rules. |
| `src/memory.rs`, `runtime/memory.rb` | Pointers, places and bytes, for programs that look at memory. |
| `src/typename.rs` | What `type_name` calls things. |
| `src/names.rs` | Rust names to Ruby names that collide with nothing. |
| `src/std.rsi` | The standard library: signatures, each with the Ruby it becomes. Its header explains the template letters. |
| `src/std/*.rs` | The parts of std that are Rust themselves, and `src/library.rs`, which picks the files a program needs. |
| `src/trim.rs` | Leaves out what the program cannot reach of all the Ruby below. |
| `runtime/rust.rb` | The Ruby those templates call. |
| `runtime/growth.rb` | Included if a program asks for a capacity: how much room std's collections make. |
| `runtime/drops.rb` | Included if a library call throws droppable things away: `list.tidy.clear`. |
| `runtime/orders.rb` | Included if a type compares in ways of its own: a `lt` or `ne`, a `clone_from`, or a PartialOrd that differs from its Ord. |
| `runtime/btree.rb` | Included if comparing keys of a BTreeMap or BTreeSet can be noticed (`src/loud.rs` decides): keeps the shape of std's tree next to the sorted keys, so the same keys are compared in the same order. |
| `runtime/iters.rb` | Included if the program prints an iterator with `{:?}`. `is_printable` in codegen lets only those through whose make-up is known down to the source; `iter_name` has std's names. |
| `runtime/sort.rb` | Included if somebody could tell how std sorts: driftsort, ipnsort and select, step by step. |

Things worth knowing before you start:

- A method in `std.rsi` goes on one line, or it costs every program time: see `src/prelude.rs`. `VERNEUIL_MISSED=1`
  prints the names that made the compiler start over; those it looks for itself belong in `ASKED`. It also says
  why a program was compiled a second time. `src/` itself should never be.
- `src/std/` is real Rust, compiled along with the program and only as far as the program reaches.
  A file there is used if the program (or another such file) says `name::` or `use std::name`. Its
  types are called `std::Duration` inside the compiler and `Std::Duration` in Ruby. A fn with
  `#[rb("..")]` and no body is a template as in `std.rsi`; that is how these files reach Ruby, mostly
  `Rust::Sys` in `runtime/os.rb`, which is only included when something mentions it. Prefer this over
  Ruby for anything with traits, generics, drops or derived impls: the compiler already gets those
  right. The real std's source is in the `rust-src` component; read it for messages and edge cases.
- std's traits from there (Read, Write, ...) only offer methods to programs that import them.
- A template may mention an argument twice, not at all, or out of order: `Gen::settled` then puts what is not
  just a name or a literal into variables first. A block in a template must not rely on names like `x` being
  free for arguments either; it sees to that too.
- std.rsi files methods more broadly than Rust does (all of `Int`, any `Vec<T>`, any iterator) and knows unstable
  ones. If a trait of the program has a method by that name, `Cx::gives_way` and `lacks` in infer.rs say where
  rustc would not have found std's; add to them along with such a method.
- A library function that might throw values away has to be listed in `src/discards.rs`, or `dev/check`
  complains and programs with destructors cannot use it. Raw memory is exempt.
- Operands that own something wait in variables while a later one might still panic or return
  (`Gen::guarded`); arguments a library call may refuse do the same (`Gen::may_refuse`).
- std's iterators behave differently when folded than when asked for `next`, and a range shows it:
  adapters in the runtime have `each` (a loop), `fold_each`, `try_each` (anything that may stop
  early) and `back_each`. Implement the ones the Rust adapter overrides.
- `library::makers` lists the types with destructors, so that programs without them stay plain.
- Nothing in the generated code says where a panic comes from. The line `Rust.places` near its end maps
  the calls that can panic to places in the Rust, and the runtime looks there when there is a panic
  (`Rust.panic_place`), or when somebody calls `Location::caller()`. While code is still text, a marker
  character stands before each such call; `src/places.rs` puts them in and takes them out. So never
  compare generated text as a whole, or measure it, without `plain()`. Code that writes a call by hand
  gets its marker from `Gen::sited` afterwards, or places it itself with `self.sites.plant()`.
- std functions that are not `#[track_caller]` in the real std blame a line in there. `#[at("..")]` in
  `std.rsi` and `src/std/` says which; in the runtime, `Rust.panic_in(place, message)`. These lines are
  those of the rustc that `Rust::STD_SOURCE` names; `tests/panic_std*.rs` notice when they move.
- `x.i32` checks a result and knows no more than that it failed; so does `Rust.assert(x)`. What to say
  about it (`attempt to add with overflow`) is also in the table.

- A macro crate is compiled first, by `bin/verneuil-cargo`, to a program that serves its macros
  (`src/std/proc_macro.rs`, which is also the `proc_macro` crate), and kept in the cache by a hash of
  everything that went into it. The plan names that program instead of the source. Tokens are numbered
  as they are sent, and come back by number, so lines, files and hygiene stay in the compiler.
- What `bin/verneuil-cargo` keeps: macros by a hash, and what the build scripts of crates from crates.io said, in the cache, for
  every package (so nothing in there may depend on where a package is: their plans have no `root`); a program and the scripts of
  the package itself in `target/verneuil`, with a `.stamp` of what they came from. The compiler tells it with `--notes FILE` which
  files and variables it looked at, so whatever reads another one while compiling has to say `note_used`. `tests/rebuild.rb` checks
  that everything that changed is noticed. Build scripts and macro crates are compiled side by side, each in a thread (`Plan#task`).
- What macros see is exact, because they can print it: `Tok.raw` and `Tok.gap` keep the spelling and
  spacing, brackets with the suffix `~` are groups nobody wrote, and `~0` are the ones only procedural
  macros get to see (`macros::EXACT`).
  Known to differ from rustc: the later characters of `+=` and friends have the span of the first;
  `to_string` of a stream nobody touched writes doc comments as `#[doc = ..]`; `{:?}` of a Span makes up
  its byte range; a derive of std's above an attribute macro is still there for the macro to see; a
  call_site token has the edition of the caller; None groups around single tokens get lost when one
  `macro_rules!` passes them to the next.
- `Tok.whole` on the first token of what a macro matched as `$e:expr`, `$t:ty` and so on says how many tokens belong
  to it. Another macro sees all of them as one, and never as the `1` or `i32` that they look like.
- A macro that another macro wrote has marks on its tokens already; what it writes gets a new mark whose parent is the
  old one (`mark_parents`), so a variable is called `x#3#7`. `Cx::meanings` lists what such a name can stand for.

- Every generic function is inferred and generated once per set of concrete types. Identical results
  are merged. Names are placeholders (`\u{1}N\u{2}` and friends) until the end.
- `Kind::InPlace` types (structs, Vec, String) are mutated through the object itself. `Kind::Value`
  types (numbers, enums, Option) need a cell for `&mut`: `Rust::Ref`, `FieldRef`, `IndexRef`, `Cell`.
  Library methods that hand out such cells have a `_ref` twin in the runtime (`iter_mut` /
  `iter_mut_ref`), picked by `$M` or by default naming.
- Chars are Ruby Symbols. Tuples are `Tuple < Array`. A unit enum variant is a constant.
- Box and Arc are only there for the checker. A `Box<T>` is `Con("Box", [T])` around the T, an `Arc<T>`
  the same around an Rc, and `shallow`, `full` and `con_name` see through both, because in Ruby there
  is nothing to see. Where a program can tell (an impl for `Box<T>`, `type_name`, `Any`), ask `own`,
  `full_own` or `exact`, and `is_own`. A type that went through `shallow` has forgotten its Box, so
  pass the original on.
- `con_name` is for asking what something is once it is known to be bare. To compare types, or to look
  for an impl, use the whole type: `&A`, `A`, `Box<A>` and `Rc<A>` can each have an impl of their own, and
  taking the wrong one is silent. `is_dyn` is a trait object itself, not something that leads to one.
- Two instances of a generic type that generate the same text share a class. Those that do not get names
  of their own from `args_label`, which numbers what would otherwise read the same.
- What a program adds to `[T]` goes on `Rust::Slice` as well (`Rust::OnSlices`): part of a list is an
  object of its own, and calling a method on a copy of it would lose the changes.
- `fn f() -> impl Shape`, where Shape is the program's, has one more type parameter, `impl#ret0`, which the caller
  does not choose: `Pending::Reveal` waits until it is clear which instance of f is meant, and then
  `Cx::reveal` checks its body to see what comes out. Until then the caller has a variable that remembers its bounds
  (`Cx::opaque`), and those can say what methods, arguments and associated types there are (`vouched`).
  An `impl Iterator`, `impl Fn` or an `impl` of another of std's traits is still what `dyn` would be.
- `M::Output<T>`, a generic associated type, is a `Ty::Proj` whose owner is `gat~<M, T>`. Worked out, it leaves a tag
  `gat~N` on the type, so that the T can still be found where the answer, `()` say, has none.
- Low mode (`cx.low`) is for programs that look at memory: raw pointers used as such, unions,
  transmute, size_of, addresses, C strings, type names. `is_low` in the parser decides from the
  tokens, and code generation can still ask for it with `wants_low`, which starts over. Then a raw
  pointer is a `Rust::Ptr` (a `Mem` and an offset), `Rust::T` has a descriptor for every type
  involved, and more marks like Box's stay on types (`dynfn`, `fnitem`, `closure`). References have
  no address until something needs one: that type then goes into `placed`. Everybody who asks for something in `placed`
  goes through `is_known`, for a question about the text of the function being written, or `has_placed`, for anything
  that is kept or seen by others (`for_all`). If nobody has asked before it is wanted, nothing is lost. The functions that
  got a wrong answer are written again (`Gen::mend`), and only if that is not enough the whole program is. In `std.rsi`, `#[low("..")]` is the template for this mode and `#[cfg(low)]` hides an
  item from all others. `verneuil --low x.rs` forces it, and every test should survive that.
- The compiler compiles itself, so `src/` may only use Rust that Verneuil supports. `dev/land`
  tells you if you slip. Error reporting is `die(line, message)`: one error, then exit.
- All crates of a program share one namespace of full names. The program's own items keep short
  names; a dependency's start with its crate's name, and are compiled only if something uses them.
- `Cx::edition(expr id)` is the edition of the crate an expression comes from. It decides about temporaries
  in the tail of a block and in `if let`, what closures capture, and arrays and boxed slices as iterators.
- Whether a copy may share its insides is up to `Cx::dup_parts`: `None` copies everything, `"false"` nothing,
  and a list says which parts. What is behind a reference is always shared.
- A `line` says which file it is in too: print it with `file_of` and `line_in_file`.
- Everything `{}` and `{:?}` print goes through `Rust::Formatter` in the runtime, a port of core::fmt.
  `write!` is a plain interpolated string unless the program could tell (`Gen::streams`: it has its
  own `fmt::Write`, or makes a `fmt::Error`); then it is `Rust::Arguments[..]`, printed piece by piece.
- Ruby's Unicode tables are older than rustc's, and differ between Rubies. `dev/unicode` prints the
  corrections kept in `runtime/rust.rb`; run it when rustc or the supported Rubies change.
- Most missing std methods are one line in `std.rsi` plus, sometimes, a Ruby method. Look at the
  neighbours first. Only write the special case in `codegen.rs` if a template cannot say it.

- stdout is written line by line, as Rust does it (`$stdout.sync`, and `Rust::ByLine` for programs that print unfinished
  lines): whoever reads along, or has stderr in the same place, can tell. Signals end a program without unwinding
  (`Rust.end_by`), and a `println!` that nobody can read any more is a panic.
- What `io::copy` and a few others do by specialization is an impl for the type next to one for every `T` (`Poured`, `Filled`):
  here the more particular one wins.
- `assert!` shows its condition as rustc's pretty printer writes it, whatever the source looks like: `expr_text` in `src/tokens.rs`.

## Writing for the runtime

A program only gets the part of `runtime/*.rb` that it can reach, and what can be reached is decided by
names alone: `src/trim.rs` says how. A method stays if its name comes up in anything else that stays, as
`x.name`, `name` or `:name`, whoever `x` is, so ordinary code needs no thought. What does:

- Indentation is the structure. A class, a `def` or a statement starts at the indentation of what is
  around it plus two, and ends at the next thing there. Comments are indented like the code.
- A method's name that is put together while running (`:"#{op}_all"`) has to be spelled out in a comment
  in the same method or statement: `# names: add_all, sub_all`. Passing a `:name` around is fine.
- Statements in the body of a class or module always come with it, and bring what they mention. Prefer a
  method. A constant only comes if somebody mentions it, unless a function of the class makes it.
- `Rust` is only ever followed by `.name` or `::Name`. A module may be mixed into it.
- `Thing.finish if defined?(Thing)` is for what only matters to programs that have a `Thing` anyway.
- Something Ruby itself calls, without a word in our code, has to be in `HOOKS` there; a class of Ruby's
  own that the runtime adds to for the first time, in `CORE`.

`dev/reach` checks this with Ruby's own parser: that every piece is where `src/trim.rs` thinks it is and
mentions what it thinks. `dev/reach tests/json.rs` checks a whole program: that nothing in it asks for
something that was left out. `--full-runtime`, or `VERNEUIL_FULL_RUNTIME=1`, leaves nothing out; the
program must do the same.

A pointer to a function (`fn(i32) -> i32`) is `Con("fnptr", [Fn])`, so that one in a field is copied and not moved; a
closure, or a type parameter that stands for one, is a bare `Fn`. The mark is not part of what a type is: ask `identity` before
comparing or naming types at run time. An `impl Trait` that a function returns is a `dyn Trait` here; its default methods that
are generic or take `self`, which no trait object has, are compiled for it into the trait's module (`is_generic_default`).

What else types carry:

- In low mode every closure has a type of its own, `Con("closure", [Fn, "@c12x3"])`: the expression 12 in body 3, where a
  body is a function with its type arguments (`Cx::number_body`). `src/captures.rs` works out what each holds, by rustc's
  rules (upvar.rs), so that it has a size; where those leave a doubt it says so, and nobody gets a size. The `F` of an
  `F: Fn()` starts as a closure with an open second part. Two closures that share a variable have become pointers.
- All of std's iterators are one type, `Iter<Item>`. Only if the program has one trait for several of them does a third
  argument say which one it is (`Cx::iter_kinds`, `with_kind`). Where that was lost, `Gen::instance` refuses.
- A `Tag` on a type says which type parameter it was, and with that what is promised of it: a method of `T: Shape` is
  Shape's even if the type has one of that name itself. What gives back a `Self` has to keep the tag (`names_self`); losing it
  takes the wrong method without a word.
- `struct Buffer<N: Length<T>> { data: N::Array }`: `Cx::with_traits` notes at the declaration whose `Array` that is. Once N is
  a type, a projection without its trait is a guess.
- An impl is found by the trait's name and not only by the method's: `std_trait_with(name)` says which of std's traits has it.
- `x.into()` where several impls fit waits in `turned` until the function has been checked; then the first one that gives what is wanted is taken.
- `Gen::inside(question, t, ..)` looks for something anywhere in a type, and remembers the answer by the question's name: two
  questions must not share one.

In memory: `is_placed(t)` means that a reference to a `t` is a cell and not the value, because somebody wants its address. What
std lends of such a type has to be a cell too: the `_mut` twin of a method makes one (`twin` in `Gen::method`). Something not written
yet is `blank`, or nil for an Rc, a Box or a function; writing through a reference to it has to find its way back, or stop.
`Rust::Pthread` stands in for C's `pthread_*` functions, since a lock taken by C would stop all of Ruby's threads.

## Checking

Working on it needs cargo and rustc (with `rust-src`) and Ruby 3.4.6 and 4.0.6; using it needs only Ruby.

- `dev/check [names]` builds natively and runs `tests/`. A second or two; run it all the time.
- `dev/self` checks that the compiler still compiles itself.
- `dev/docs [path parts]` runs the standard library's own documentation examples and compares with
  rustc. `dev/docs vec/mod.rs` prints each failure; `dev/docs -s vec/mod.rs:123` shows the example.
  `dev/docs.failing` is the list of what does not pass yet.
- `dev/ui [path parts]` does the same with rustc's own test suite, the programs of `tests/ui` that run:
  every corner of the language, and none of it written with us in mind. `dev/ui.failing` lists what fails.
  These lists only shrink: what counts is the one on main where the branch left it, and `-u` names a test that
  works there instead of adding it. If rustc's tests are not on this machine, `dev/land` says that it ran without.
- `dev/libtests [name parts]` does it with the library's own tests, coretests, alloctests and `std/tests`, one
  `#[test]` at a time, macros that make tests included: whether it passes and what it prints has to be what rustc's
  build does. Little finds wrong answers in the library as fast. `dev/libtests.failing` is its list. Of 4961 tests
  stable Rust builds 3260: `dev/prune.rb` takes the rest out, item by item, and `dev/libtests -k core` says
  what and why. (`STAND_INS` there replaces unstable helpers that are only the way to a test.) Dozens of tests make one
  program, `target/libtests/core/part0.rb`, which takes `cargo test`'s arguments: `--exact name --nocapture`.
- A build plan may name tests, `only path::of::test`, a line for each; all others are not even parsed.
- `dev/called [programs]` runs programs with the whole runtime and checks that every method that was
  called, by Ruby itself included, is still there in the runtime they normally get.
- `dev/programs/check [-r] [names]` runs programs that use serde, clap, regex and others from crates.io, and
  compares stdout, stderr and exit code with what cargo's did (`--expect` writes that down). `-r` hosts the
  compiler in Ruby, as users have it: minutes instead of seconds. `dev/land` runs those whose crates are on this
  machine already, and refuses if one goes wrong that `dev/programs/failing` does not list. To add
  one: write the package with its Cargo.lock, then `dev/programs/check --expect NAME`, which also brings its crates to the
  cache that all checkouts share. A landing downloads nothing, and says NOT RUN of what lacks crates.
  One that is not right yet is added all the same, and named in `dev/programs/failing`; nothing that main has may be added there.
- A compiler that never ends is mostly making instances without end, not slow: print what `Gen::instance` is asked for.
  What Ruby calls by name (`RUNTIME_TRAITS`) is compiled as soon as a type appears, so a method there that makes a larger
  type of its own kind goes on forever. That is why `{:x}` and its like wait until somebody formats so (`formats_as`).
- An error in a generic function says for which types it was compiled, and who asked: `VERNEUIL_TRAIL=1`
  shows all of the way there.
- `dev/crates [names]` runs the test suites of the crates in `dev/crates.list` and compares with
  `cargo test`, test by test; `NAME-VERSION.ruby` in `target/crates` has the output, and a name on the command line
  lists what fails. A test gets 15 seconds of processor time, a program full of tests 240; what that cuts short is
  counted apart from what fails. `dev/crates.scores` keeps the last score of each crate, and which tests fail: it is
  not part of `dev/land`, so commit it with what changed it. This is where most real bugs were found: reduce what
  fails to a program of ten lines, and that goes into `tests/`.
- `tests/run` loads the compiler once and forks for each program (`tests/hosted.rb`), which is much quicker than
  starting it each time and does the same; a few programs start it the ordinary way. `--full-too` runs each program
  with the whole runtime as well.
- Scripts that start test programs share a limit on how many run at once, across all checkouts:
  `Slots.hold { }` from `tests/slots.rb`, once per job and never nested. A landing goes first: it takes all slots
  but a few as they come free, and keeps them until it is over. Whoever waits does so in line, with
  the files kept open: forty processes that opened them a hundred times a second to look kept three cores busy.
- Nothing they start runs forever: `Limit.run` and `Limit.both` in `tests/limit.rb` instead of `Open3`. What takes
  too long fails by name, with a backtrace of each of its threads. Mostly it is not a deadlock but a wrong value
  met while dropping: every `ensure` on the way out starts the next round, and nothing short of SIGKILL ends that.
  By hand: `RUBYOPT=-r$PWD/tests/where.rb ruby x.rb`, then `kill -USR2`.
- How often is ordinary Rust right at the first try? Two batches of 40 new programs each (std only, 150 to 500 lines),
  written without looking at `tests/`, on 29 December 2026: 33 right, 4 wrong and 3 rejected; then, after those were dealt
  with, 35 right, 4 wrong (each a crash of the Ruby, none a silent wrong answer) and 1 rejected. What found something is
  `tests/fresh_*.rs`; the second batch and its score as recorded are in the history ("Second batch of 40 fresh programs"). What
  both batches found most is types that inference left open. Repeat it with new programs; those are used up.
- The same for programs with crates: 31 new ones, each around one to three popular crates that `dev/programs` did not have
  yet, written before any of them was tried, on 29 December 2026: 9 right at the first try, 3 wrong, 19 not compiled. Now
  all are right and in `dev/programs`. Few of the causes had to do with one crate:
  impls chosen by the name of a method and not by its trait, projections left standing in a type, two mechanisms for
  dropping that did not know of each other.
- `dev/breadth/check [names]` is the measure for crates nobody here had looked at: a program of ten to forty lines around the main
  entry point of each of the 150 most downloaded libraries that neither `dev/crates` nor `dev/programs` covers. First score, on
  29 December 2026: 89 right, 14 wrong, 47 rejected. `dev/breadth/scores` has the last one, with the first reason of each;
  `dev/land` does not run it, so commit that file with what changed it. `--expect` asks cargo. Never change a program because of
  what comes out here.
- `dev/wild [names]` does it with programs by other people, from GitHub: `dev/wild.list` says which, at which commit, and by
  what rule they were chosen; none of their source is in this repository. First score, 29 December 2026: std only 14 of 14
  right; with crates 3 of 5, and 2 wrong (Ruby itself crashed, and `rand` was a thousand times too slow). It runs strangers'
  code without a sandbox: read all of a program before adding it, and ask the owner before adding more.
- An object must never get an instance variable per item, address or key: Ruby 4.0 crashes at around 100000. `Mem.at_key`.
- Only one Ruby thread runs at a time, for up to a tenth of a second. What waits by looking again and again has to let the
  others go (`Thread.pass`), as `Mutex#lock` does now and then, and `while !ready.load(..) {}`.
  `loop { if ready.load(..) { break } }` does not yet.
- `VERNEUIL_UNSETTLED=1 verneuil x.rs` names type parameters of the program's functions that inference left open. rustc
  knows them all, and here they become `()`: that can be a wrong answer. Calls that never return (`|| panic!()`) are
  named too, and a few more; else it is a bug, whether or not the output is right.
- `dev/fuzz order|drops|panics|numbers FROM TO` makes random programs, one per seed, and compares with rustc: who sees which
  change in which order, what is dropped when, the same with a panic at every point in turn, arithmetic and casts. Run a few hundred of each with new seeds after
  changes to codegen, and after bringing branches together. Needs python3.
- `dev/layouts [count [seed]]` compares the layouts of random types with rustc's. Run it after a new
  rustc: layouts are not promised to stay the same.
- `dev/widths` asks rustc how wide each character is and writes `src/widths.rs`: the column of a panic counts
  that, `column!()` counts characters. Run it when rustc changes.
- `dev/expect names` writes down what the real rustc's binaries print, for `tests/run` to compare with; for a test
  that main has already only with `--again`, because a new test may have been given an old one's name.
- `dev/reach` checks that leaving out most of the runtime is safe; see above.
- `dev/shake names [seed]` gives the variables of all tests names that the generated Ruby likes for itself, and
  `dev/shake modes` adds something to each that switches the compiler to another way of doing things (drops,
  capacities, size_hint, loud orders, memory, printed iterators). What they print must stay the same. Half a
  minute each; run them after touching templates or the parts of the runtime that only some programs get. A
  template that assigns or takes a block parameter needs `free_name`, `self.temp()` or `|x; local|`.
- `dev/speed/run [names]` measures the programs we make: a dozen that loop, index, hash and follow pointers, in
  instructions. `--keep` writes `dev/speed/last`; commit it with what made them faster. A check may only go where
  `src/bounds.rs` can prove it needless; `dev/fuzz bounds` makes programs at the edges of what numbers can hold.
  Programs switch YJIT on by themselves where Ruby has it (`Rust.quicken`).
- `dev/budget` checks that the compiler is still quick when it runs as Ruby, which is how it is used. It counts
  instructions, which come out the same on a busy machine, and its large program is our own source as it was at one
  commit: only a slower compiler makes the number grow. The limits in it only go down.
  Text that is not all ASCII is much slower to cut up, `match` on plain values without guards much faster than any other.
  `dev/profile tests/hello.rs` shows where the time goes, `-r -l` by line of the compiler, `-a` which
  lines make the most objects. What makes Ruby slow is mostly copying: look at a type before cloning it.
- `dev/land` rebases your branch on main, then works in a copy of it (`target/clean`), so you can go on
  editing. It regenerates `bin/verneuil`, runs everything on both Rubies, checks the compiler still
  reproduces itself, and fast-forwards main. It refuses if any documentation example that used to
  pass no longer does. All checks run side by side, and it says how long each took. What fails is shown at once, and
  the next landing starts then; the rest of the checks still run, so that you see everything there is to fix.

New behaviour gets a program in `tests/`. Write it, and let `dev/expect name` ask the real rustc what
it prints (`tests/name.out`, and `tests/name.err` for stderr); never write those by hand. `// exit: N`
on the first line if it should not exit 0; `tests/name.in` is stdin. A Cargo package goes in
`tests/packages/`, with what `cargo run` prints in `run.out` and `run.err` (`dev/expect` again), the
sorted `test ... ok` lines of `cargo test` in `test.out`, and the first error of every binary that must
not compile in `fail.out`; no network. The documentation examples are easy ones, so also try the feature
the way an awkward user would: through generics, trait objects, closures, `&mut`, and with values that
have a `Drop`.

`bin/verneuil`, `dev/docs.failing` and `dev/ui.failing` are generated. Do not commit them; `dev/land` does, by amending your last commit.

### Copies of enums, and of what closures capture

An enum value is shared between "copies", because nothing usually changes one in place. A `&mut` to its payload does (`if let Some(x) = &mut o { *x = 1 }`). `poke` notes such types and `is_poked` the ones that were copied without copying; a type that is both sends the program through a second pass in which its copies are real.

A `move` closure takes what it mentions as arguments of an outer lambda (`own_captures`). Structs, arrays and tuples that are Copy are copied there; a Copy field of something else goes along as `x.part(copy: [..])`. `async` blocks do the same, and the body of an async closure takes only the arguments (`Takes`).

What a closure takes along since 2021 is worked out by `taken_parts` (the paths) and `taken_whole` (what it owns and drops):
fields, and what patterns name (`pattern_parts`). `_` takes nothing; a binding or a literal takes its place; a pattern is
followed into structs, tuples and enums of one variant, while a second variant or `#[non_exhaustive]` takes all of it. A path
stops at an `Rc`, a `Box` or a reference: that is taken, not what is behind it, even if only a number in there is read.
An async closure lends what it has to its future (`Rust.lending`); used up, it goes with that. A future nobody polled drops
the arguments of its `async fn`, first one first.

### Strings as keys, and comparisons that do not add up

Ruby keeps a frozen copy of a String that becomes a key of a Hash or a member of a Set. Whatever leaves one for good
goes through `thaw`: `into_iter`, `into_keys`, `drain_all`, `remove_entry`, `take_item`, not `iter` and `keys`.

`sort_by(|a, b| a.partial_cmp(b).unwrap_or(Equal))` with a NaN, or an Ord written like that, is no order, and what std
makes of it depends on which items it compares. `Gen::is_doubtful` finds comparisons that might be like that. Ruby's
sort does those, too, as long as `consistent?` finds the result beyond doubt; else runtime/sort.rb goes std's way.

A closure without `move` gets its own of what it moves (`moved_in`), if it may outlive the call it is given to: a `while` or `loop` body has the same Ruby variables on every pass.

### Memory that is looked at in two ways

- `Mem#alias_of` lays a union or a `MaybeUninit` over something that has a type of its own; such a memory is `laid_over`, and
  what is written into it has to reach the cell below: never replace its slots.
- An object made from the bytes of something else and given out frozen cannot be changed through that pointer. A `FrozenError`
  is therefore Verneuil's own limit and no panic: `run_main` says so.
- `Mem#numbers` is the short way for pointers into a list or a text of plain numbers. Whatever makes such a memory more than
  its list (`@over`, more slots, a ring) has to show there.
- A reference to a number is a cell where its type is `placed`, but the keys of a map never are. So patterns and templates
  take either (`Rust.deref`), and an impl for `&T` with such a T lives in `Rust::Cellular`.
- The program's own `Index` gives such a cell as well; `whole_place` says that the place is wanted, not what is there.

`src/std/arch.rs` has the NEON instructions that crates use without asking (every aarch64 has them), one lane after
another. Those it lacks are refused by name when they are reached.

### Order of evaluation

Ruby looks at a place before the value that goes into it, Rust after. `disturbs` says whether working out an expression might change a variable: anything with a `&mut` (or something that holds one, or a closure) in its hands might. Then the value goes into a `tmp_` first. For numbers `a += b` works out `b` first; for everything else, a `T` in a generic function included, `a`.

In a template `$0` or `$1` may come up twice: `fill` puts what is not a mere name into a variable. Rust code that writes an operand twice has to do the same (`is_steady`).

A cell over a variable (`Rust::Ref.new(-> { x }, ..)`) is about the Ruby variable, so a later `let x` gets another name (`keep_name`).

### Chapters of the Rust reference

Probed with small programs that do something visible in every operand (`tests/reference_*`), and with a panic at each point
in turn (`tests/panics_everywhere_*`; their `all` runs a closure once for everything that happens in it):

- [x] expressions: operands, calls, structs, arrays, assignments, `match`, `if let` chains, loops, labels, `?`
- [x] patterns; statements; closures; destructors: scopes, temporaries, what extends them, partial moves, panics in `drop`
- [x] const evaluation; type coercions; traits: objects, associated items, operators
- [x] items: generics, macros by example, modules, unions; types: layout, function pointers, `impl Trait`

### Known differences from rustc

Each with a program that shows it. Take one out when it is fixed.

- An item of a list that was reached by `get` and not by a pointer or `&list[i]` does not know what it is part of, so its
  address, or that of something in it, is not one within the list: `&w.get(1).unwrap().x as *const u8 as usize` minus
  `w.as_ptr() as usize` (slab's `key_of`). `Rust.linked` is how it could, but goes through the whole list.
- `stringify!($i($i))` with an `$i:ident` lacks the space in `a (a)`; an empty `$v:vis` in front of something prints one
  space less.
- A repetition in a macro stops where one more token shows that it has to; rustc looks at all ways at once.
- `stringify!` through nested `macro_rules!` spaces some things as rustc does not (`- 1` and `< i8 > :: MIN` there), and
  never breaks lines, which rustc does in long expressions.
- Of an iterator over a consumed Vec, `v.into_iter().map(f).zip(shorter)` calls `f` once more in std when it finds
  the other side at its end; here only if the items are not Copy or the program clones iterators.
- `println!("{:?} {}", cell, cell.borrow_mut())` shows `<borrowed>` in std, the value here: a borrow that nobody
  else could notice is not recorded.
- In a program that looks at memory, `let p = o` with an `Option` of a Copy closure moves it if anything in the program has a
  destructor (`dev/shake modes low`: closures_in_options; reference_cells is another one).
- `--low` programs: `[vec![1], vec![2]].join(&[7, 8][..])` puts the separator in as one item. Silent.
- `write!(w, "{:05.1}", 2.25)` with a `fmt::Write` of the program's own: std first writes an empty sign, we do not.
- A BTreeMap that became empty does not refuse `range(5..1)`; std's still has a root, and does.
- `sort_by(|a, _| ..)`, which looks at one side only: another order than std's.
- `&"日本語"[1..=9]` panics with another message.
- Comparing an `Rc<T>` with its clone calls `eq` even if `T: Eq`; std sees that they are the same.
- `Location::caller()` in a constant is `<unknown>`. A `#[track_caller]` function as a `dyn Fn` sees its own line there and not
  one of `core/src/ops/function.rs`.
- The size of a future, and of a closure whose parts are not known, is made up (`Cx::layout_of`, `made_up`). Crates ask for it to
  decide between keeping one in place and in a Box (tokio), and any answer does as long as it is always the same; so a dependency gets one,
  while the program itself is refused. A crate that prints such a size, or hands it on to be printed, prints another than rustc's.
- `TypeId` and `Any` see no difference between function and object types that differ only in lifetimes.
- A closure that never returns, `|| panic!()`, returns `()` to `type_name` and not `!`. An alias that is called like a primitive
  type is ignored.
- `flat_map` over arrays does not know its exact `size_hint`; `[(); usize::MAX]` has no `windows` or `chunks`.
- A pointer to a list of another type of the same size, such as `*mut bool` into a `[u8]`, copies values and not bytes.
- Procedural macros: a doc comment in a `TokenStream` prints as `#[doc = r" x"]`, in rustc as `/// x`; and two streams put
  together (`a.extend(b)`) print with a space where they meet, in rustc without.
- On macOS the system refuses `set_read_timeout` on a socket whose other end is gone (EINVAL); here a timeout is kept in Ruby, so
  it is Ok. And a program started with `>&-` on Linux still finds a broken pipe there, where Rust has put `/dev/null` (`Rust.deaf?`).
- Backtraces list Ruby's frames. Which ones rustc has depends on what was inlined, and std promises nothing about them.
- A crate's own `overflow-checks` holds for its own arithmetic, but not for what it calls of std (`iter.sum()`). In an optimized
  build rustc inlines small functions into other crates, where the setting of those counts.
- Two `&0u8` in a program are two places; rustc has one.
- A key's own `cmp` or destructor that panics while a BTreeMap or BTreeSet is collected or a BinaryHeap made from a Vec: which
  of the others are dropped, and in which order, is not as in std.
- An array that a pattern takes apart (`let [x, _] = a;`) is dropped back to front by rustc wherever that has not happened yet,
  say because something panicked before; here front to back.
- `&1 as &dyn Q` where `impl Q for <dyn Q as Mirror>::Assoc` is i32's, for `dev/ui`'s ambiguity-vtable-segfault dyn's.
