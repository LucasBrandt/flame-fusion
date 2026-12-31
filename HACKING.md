# Working on Flame Fusion

`README.md` says what it does. This says how it is put together, and how to change it safely.

## The rule

A program that compiles must behave as it does under rustc: same output, same panics, same exit
code, same drop order. If something cannot be done right, reject it with an error that says why.
A wrong answer is worse than a rejection, and "Ruby is different here" is not a reason for either.

The generated Ruby should look like something a person would write wherever the program allows it.
Machinery (cells, drop glue, borrow counting, capacity) is emitted only when the program can tell.

## The pipeline

A program is read into one tree (all crates of it), its types are declared, and then functions are compiled one by one, starting
at `main`: `Cx` infers the types of a body, `Gen` writes it as Ruby text, and whatever functions, types and constants that
mentions go into a queue. Names stay placeholders until all is written; then what came out the same is merged, and what is
left gets its name. Last comes the part of the runtime that the program can reach.

| File | Job |
|---|---|
| `bin/fuse-cargo.rb` | Packages: Cargo.toml, features, versions, downloads, build scripts. Hand-written Ruby. Writes a plan. `bin/fuse-cargo` starts it. |
| `src/main.rs` | Options, the order of the steps, and which parts of the runtime a program gets. |
| `src/crates.rs` | The crates of one program: reads the plan, answers `cfg`, reads attributes. |
| `src/lexer.rs`, `src/tokens.rs` | Tokens. Each carries a hygiene `mark`, and the crate it was written in. And back to text, for `stringify!`. |
| `src/expand.rs` | One crate's files into one token stream: `mod x;`, cfg, macros that write items. |
| `src/derived.rs` | Derives as source, for a struct that an attribute macro below them turns into something else. |
| `src/modules.rs` | Before parsing: finds every `mod` and `use`, resolves paths to full names, across crates. |
| `src/macros.rs`, `src/bridge.rs` | `macro_rules!`, on tokens; procedural macros: starts the compiled macro crate as a Ruby process and talks to it. |
| `src/parser.rs`, `src/ast.rs` | The tree. |
| `src/pretty.rs` | What `assert!` says has failed: rustc prints its syntax tree, not the tokens, and breaks long lines. |
| `src/std.rsi`, `src/prelude.rs` | The standard library: signatures, each with the Ruby it becomes. Its header explains the template letters. Read with the same parser, a method only once its name comes up. |
| `src/std/*.rs`, `src/library.rs` | The parts of std that are Rust themselves, and what picks the files a program needs. |
| `src/types.rs` | What can be said of a `Ty` by itself: marks, names, what is inside. |
| `src/infer.rs`, `src/infer/` | Type inference and trait resolution (`Cx`). `declare` reads declarations and lowers types, `traits` says what implements what, `unify` is about variables, `lookup` finds the method that is meant, `check`, `exprs`, `calls` and `methods` go through a body. Questions it cannot answer yet wait in `pending`. |
| `src/select.rs`, `src/facts.rs` | Which impl of several it is, and what a type parameter promises; which of std's types implement what. |
| `src/between.rs`, `src/having.rs` | Which of std's types have a trait: with a parameter (`From<T>`, `Add<T>`, by hand), and without (written by `dev/having`). |
| `src/consteval.rs` | Constants that types are made of, `const fn`s included, worked out before there are types. A `&mut` is the place it leads to (`Val::Mut`), and functions share one list of variables for that. It sees values and not types: what a type parameter is, it asks the checker (`src/infer/constants.rs`). |
| `src/program.rs` | Which generic instances exist, what they are called, how classes are assembled. |
| `src/codegen.rs`, `src/codegen/` | Functions, expressions (`Gen`). `survey` looks at the whole program first; `blocks` has scopes and statements, `drops` dropping and copying, `patterns` matches, `values` coercions, `assign` places and the cells that `&mut` needs, `ops` operators and conversions, `text` formatting, `compares` comparing, sorting and hashing; then `closures`, `calls` and `methods`. |
| `src/findings.rs` | What only shows while compiling and changes what is written already. |
| `src/bounds.rs` | What numbers can be at a place in a function, from conditions, ranges and types: which sums need no check for overflow, which indices none for being there. |
| `src/options.rs`, `src/copies.rs` | Options that nobody ever sees whole (`if let Some(x) = m.get(k)`), done without making one; Copy structs that are only read by whoever they are lent to, so that no copy is made. |
| `src/cuts.rs` | What patterns have taken out of an array by the time it is dropped, whichever way control went. |
| `src/questions.rs` | What the patterns of a `match` ask, and in which order: rustc's decision tree, for the two around it. |
| `src/leaks.rs` | What rustc takes for empty where a variable is dropped, though a raw pointer may have filled it: that is not dropped. |
| `src/captures.rs` | What closures hold, by rustc's rules: for their code, and for programs that ask how large they are. |
| `src/layout.rs`, `src/memory.rs` | Sizes, alignments, offsets and niches of types, by rustc's own rules; pointers, places and bytes, for programs that look at memory. |
| `src/melt.rs` | Works out what only turns numbers around, through unions and closures, on the finished Ruby of the functions. |
| `src/places.rs` | Where in the Rust a panic comes from. |
| `src/heap.rs` | Programs whose global allocator wants to be asked: what may be compiled then. |
| `src/loud.rs`, `src/discards.rs` | Whether a comparison does more than compare; which library functions might throw values away. |
| `src/names.rs`, `src/typename.rs` | Rust names to Ruby names that collide with nothing; what `type_name` calls things. |
| `src/lifetimes.rs` | Which lifetimes of a function type or trait object its own `for<..>` binds, for programs that can tell by them which type it is. |
| `src/unicode.rs` | What a name may be made of, and that `é` is one name in both spellings (NFC). Its tables, `src/unicode.txt`, are written by `dev/unicode`. |
| `src/trim.rs` | Leaves out what the program cannot reach of all the Ruby below. |
| `runtime/rust.rb` | The Ruby that the templates of std.rsi call. The other files there come along if a program needs them: |
| `memory`, `os`, `test` | Raw pointers; files, processes and sockets; the tests of `--test`. |
| `growth`, `drops`, `orders` | Capacities, if somebody asks; library calls that throw droppable things away (`list.tidy.clear`); types that compare in ways of their own: a `lt` or `ne`, or a PartialOrd that differs from its Ord. |
| `cells` | Where in std a RefCell in use says no, if the runtime clones it in passing: `Rust.blame`. |
| `refresh` | `clone_from`, where that is more than a new clone in the place of the old one and somebody can tell. |
| `selves` | A list compared with itself, item by item, if some order may not say `Equal` then, can be heard or panics (`Gen::odd_order`). |
| `sort`, `btree` | If somebody could tell how std sorts (driftsort, ipnsort and select, step by step), or which keys a BTreeMap compares: that keeps the shape of std's tree next to the sorted keys. |
| `iters` | Printing iterators with `{:?}`: `is_printable` lets only those through whose make-up is known down to the source. |
| `heap` | What a panic has a global allocator give, if there is one that wants to be asked (`src/heap.rs`). |

The compiler compiles itself, so `src/` may only use Rust that Flame Fusion supports, and it is mostly run as Ruby: `dev/budget`. A
program must always come out the same, so nothing that shows may go by the order of a HashMap. Errors are `die(line, message)`:
one, then exit. A `line` says which file it is in too: print it with `file_of` and `line_in_file`.

What makes the compiler slow as Ruby, by what it cost in December 2026: a `match` on an enum asks for one class after the other, so
the variants that come most often stand first (`Path`, `Method`, `Field`, `Str` of expressions, `Con` of types), and before a guard; a
variable that has to be dropped puts `begin/ensure` around its whole function, so what is decided early is decided in a function
without one; a `mem::replace` or `take` that is no plain assignment in the Ruby goes through a cell.

### Compiled once more

Some things only show while compiling, such as that somebody wants the address of an i32, prints an iterator or changes an enum
from the inside. They go into `Gen::found`. Whoever asks there is written down: a function that asked too early is written
again (`Gen::mend`), and if that is not enough the whole program is. So ask `is_known` for the text of the function being
written, and `is_known_for_all` (or anything, inside of `for_all`) for what is kept or seen by others; never keep an
answer and hand it to somebody who did not ask. That a program looks at memory at all (`wants_low`) always starts over.
A length or const argument like `[u8; size_of_result(make)]` needs types while nobody can work any out, since something else is being checked. Then the
program starts over as well (`Cx::ask`), and `Cx::infer_wanted` has the checker look at the bodies of such constants before anything else, what they need first.
In the evaluator, only what `says_type` and the arguments of a path say of a type parameter is certain; whatever else a value looks like is a guess, and to
use it as a type is `Stop::Unsaid`.
`FLAME_FUSION_MISSED=1` prints why a program was compiled again, and names of std that were looked up late; `src/` itself should never
be, and names that the compiler looks for itself belong in `ASKED`.

## Types

- Types carry marks: `Con("Box", [T])` is a T to nearly everybody, because in Ruby there is nothing to see. `mark_of` in
  `src/types.rs` says what each mark means, and everything that looks through them goes by it: `strip`, `peel`, `con_name`, `shallow`
  and `full` see through all, `own` and `full_own` keep those with impls of their own (Box, Arc), `exact` and `exact_ty` keep
  everything. A type that went through `shallow` has forgotten its Box, so pass the original on. Low mode has more
  marks: `dynfn`, `fnitem`, `closure`, `given`.
- `con_name` is for asking what something is once it is known to be bare. To compare types, or to look
  for an impl, use the whole type: `&A`, `A`, `Box<A>` and `Rc<A>` can each have an impl of their own, and
  taking the wrong one is silent. `is_dyn` is a trait object itself, not something that leads to one.
- A pointer to a function (`fn(i32) -> i32`) is `Con("fnptr", [Fn])`, so that one in a field is copied and not moved; a
  closure, or a type parameter that stands for one, is a bare `Fn`. The mark is not part of what a type is: ask `identity` before
  comparing or naming types at run time. An `impl Trait` that a function returns is a `dyn Trait` here; its default methods that
  are generic or take `self`, which no trait object has, are compiled for it into the trait's module (`is_generic_default`).
- Some types are one here, because hardly any program can tell: `*const T` and `*mut T`, `fn` and `unsafe fn`, functions and trait objects
  with other lifetimes, a `dyn Fn` and a `dyn FnMut`, all iterators, the two `Ordering`s. Whoever finds that this one can (`TypeId`, `type_name`,
  a cast to `dyn Any`, `{:?}` of a PhantomData) calls `finer(NAMED)`; then everything is read and compiled once more, in low mode, and types say
  more about themselves: `*ptr<T, const>`, a function's result is an `of~<R, unsafe extern C, ~lifetimes>`, a `dyn Iterator` is an `object<Iter<T>, its name>`,
  futures and functions have the number of what they come from. `finer(APART)` is one step further: two impls for what looks like one type
  do different things, and so `Pin`, `also` (`dyn Error + Send`) and `atomic` become marks with impls of their own, like Box.
  `--named` and `--apart` force it, and every test that survives `--low` survives both (two do not: `impls_side_by_side_2`, `refused_places`). New knowledge about types that most programs cannot see belongs there: it costs
  nobody else anything.
- Which lifetimes a function type or trait object binds follows rustc's rules for what was left out, in arguments, results, aliases and behind
  references (`src/lifetimes.rs`). `dev/fuzz types` compares names and identities of random types; run it after every change there.
- `!` is `Ty::Param("!")`. A variable that only something that never returns has been put into is in `Cx::nevers`, and becomes one in low mode.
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
- Of `impl Tr<A> for S` and `impl Tr<B> for S` one may have a method that the other leaves to the trait. Then the call goes to the trait's
  declaration, and `close` finds the impl once the arguments are known: `beside_default`.
- `into_iter` of a program's own iterator (or a `&mut` to one), and `I::IntoIter`, are that iterator itself (`Cx::iterates_itself`), not an `Iter<Item>`.
- An impl is found by the trait's name and not only by the method's: `std_trait_with(name)` says which of std's traits has it.
- std's `SyncView<T>` and `AssertUnwindSafe<T>` are marks, and `{:?}` refuses to print one inside of something (`refuse_shapeless`). `LazyCell` and
  `LazyLock` are one type, `Lazy`, with a mark for which it was; only `default()` asks. What `pin!(x)` makes is a `Pin`: `Pin<&T>` and `Pin<&mut T>`
  each have methods of their own, and what they lack is looked for in the T (`has_pins_own`).
- What a `Pin` has itself comes before what is pinned has by that name: `has_pins_own` for `as_ref`, `get_mut` and so on, `pinned_place` for `set`. By path,
  `std_own` finds what std's type has before a program's `impl Link for Arc<Io>` is asked. What a wanted `Rev<IntoIter<[T; 16]>>` is around tells the
  chain before `.rev()` its types (`wrapped_by`), for the adapters that `iter_ty` lists. `touch_all` makes no `poll` for types with more than two `&` around
  an argument, or an `Either` of pins would get one `&mut` more each time, without end: whoever calls it, or makes an object of it, has it made.
  A type of the program's that leads to a Pin or a Box gives what those have (`search_method`), and `is_pins` is the same for programs with a trait that has such a name.
- `Ref`, `RefMut`, `PeekMut` and the guards of locks are types of their own (`is_guard`), with impls of their own, and one class in Ruby, `Rust::Guard`. A pointer to one is to the guard
  or to what it leads to, and to a lock or what is in it: `Ptr.itself?` compares what is in what with the type's name. It has a
  `v` as a cell has, so a trait object of the guard itself is put in a cell first (`VTable::is_guard`), and `Rust.on`, which looks for the innermost
  thing, is `Rust.within` for their methods. In a program where nothing but guards is dropped, one that goes into a trait object, a closure, an iterator or an Rc says so
  (`Gen::keep_guard`), or nobody would give it back. A `dyn Deref` is one of those, an Rc or so; what the program has of that kind is refused.
- `Error::description` is `description!` in Ruby: many a struct has a field of that name, and whatever `Rust::Struct` defines hides a field's reader.
- A `dyn Future` made of a value, an enum, is a `Rust::Placed`: its `poll` wants the place, which the enum itself cannot say. Everything else that has a `poll` is its own object.
- `x.into()` where several impls fit waits in `turned` until enough is known of what comes out (`solve_turned`), which may only be a pattern
  it is matched with; at the end of the function the first one that fits is taken. An associated type waits as well
  (`Pending::Assoc`) while an argument of its trait is open and more than one impl could be meant.
- `let f = IntoIterator::into_iter;` becomes `|x| x.into_iter()`, and only once it is known what `f` is called with (`Pending::Spelled`; for `AsRef::as_ref` what comes
  out counts too). `<T as IntoIterator>::into_iter(x)` is `x.into_iter()` for an x that is told to be a T (`called_on`). Where a path names a
  trait, methods of that name that are of no trait or another one are out of the question (`Cx::only_named`, `of_std`).
- A number whose type is open has a trait of the program's only if some impl for a number (or for any `T`) is there (`number_could`): with
  `impl Get for &i64` alone, `6.get()` borrows the 6. And an `impl Deref for Bar<u8>` that is the only one says what `Bar(0)` is (`step_into`).
- What an `impl Trait` is that was made out of numbers of open type, nobody knows before the function's end. The methods its bounds promise
  do for that (`promised_by_std`); else the numbers have to be what they usually are, and `unify` stops if that turns out wrong (`assumed`).
- `!` is a variable that fits anywhere. Only in a program with an `impl Tr for !` is it a type too, `NEVER`, an enum without variants: the
  `!` of an `Option<!>` is then in `Cx::nevers`, and is bound to nothing else. What nothing else says is `!` as well after `f()?`, in an `if` or
  `match` with a branch that leaves, and of a `loop` without a `break`: `is_never` has to be told by whatever is made of a `return`.
- A type may have methods of its own called like those of std's traits. Generic code does not have them (`Cx::hides`, `is_only_bounds`), a method that
  takes `self` comes before one that takes `&self` (`passes_own`), and what the compiler calls by itself (`max`, `next`, `extend`, `finish`, ..) is
  asked of the trait: `Cx::callee` lists which trait has the name. A new name there needs its line.
- `impl Extend<Mine> for String`, and Sum, FromIterator and so on: std's own stays next to it, and the argument says whose it is (`lookup`, `std_way`,
  `pick`; `is_own_item` in the code generator).
- `x.name()` never means a function without a `self` (`Cx::dotted`), and operators need no trait in scope (`strict` is off for them).
- A program may have a trait or type with any name of std's. `Parser::meet` gives it a name of its own if the compiler goes by that name
  anywhere: whoever teaches the compiler another name of std's adds it there (`OPERATORS`, `GIVEN`, `FORMATS` in src/facts.rs).
- An answer that is given up on must not look like a no. `Cx::fits` stops with a message after 2000 bounds that follow from each other;
  when it said no after 40, an associated type quietly became a `()`.
- `let r: &dyn Shape = &x;` does not say that x is a `dyn Shape`, not even if nobody knows yet what it is: `check` unifies by `unify_as`, and the open
  type waits in `Cx::objects` until something else says more. Only what may be unsized (`T: ?Sized`) is the object itself, and what is left at the
  end, or asked for a method before that, is taken for such a one (`settle_object`). What is wanted of a loop or labelled block is wanted of each `break`.
- The type of a `match` or `if` without a wanted type is that of the first branch, unless a later one is what it leads to: `led_by_later`.
- `x.f()` where several of the program's impls have an `f` goes by `Cx::by_rule`, rustc's own search step by step: extend that, and
  not the guesses after it, which are for what std.rsi files differently. While it runs (`sealed`), a type parameter of the function at
  hand has nothing but what is promised of it. What an impl's `T` stands for has to be Sized unless it says `?Sized`: `bounds_hold`
  sees to that, for `str`, `[T]`, `dyn Tr` and for the parameters in `unsized_tags`. A Vec does not implement what `[T]` does.
- A method with `self: Box<Self>` or `self: Rc<Self>` is filed under Self, but only what is right in such a Box or Rc has it, and the Box itself
  never does (`with_self`). A Pin and an AssertUnwindSafe lead to what is in them: `past_pin`.
- To look for something inside a type or a pattern, use `has_inside`, `with_parts`, `Gen::leads_to` (through the fields of
  structs) and `Pat::has`. `Gen::remembered` keeps the answer by the name of the question: two questions must not share one.
- `fn f() -> impl Shape`, where Shape is the program's, has one more type parameter, `impl#ret0`, which the caller
  does not choose: `Pending::Reveal` waits until it is clear which instance of f is meant, and then
  `Cx::reveal` checks its body to see what comes out. Until then the caller has a variable that remembers its bounds
  (`Cx::opaque`), and those can say what methods, arguments and associated types there are (`vouched`).
  An `impl Iterator` that is all a function returns, an `impl Fn` or an `impl Future` is still what `dyn` would be.
- A function that calls itself and returns an `impl Trait` is read twice: first by `reveal`, where nothing is known of what the inner call gives but its
  bounds, and then with the answer. So whatever is done to a variable in `opaque` has to go by bounds alone (`by_bound`, `promised_target`, `promised_item`,
  `promised_by_std`), as rustc does it. If two functions call each other, the inner one may have to be asked again (`too_soon`).
  What `reveal` reads in between has all that `Cx` knows about one function put aside by `trade`: a new field of that kind has to be named there.
- What comes out of a T is often a T again, and only by its tag does it have T's methods and not those the type has itself: a copy (`still_promised`), a sum
  (`promised_output`), what it leads to (`promised_target`, `way_by_promises`). Whoever returns such a type without its tag takes the wrong method silently.
- A search for a method of a T, a `&T`, or what holds a T goes by what was promised, and never by what the real type has: `seal` notes the T that it has got to
  (`sealing`; `holding`, if that is in something like a `Box<T>`), and `is_sealed`, `may_be_promised` and `is_for_refs` then hide every impl that rustc could not see. If a second
  search without all that (`unsealed`) finds only a method of the program's own, the program is rejected: it must not get that method. Which of two
  promised traits gives the method goes by the kind of its `self` and by what the place is already (`promised_to`, `reach`), for std's traits as well (`std_promise`).
  What std has for an `Rc<T>` or a `&T` needs a promise about the T, too (`is_promised_inside`, `theirs`).
  `dev/fuzz whose` asks about all that: every method says whose it is, and the real types have others by the same names.
- Without a T, too, the order is rustc's (`contested_now`, `by_rule`): a `&V` finds std's `clone(&self)` before V's own `fn clone(self)` or `fn clone(&mut self)`
  (`after_std` has the names of such methods), and a number of which nobody knows the type the first trait that any number has (`by_every_number`).
- `M::Output<T>`, a generic associated type, is a `Ty::Proj` whose owner is `gat~<M, T>`. Worked out, it leaves a tag
  `gat~N` on the type, so that the T can still be found where the answer, `()` say, has none.
- Two instances of a generic type that generate the same text share a class. Those that do not get names
  of their own from `args_label`, which numbers what would otherwise read the same.
- All crates of a program share one namespace of full names. The program's own items keep short
  names; a dependency's start with its crate's name, and are compiled only if something uses them.

A type can be a thousand deep (`S<S<S<..>>>`), and then there are a thousand types. Whoever asks one of them something that it asks
the type inside keeps the answer (`proved`, `projected`, `worked_out`, `drop_memo`, `layouts`), by what `show` makes of the type, if `is_closed` says that it
is the same everywhere. Without that, work grows with the cube of the depth: tests/deep_types.rs has a kind of question each.
Names made of types are cut after 120 letters and get a number (`Gen::label`).

## Values

- `Kind::InPlace` types (structs, Vec, String) are mutated through the object itself. `Kind::Value`
  types (numbers, enums, Option) need a cell for `&mut`: `Rust::Ref`, `FieldRef`, `IndexRef`, `Cell`.
  Library methods that hand out such cells have a `_ref` twin in the runtime (`iter_mut` /
  `iter_mut_ref`), picked by `$M` or by default naming. `Ref::map` and the others of its kind are told by `$J` what is a cell: the runtime must
  not guess, since an Rc or a Cell in a struct looks like one. `Gen::behind` gives the place that an Rc, a guard and so on lead to.
- An object of another type can take the place of what is in a `Box<dyn Tr>` (or a `Box<dyn Future>`), so a `&mut` to such a Box is a cell, too, though
  the Box itself is nothing in Ruby and what is in it is changed in place. `Cx::full` strips every Box but this one, right behind a `&mut`: `lent`
  says what a `&mut` to a type leads to, `Gen::place_ty` the same for an expression that is written to, and `is_value` takes a `Box<dyn Tr>` for a
  value. From there to a `&mut dyn Tr`, the object itself, is one `.v` (`coerce`). Ask `kind(&self.place_ty(e))` and not `kind(&self.own_ty(e))` before
  writing something to `e`. `Struct#replace` refuses an object of another class. `dev/fuzz objects` after every change there.
- `in Con[n, args]` makes an array of all the fields each time (`deconstruct`), and costs four times as much as asking for the class and then for
  the fields (`n, args = t._0, t._1`). So a pattern that only names fields becomes that: `plain_fields`, `Gen::opened`.
- In `class Rust::Cow` `Owned` is that of the Cow, and not a `struct Owned` of the program's. Methods and `include`s that go into a class of the runtime's
  or into an enum with such a variant are written with `::Owned` (`unhide`, `has_names`).
- Chars are Ruby Symbols. Tuples are `Tuple < Array`. A unit enum variant is a constant.
- Whether a copy may share its insides is up to `Gen::dup_parts`: `None` copies everything, `"false"` nothing,
  and a list says which parts. A Symbol in it is the method to call, that of an `impl Clone for Box<dyn Tr>`: what is in the Box does not know of it.
  What is behind a reference is always shared.
- `clone_from` goes item by item in a Vec, an Option or a RefCell, and starts anew in a HashMap or a Pin. `Gen::refreshing` tells the runtime which
  it is, for each type inside (runtime/refresh.rb): how a clone is made, what the old one drops, and so on for what is in there.
- A Copy type may have a Clone of its own that can be heard. `deep_dup` is that one, `bit_dup` a copy, and `clones_itself` says that they differ;
  "it is Copy, so nobody can tell" is wrong for it, in iterators and closures as well. `dev/fuzz copies` has one.
- What a program adds to `[T]` goes on `Rust::Slice` as well (`Rust::OnSlices`): part of a list is an
  object of its own, and calling a method on a copy of it would lose the changes.
- `clone` of an enum gives the very same object if no pattern in the program changes such an enum from the inside (`Gen::changed_enums`) and
  there is nothing in it that could tell: no Rc, no Cell, no destructor, no `impl Clone` (`Gen::shares_clones`). The object remembers it
  (`Rust::SharedClones`), and who moves a part out of it copies that first: `n = n.deep_dup if t.shared?`, unless it only looks at n
  (`Gen::note_read`). A part that a pattern moves out through a tuple or another enum counts as a change. `dev/fuzz clones` after every change there.
- Copy values go without a copy where nobody is left to tell: at the only mention of a variable that has its value to itself, unless a loop, a closure or
  a guard stands between the two (`Gen::is_last_use`), and out of what a function of the program's has only just made (`Gen::is_made`). A parameter does not
  have its value to itself: a caller may have lent it (`lend_copies`). Nor does a clone that is shared, see above.
- An enum value is shared between "copies", because nothing usually changes one in place. A `&mut` to its payload does (`if let Some(x) = &mut o { *x = 1 }`). `poke` notes such types and `is_poked` the ones that were copied without copying; a type that is both sends the program through a second pass in which its copies are real.

- The temporaries of an operand go after all operands that wait (`Gen::guarded`), except where the expression itself is where temporaries end: a condition,
  a side of `&&`, the body of a closure, the end of a block since 2024 (`Gen::ends_here`). There each operand is followed by its own.
- Every mention of a `const` is a value of its own. It is copied (`Gen::is_new_each_time`) unless it is Copy, has nothing in it that can change, or is only
  looked at where it is mentioned (`Gen::only_looked_at`).
- rustc drops an array in pieces, the last one first (`b c d a`), where any of it may be gone by then: whichever way led there, and all ways that leave the
  function, or go on with a loop, are one (rustc's elaborate_drop.rs). The pieces are those of all patterns in the function. `src/cuts.rs` follows control through
  the body for that, with the walk that also finds what closures hold; `Gen::cuts_here` writes `x&.cut_at(..)` ahead of the drops, `Gen::way_out` notes
  that somebody left another way. Only functions with a `[a, ..]` in a pattern pay for it, and in low mode those with an `x = ..`.
- What counts as gone there is what rustc's MIR says: only parts that have something to drop, or are a `T` in a generic function; and what a
  pattern has ruled out on the way. For that `src/questions.rs` builds the same graph of tests as rustc (`match_candidates`), since in an arm only those
  tests count that lead to it. A first walk finds out whether anything is moved out of an array; most functions end with that.
- What a pattern has ruled out: after `if let Some(..) = v { return }` rustc takes the parts of the `Some` that are moved out of
  somewhere in the function for empty (MaybeInitializedPlaces). In safe programs only the order of an array's pieces shows that. With an `unsafe` block in
  the program (std's own do not count), somebody may have put something there through a pointer, and it is leaked: `src/leaks.rs` finds out what (`Leak`), in a second walk
  over functions that lend such a variable, and `Gen::leaks_here` writes `x = Rust.overlook(x, ..)` ahead of the drops. A generic function is judged
  as rustc does, once for all types (`is_open`). A part that only some ways move out has a flag at run time, as with rustc
  (`Leak::moved`): `moves_at` puts it up where the part leaves, `without` takes it down where something new comes. A panic may come from all that is dropped on the way, too (`Finder::within`, `litters`): one forgotten there loses what is
  still there, one too many only drops what rustc leaks. `dev/fuzz leaks` after changes there; safe programs must never lose anything by it.
- A `collect` into a Vec out of a Vec's `into_iter()` puts the new one where the old one is if the items fit (std's in_place_collect.rs). That shows
  if it panics half way: what is left goes after what was collected then, and before it otherwise. `Iter#in_place?` knows, `.fixed`, `.sized(..)` tell it
  about the source and `.anew`, `.fit(..)` about the result (`Gen::whose_room`, `Gen::anew`); sizes are only told to programs in which it matters (`"room"`).

Closures:

- A `move` closure takes what it mentions as arguments of an outer lambda (`own_captures`). Structs, arrays and tuples that are Copy are copied there; a Copy field of something else goes along as `x.part(copy: [..])`. `async` blocks do the same, and the body of an async closure takes only the arguments (`Takes`).
- What a closure or `async` block takes along is worked out by `Cx::captured` in `src/captures.rs`, by rustc's rules (upvar.rs) and in its order, which is
  that in which the parts are dropped. `Gen::takes_along` puts that together for each variable. `_` takes nothing; a pattern is
  followed into structs, tuples and enums of one variant, while a second variant or `#[non_exhaustive]` takes all of it. A path
  stops at an `Rc`, a `Box` or a reference: that is taken, not what is behind it, even if only a number in there is read. Of a type with a
  destructor only copies are taken. Before 2021 it is all of every variable that is mentioned.
- Without `move` that is only what the closure uses up. If it uses other parts of the same variable where they are, its own ones are put back in
  their places while it runs (`with_parts`): it runs only once. What such a closure has left is dropped at the end of its body, however it is
  called. A call of std's that consumes a closure ends it (`owns_code`: `Rust.using`, or `keeping` for an iterator); a `&f` is passed on as
  `f.method(:call)`, which owns nothing.
- An async closure lends what it has to its future (`Rust.lending`); used up, it goes with that. A future nobody polled drops
  the arguments of its `async fn`, first one first.

Order of evaluation, and who drops what:

- Ruby looks at a place before the value that goes into it, Rust after. `disturbs` says whether working out an expression might change a variable: anything with a `&mut` (or something that holds one, or a closure) in its hands might. Then the value goes into a `tmp_` first. For numbers `a += b` works out `b` first; for everything else, a `T` in a generic function included, `a`.
- In a template `$0` or `$1` may come up twice: `fill` puts what is not a mere name into a variable. Rust code that writes an operand twice has to do the same (`is_steady`).
- The value comes before the way to its place if that can fail (`h.w[7].0 = f()`): `Gen::can_fail`, `Gen::shows`.
- The temporaries of a condition belong to the scope around the `if` or `while` (`raise_temps`), because the condition itself may panic. In a chain,
  `if let A(x) = f() && g()`, what a pattern has taken is dropped if the rest does not hold: `drop_condition`.
- A variable that a `let` drops shares its Ruby name with no other (`Gen::dropped`): the `ensure` runs also if the `let` never got that far.
- A cell over a variable (`Rust::Ref.new(-> { x }, ..)`) is about the Ruby variable, so a later `let x` gets another name (`keep_name`).
- Operands that own something wait in variables while a later one might still panic or return
  (`Gen::guarded`); arguments a library call may refuse do the same (`Gen::may_refuse`).
- `Cx::edition(expr id)` is the edition of whoever wrote an expression. It decides about temporaries
  in the tail of a block and in `if let`, what closures capture, and arrays and boxed slices as iterators. See "Editions" below.

Comparisons:

- `impl PartialEq for &Dog`: Dog has none of its own then (rustc sees to that), so Dog's `==` in Ruby is this one, and lists, Options and derives find it.
  The same goes for PartialOrd, Ord, Hash, Display and Debug, for `&mut Dog`, `Box<Dog>` and `dyn Shape` (`Gen::is_lent`, `for_refs`). Refused is what one object cannot
  tell: two such impls, for `&Dog` and `&mut Dog`, say; one for a `&mut` to an enum; one for a `&E` where such a reference is a place with an address.
- `Gen::note_order` finds types whose Ord and PartialOrd may disagree, or can be heard: only `Some(self.cmp(other))`, or a `cmp` that unwraps a
  `partial_cmp` which always has an answer, makes them one. Then `runtime/orders.rb` goes std's way. A PartialOrd that is derived together with
  Ord, or after it, asks `cmp` (`BY_CMP`, `Rust::OneOrder`); one derived before it, or on a type with type parameters, goes through the fields.
  A LinkedList asks `eq` of its items and all other lists `ne`; inside of something else that cannot be told, and is refused if somebody wrote a `ne`.
- `ptr::eq(self, other)` in the `eq` of an enum: `==` on two that are somewhere passes the place on as `me` (`Gen::eq_in_place`). What compares them for
  the program (`contains`, a list's `==`, a derived one) has only the enums, and stops if both are the same object and nothing else tells.
- Items of two types, `[&Dog] == [Dog]`, are compared by a closure that asks the program's impl: `Gen::differ`, which has to see the references.
- Ruby keeps a frozen copy of a String that becomes a key of a Hash or a member of a Set. Whatever leaves one for good
  goes through `thaw`: `into_iter`, `into_keys`, `drain_all`, `remove_entry`, `take_item`, not `iter` and `keys`.
- `sort_by(|a, b| a.partial_cmp(b).unwrap_or(Equal))` with a NaN, or an Ord written like that, is no order, and what std
  makes of it depends on which items it compares. `Gen::is_doubtful` finds comparisons that might be like that. Ruby's
  sort does those, too, as long as `consistent?` finds the result beyond doubt; else runtime/sort.rb goes std's way.

## Programs that look at memory

Low mode (`cx.low`) is for raw pointers used as such, unions, transmute, size_of, addresses, C strings, type names. `is_low` in the
parser decides from the tokens, and code generation can still ask for it. Then a raw pointer is a `Rust::Ptr` (a `Mem` and an
offset), and `Rust::T` has a descriptor for every type involved. References have no address until something needs one: that type is
then `placed`. In `std.rsi`, `#[low("..")]` is the template for this mode and `#[cfg(low)]` hides an item from all others.
`fuse --low x.rs` forces it, and every test should survive that.

- `dev/modes --low` runs all of `tests/` that way, the packages with their macros and build scripts too (`tests/package.rb`, as `tests/run` does), and `FLAME_FUSION_FLAGS=--low dev/fuzz KIND` random programs.
- A method for `&T` where a `&i32` is a place lives in `Rust::Cellular`, with `_at` to its name, because a number can be asked for its own as well
  (`Gen::cell_types`). A `&self` that is a number or an enum comes without its place, until the method hands `self` on to somebody who might ask
  where that is (`hand_on_self`): then it takes a cell, as `&mut self` does.
- A pointer to a struct that ends in a slice knows the length; what it leads to is one object, with an array of that length (`StructType#with_count`).
  `Slice` over a `Ptr` is a window: what is read from it may be a copy, and whoever changes something inside of an item asks for `live_at`.
- A `&mut` to a number or an enum is a `Place`, which knows where in memory it is, only if somebody has to do with the memory of that type:
  a pointer is made from such a `&mut`, or something has a layout (`Rust::T`) with one in it. That is the finding `spot T` (`Gen::needs_spot`); else it is
  the cell of any other program, several times faster. A layout wants places for all that is in it, so do not ask for one (`type_ref`) without need.
- What lies in memory that nobody owns can be cut into bytes only if all of it is numbers and the like: `Mem#free?`. A place in something that has a
  String somewhere is written where it is.
- `is_placed(t)` means that a reference to a `t` is a cell and not the value, because somebody wants its address. What
  std lends of such a type has to be a cell too: the `_mut` twin of a method makes one (`twin` in `Gen::method`). Something not written
  yet is `blank`, or nil for an Rc, a Box or a function; writing through a reference to it has to find its way back, or stop.
  `Rust::Pthread` stands in for C's `pthread_*` functions, since a lock taken by C would stop all of Ruby's threads.
- A Box of a number or an enum is that number, wherever the Box would be. If a program asks where it is and moves the Box, it is compiled
  again (`keep_boxes`, `Cx::holds_boxes`): then `full` and `exact` say `kept box<T>` (`HELD`) for a Box of anything that is not an object
  to Ruby, and in the text that is a `Rust::Held`, a cell which the code treats like a `&mut T` (`step` opens it). The checker knows only Boxes, and its
  chains leave them out: `Gen::stops` puts them back in. `fuse --boxes x.rs` forces it, and every test should survive that, too.
  An `impl Clone for Box<Mine>` becomes a method of `Rust::Held`, where all other Boxes would find it, too: `only Mine, :deep_dup, ..` sees to that.
  So should random programs: `FLAME_FUSION_FLAGS=--boxes dev/fuzz impls 0 300`, and the same with `--low`, `--named` and `--apart`.
- An enum whose bytes are written one by one is `Garbled` while they are no value of it. A struct laid over something of another type with
  `&mut` has its fields where the bytes are (`StructType#through`). If it is numbers all through (`plain?`), a method of its own gets a copy, and what that
  changes is written back (`Through#on_copy`); what it lends of the copy becomes what is there instead (`lent`). The methods of any other are refused.
- `Box<T, A>` and `Vec<T, A>` with an allocator of the program's are `std::BoxIn` and `std::VecIn` in `src/std/alloc.rs`: plain Rust over raw memory, which
  asks the allocator when std does. All else is allocated by Ruby. In `fn f<A: Allocator>(v: Vec<u8, A>)` it is a `VecIn` for any A if the program or a crate
  has an allocator, and a Vec if not (`types::any_memory`); a plain Vec that goes there in such a program is rejected. So a `#[global_allocator]` that only passes on what it is asked is not asked at all
  (`has_say` in src/heap.rs).
- One that does more (counts, keeps a ledger, gives out odd addresses) has every `Vec` and `Box` of the program and its crates be such a `VecIn` or `BoxIn`
  (`Parser::with_given`), whose allocator `Given` in `src/std/heap.rs` asks the program's static, and so do the functions of `std::alloc`; everything is read once
  more for that. What std itself allocates in every program is there too, as measured on a Mac: 4, 64 and 544 bytes before `main`, 1024 and 64 for the
  first `println!`, 64 for the first `eprintln!`. All else that might allocate is refused, once types are known: `heap::check` lets through only what
  is known not to (`QUIET`), so a String, an Rc, a `Box<dyn Tr>`, `collect` or `sort` is an error that says so. To allow more, find out what std asks
  for, in which order (rustc's is the same from run to run, optimized or not), write it in Rust in those two files, and compare logs as
  `tests/allocator_that_logs.rs` does. A panic is told of by runtime/heap.rb: its text grows piece by piece, so in these programs `panic!` and the others hand
  over their `Rust::Arguments`, and std's own messages are cut up by `Heap::SPLIT`. What is not known (another message of std's, a backtrace, a second panic
  during the first) stops the program and says so. A String is `16 r32 r64` by capacity or its size, an Rc 16 more than its value, a HashMap its table, a thread three pieces.
- src/std/ says `T` where std says `T: ?Sized`. Where one impl is for `T` and another for `[T]`, the first has to say `T: Sized`.
- `Mem#alias_of` lays a union or a `MaybeUninit` over something that has a type of its own; such a memory is `laid_over`, and
  what is written into it has to reach the cell below: never replace its slots.
- `&Holder<Circle>` as a `&Holder<dyn Shape>` is a copy of the Holder's outside that ends in the object (`Rust.unsize`), and remembers whose it
  is and what that ends in: `OpenType` gets sizes and places from there, or by rustc's formula from the object itself.
  Methods that are compiled for `Holder<dyn Shape>` or `Holder<[u8]>` alone are added to such an object then (`Rust.widen`).
  Of a `&mut Holder<u8>` the Holder stays as it is, and the object is kept aside in it, with the field for its cell: whatever is compiled for a
  `Holder<dyn Shape>` asks for that (`Rust.tail`, `found`: `tails`).
- What std clones in passing says where: `Gen::clone_site`, `Gen::dup_block_at`, `Gen::cells` for what an iterator has to itself, and for `clone_from`
  the last part of what `Gen::refreshing` tells. The place itself comes from `clone_place`, for the innermost type around the RefCell.
- `fn boxed<T>(x: T) -> Box<Holder<T>>` where a `Box<Holder<[u8]>>` is wanted: T has to be Sized, so it does not come from there
  (`before_unsizing`), and what comes back is unsized. In src/std that needs a `T: Sized`, as above.
- runtime/zips.rb has std's two ways to zip. Whatever is `indexed?` (TrustedRandomAccess) is asked by number (`at`) and never moves on
  itself. So in programs that zip, an iterator that is only borrowed has to be `lend`ed (`lends_iters`), and one that becomes a
  `dyn Iterator` is `boxed`: std knows nothing of either. The type of the latter is an `Iter<T, boxed>`, so that `coerce` can tell.
- An object made from the bytes of something else and given out frozen cannot be changed through that pointer. A `FrozenError`
  is therefore Flame Fusion's own limit and no panic: `run_main` says so.
- What a union does with arrays of numbers (`Raw#turned`) goes by pack and unpack (`ArrayType#way_to`), without any memory. Where all of it only turns numbers around,
  on the way through closures and generic vector types (ppv-lite86, and so rand_chacha), `src/melt.rs` works it out bit by bit while compiling, on the finished Ruby.
- Capacities (runtime/growth.rb) cost next to nothing for lists that are filled one by one: `@caps` is one number then. Leaving them out of programs whose
  `size_hint`s only might tell was tried, and is not worth an analysis. How often itertools' tests draw random numbers is no fault of ours, either: they
  throw most cases away natively, too.
- `Mem#numbers` is the short way for pointers into a list or a text of plain numbers. Whatever makes such a memory more than
  its list (`@over`, more slots, a ring) has to show there.
- A reference to a number is a cell where its type is `placed`, but the keys of a map never are. So patterns and templates
  take either (`Rust.deref`), and an impl for `&T` with such a T lives in `Rust::Cellular`.
- The program's own `Index` gives such a cell as well; `whole_place` says that the place is wanted, not what is there.
- `src/std/arch.rs` has the NEON instructions that crates use without asking (every aarch64 has them). A register of
  integers is one number, and most instructions work on all its lanes at once, with the top bit of each lane kept apart
  so that nothing carries over; one of floats is an array. Those it lacks are refused by name when they are reached.
  Loads and stores are fast where `Ptr#row` finds a row of numbers. A `struct Tag(u8)` in such a row stays a number
  (`Type#sole`) while it is read and written whole; a `&mut` to one takes the row apart, and that is slow.
- Trait objects with the same table (`Rust::Dyn.of(number, x) { table }`) share one Ruby class, made when the first one is.
  At its end are the instructions that `asm!` may say (`asm_fadd_h` is `fadd` of three h registers): an `asm!` of nothing
  but these becomes a block that calls them (`Parser::instructions`); any other is refused when it is reached. So is one that
  reads what can be anything: an output nobody wrote, the upper half of a register that was given an i32 (it has bit 64 set).
- What a `static` in `__mod_init_func` or `.init_array` names runs before `main`, if it is the only one: of several, the linker has the order.

## The standard library

- Most missing std methods are one line in `std.rsi` plus, sometimes, a Ruby method. Look at the
  neighbours first. Only write the special case in `codegen.rs` if a template cannot say it.
- A method in `std.rsi` goes on one line, or it costs every program time: see `src/prelude.rs`.
- `src/std/` is real Rust, compiled along with the program and only as far as the program reaches.
  A file there is used if the program (or another such file) says `name::` or `use std::name`. Its
  types are called `std::Duration` inside the compiler and `Std::Duration` in Ruby. A fn with
  `#[rb("..")]` and no body is a template as in `std.rsi`; that is how these files reach Ruby, mostly
  `Rust::Sys` in `runtime/os.rb`, which is only included when something mentions it. Prefer this over
  Ruby for anything with traits, generics, drops or derived impls: the compiler already gets those
  right. The real std's source is in the `rust-src` component; read it for messages and edge cases.
- std's traits from there (Read, Write, ...) only offer methods to programs that import them.
- A method in there that the real type does not have is `pub(crate)`: then no program sees it, and one whose own trait has that name gets its own.
- Whoever goes into raw file descriptors (`AsRawFd`, `OwnedFd`) finds in `Rust::Sys::KNOWN` what Ruby had for that number: a socket's timeouts, and
  whether it waits. Ruby itself makes sockets non-blocking as it likes, so `fcntl` alone does not tell.
- What a Command's `pre_exec` does runs in a fork of Ruby (`fork_first`), and so does `uid` and `gid`; everything else goes through `Process.spawn`.
- A template may mention an argument twice, not at all, or out of order: `Gen::settled` then puts what is not
  just a name or a literal into variables first. A block in a template must not rely on names like `x` being
  free for arguments either; it sees to that too.
- std.rsi files methods more broadly than Rust does (all of `Int`, any `Vec<T>`, any iterator) and knows unstable ones and
  helpers of ours. Wherever a trait of the program has a method by a name that std has too (`Cx::search_contested`), `by_rule`
  goes through rustc's steps with std's methods in them: `theirs` is what std really has for exactly that type, by `gives_way`
  and `lacks` (inherent ones), `trait_behind` (which trait a method of std.rsi belongs to, "?" if none) and `std_has` (which
  types have that trait). Whoever adds a method that stable Rust does not have there, or has by a trait, says so in one of them.
  `tests/own_names_by_*.rs` are tables of whose method it is, for 60 types; the names come from comparing all of std.rsi with rustc.
  What std has and std.rsi does not say for that type is in `Cx::elsewhere` if some other place knows it (`deref`, `index`, a
  `Box<str>`'s `into_string`), and in `UNLEARNED` if none does: there the call is an error that says so, and never the program's
  method. Who teaches Flame Fusion such a method takes it out; only `Waker::as_ref` is left, whose LocalWaker nobody can name on stable. The table comes from rustc itself, which was asked about every `fn` with
  a `self` in rust-src (3000 names) for each of 338 types: `trait Own { fn NAME(&mut self) -> Mine; }`, an impl for the type, and
  `let r: Mine = x.NAME();` is an error where std's comes first. What takes `self` in std must do so in std.rsi, too: it decides.
- Which of std's iterators one is (`Cx::iter_kinds`: the third part of `Iter<T, _, slice::Iter>`) is only followed in programs that
  have a trait with a method that only some iterators have (`OF_SOME_ITERS`). `with_kind` knows it from the method that made the
  iterator, `kind_by_path` from a function. One without a kind is an `impl Iterator`, and has nothing but what all have.
- What is private in src/std is private to the program as well; what the library's own files need is `pub(crate)`.
- `Cx::compared` in src/facts.rs is which of std's types have a PartialEq or PartialOrd with another type. A derived one is with the type itself.
  `Cx::between` knows the other traits with a parameter, and `Cx::having` those without, out of a table that rustc fills in. A yes too many is silent:
  where two methods of one name are there, one behind a bound (`impl<T: Debug> Has<T>` before a trait's default), it takes the wrong one. What is left
  of those: which kind of Pin it is. Where a bound decides like that (`Cx::chosen_by`), types are told apart and iterators have their
  kinds; whether an `impl Fn` that a function returns is Clone or Send is refused there. (Of a closure in the same function rustc itself
  takes a yes for granted, and then complains.)
- A library function that might throw values away has to be listed in `src/discards.rs`, or `dev/check`
  complains and programs with destructors cannot use it. Raw memory is exempt.
- std's iterators behave differently when folded than when asked for `next`, and a range shows it:
  adapters in the runtime have `each` (a loop), `fold_each`, `try_each` (anything that may stop
  early) and `back_each`. Implement the ones the Rust adapter overrides.
- An iterator of the program's may have a `fold` of its own, or a `count`, `find`, .. (`WAYS` in src/program.rs), and std goes by it: `sum` and
  `map(f).max()` by its `fold`, but a Vec, a `&mut` or a Box around it by its `next`. `Gen::own_ways` says that there is one. Then such a type has
  an `iterated` (`iter_glue`) that makes a `Rust::OwnIter` (runtime/folds.rb), which knows what those are called; a `fold` is compiled once for all,
  for a `()`, as it cannot tell what it folds into. `lend`, `on_loan` (by_ref), `housed` (a `Box<T>`) and `boxed` (a `Box<dyn Iterator>`) say what is around it.
  Behind a trait object there is only `next`, `nth` and `size_hint` for std, also if the trait is the program's (`trait It: Iterator`): `Rust.iter(x).boxed`,
  and a range or an enum is stepped where it is (`Rust.dyn_iter`, `SteppedRange`, which shows in where `a..=b` is left).
  What Ruby could not find out is refused (`unseen_ways`): `ne` with an `eq` of its own, or a `sum` of its own behind an `impl Iterator`.
  Closures that own something, the adapters' and the one that `for_each` or `fold` gets, go into one that std drops before the iterator that it
  folds; which of them goes first depends on the adapter. runtime/closures.rb knows that, and is there only if some adapter is given such a closure
  (`"held closures"`). What makes one item at most (`Some(x)`, `once(x)`) is folded otherwise in a flat_map: `one_shot` in src/codegen/methods.rs. Where
  the expression does not say so, the program is compiled once more with iterators that have their kinds (`Cx::shots`, `one_at_most` in src/types.rs);
  for an `impl Iterator`, the function that returns it notes what it is (`Gen::note_shot`).
  In doubt, write all adapters times all consumers into one program and compare: that is how these were found.
- Everything `{}` and `{:?}` print goes through `Rust::Formatter` in the runtime, a port of core::fmt.
  `write!` is a plain interpolated string unless the program could tell (`Gen::streams`: it has its
  own `fmt::Write`, or makes a `fmt::Error`); then it is `Rust::Arguments[..]`, printed piece by piece.
- stdout is written line by line, as Rust does it (`$stdout.sync`, and `Rust::ByLine` for programs that print unfinished
  lines): whoever reads along, or has stderr in the same place, can tell. Signals end a program without unwinding
  (`Rust.end_by`), and a `println!` that nobody can read any more is a panic.
- What `io::copy` and a few others do by specialization is an impl for the type next to one for every `T` (`Poured`, `Filled`):
  here the more particular one wins.

## Panics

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

- A backtrace (`Rust.trace`) comes from Ruby's frames and that same table: the entry after a `def` has the function's name, the one
  after the `{` of a closure says which it is (`Gen::closure_braces`). A lambda without one was made by the compiler, and a block
  without one is a loop or so and part of the function around it. Closures get rustc's numbers (`number_closures`): those out of a
  macro call come after all the others. Only with `-g`, which fuse-cargo passes on for a debug profile, does every call have an
  entry; else a frame has no line, as in rustc.

## Packages and macros

- A macro crate is compiled first, by `bin/fuse-cargo`, to a program that serves its macros
  (`src/std/proc_macro.rs`, which is also the `proc_macro` crate), and kept in the cache by a hash of
  everything that went into it. The plan names that program instead of the source. Tokens are numbered
  as they are sent, and come back by number, so lines, files and hygiene stay in the compiler.
- What `bin/fuse-cargo` keeps: macros by a hash, and what the build scripts of crates from crates.io said, in the cache, for
  every package (so nothing in there may depend on where a package is: their plans have no `root`); a program and the scripts of
  the package itself in `target/flame-fusion`, with a `.stamp` of what they came from. The compiler tells it with `--notes FILE` which
  files and variables it read with `read_text`, `read_bytes` and `read_env` (nothing else may read any). `tests/rebuild.rb` checks
  that everything that changed is noticed. Build scripts and macro crates are compiled side by side, each in a thread (`Plan#task`).
- `$RUSTC` for build scripts is `bin/fuse-rustc` (and `$RUSTDOC` is `bin/fuse-rustdoc`), which knows its version and yes or no for a few snippets (`plain?`): autocfg asks
  whether there is a std, and crates leave half of themselves out if not. What a build script links (C or assembly, by the crate cc)
  is not there at run time: `Rust.ffi` finds what the process itself has, and fails loudly on anything else. C gets a copy of the memory that a
  pointer leads to, and of what the pointers in there lead to (`Foreigner`), so nothing that C keeps for later may be in it: locks, threads and
  keys of pthreads are Ruby's own (`Pthread`, `ThreadEnd`), a lock that is not among them is refused, and what `malloc` returns is
  memory like any other here (`CHeap`). C's errno is kept apart for programs that look at it (`LastError`). A struct itself, which Fiddle cannot pass, goes by way of libffi (`ByValue`). Whoever has called C ends by C's `exit`,
  which writes what C still has to print and calls what `atexit` was given.
- What macros see is exact, because they can print it: `Tok.raw` and `Tok.gap` keep the spelling and
  spacing, brackets with the suffix `~` are groups nobody wrote, and `~0` are the ones only procedural
  macros get to see (`macros::EXACT`).
  Known to differ from rustc: the later characters of `+=` and friends have the span of the first;
  `to_string` of a stream nobody touched writes doc comments as `#[doc = ..]`; `{:?}` of a Span makes up
  its byte range.
- A module in a function (`mod a { .. }`, `#[path = ".."] mod b;`) is walked, and its file read, only when the parser comes to its block and the macros on it
  have run (`Parser::block_items`): macros see `mod b;`. `look_ahead` has read those files once before, since what they mention of std and other crates
  has to be there before anything is parsed. Where a module's files are is a `Place`, whose number the `{` of a walked module carries as its suffix.
  In a block the way starts at the directory of the file (or inline module) around it: `fn f() { mod a { #[path = "b.rs"] mod b; } }` in `src/flat.rs` means `src/a/b.rs`.
- Which of several things of one name is meant, `src/modules.rs` says, by rustc's rules (`Modules::lookup`, `traits_in`). Each module has its names three
  times: types, values, macros. What it declares or imports by name, even for itself only, hides in that namespace what its own globs bring, from
  everybody. Of what is left, whoever imports gets only what they can see. That is a `scope`: 0 is everywhere, n is module n-1 and what is in it. An
  import has the narrower one of its own and the thing's; a tuple struct as a value that of its most private field. rustc goes in rounds: what a macro
  writes, or has a derive on it, comes `late`, and who had something else through a glob by then keeps it, unless they can see the late one. Two globs that
  bring two things make the name `name?`, an error for who uses it in that crate (others get the first). Of two traits of one name the first counts.
  First is what arrives first (`Modules::arrived`), and that also says how far the name is seen: when the import has its turn that is the first on the
  way, not the last, all in the order they are written; an import of what another import brings waits a round. A module counts as a type here.
  `dev/fuzz seen` after every change there.
- `Tok.whole` on the first token of what a macro matched as `$e:expr`, `$t:ty` and so on says how many tokens belong
  to it. Another macro sees all of them as one, and never as the `1` or `i32` that they look like: what kind of fragment it was is in
  `Tok.past` (`macros::KINDS`), and `may_be_given` says which kinds can start which.
  Of several fragments that begin with the same token `whole` is the longest; where the others end is in `Tok.past` too (`Tok::ends`).
- Of an expression or statement with attributes rustc keeps tokens that nobody wrote: `#[allow(a)] x` as a `$s:stmt` is `#[allow(a)] #[allow(a)] x` to
  `stringify!` and to procedural macros, and `#[a] x` in front of a comma is `#[a] x,`. `Parser::echo` has the rules, all of them found by trying.
- A `$s:stmt` is a statement of its own, with a semicolon after it or without: `Parser::block` puts one there.
- Which rule of a `macro_rules!` is taken: a fragment that cannot start at a token (`may_start`, rustc's lists) leaves the turn to the next rule; one that
  can has to parse, or that is an error in rustc. While fragments are measured (`Parser::dry`) the parser takes what rustc's parser takes, whether or not it
  means anything (`a + b` and `Some(u8)` are types), and makes nothing of it: `past_path`, `past_path_expr`. `dev/fuzz fragments` after every change there.
- A macro that another macro wrote has marks on its tokens already; what it writes gets a new mark whose parent is the
  old one (`mark_parents`), so a variable is called `x#3#7`. `Cx::meanings` lists what such a name can stand for.

### Editions

rustc asks each token for its edition, not the crate that is compiled: a macro from a crate of 2018 stays one of 2018 in a crate of 2024
(`tests/packages/mixed_editions`: macros of each edition, used in each). Which token it asks:

- A name or keyword (`async`, the `into_iter` of `x.into_iter()`), the `::` a path begins with, the first name of a `use`: itself, `Parser::edition`.
- An `if`, closure, block, `async` block or macro call: all of it, from its first token to its last, `Parser::edition_from`. Where one is the macro's and
  one the caller's, `joined` does as rustc's `Span::to`: the macro's, mostly, and what went in for a `$x` counts as the macro's if the other end is.
  `Tok.edition` remembers for that whose `$x` a token was, but only in programs whose crates are not all of one edition (`Modules::mixed`).
- What a macro writes that a macro wrote: the edition of the inner `macro_rules!` item, wherever its words come from (`Parser::settle`).
- The prelude (`TryInto` since 2021) is that of the crate.
- Whether `async`, `await`, `dyn`, `try` or `gen` is a word or a name: itself. `older_word` in `src/lexer.rs` makes a name of the first four where the
  file is of 2015, `r#async` with `raw` as it was written, so that nothing after it has to ask; the same for what a procedural macro answers. Only
  `dyn` can be both in 2015: `says_dyn` looks at what follows, as rustc does. A name is printed with `r#` if it needs one in the edition of
  whoever wrote it (`Modules::name_said`: `assert!`, `module_path!`, the names of tests).
- The tail of a block: the block's edition and not the tail's own, `new_tails`.

A trait method's parameter without a name needs no question: whoever may not leave it out has not.

## Writing for the runtime

Ruby reads and compiles all of a file before it does anything, and a program that needs a large stack has to start twice
(`Rust.run(deep: true)`). So one over 300 KB, the compiler first of all, is written below an `__END__`, with a few lines above
it that start it again (`RESTART` in `src/main.rs`): it is read once, and a Ruby that is too old for it says so. Whoever reads generated Ruby has to look there.
Any program that goes to a pipe instead of a file is, too (`PIPED`): Ruby keeps no text of what it reads from one, and a panic looks up where it was.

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
something that was left out. `--full-runtime`, or `FLAME_FUSION_FULL_RUNTIME=1`, leaves nothing out; the
program must do the same.

### Rubies with a JIT

Many a Ruby has YJIT, ours here since 30 December 2026 (`ruby --yjit -e 1` says). `Rust.quicken` switches it on, once a
method has been called as many times as the program has 100s of bytes. That was found by trying (CPU seconds, on macOS, Ruby 4.0.6):

| | without | after 300 calls | 3000 | 10000 | by size |
|---|---|---|---|---|---|
| `dev/speed`, 130 KB each | 4.1 | 2.3 | 2.3 | 2.4 | 2.3 |
| 20 test programs of crates, 300 KB to 3 MB | 69.8 | 41.6 | 40.8 | 41.6 | 40.6 |
| the compiler on `tests/json.rs`, 3.4 MB | 0.51 | 1.95 | 0.62 | 0.57 | 0.51 |
| the compiler on itself | 15.2 | 17.0 | 16.1 | 14.6 | 13.9 |

Half as many calls take the same time, but 3 % more instructions in the compiler (`dev/budget`), a quarter as many 8 %.

Compiling is what costs: every piece of a method, one for each way through it, is written on its own, and each time macOS has to make the memory
writable and executable again. The compiler has 80000 such pieces that are run ten thousand times. Loops count as calls, since they are blocks.
A landing takes 4 % less CPU time with it: it is mostly programs that are over before YJIT starts. Only the tests of crates gain, 15 to 20 %.

- To run anything with YJIT: put such a Ruby first in PATH, and `RUBYOPT="--yjit --yjit-call-threshold=1"` compiles all that runs at all. (Options after `ruby`
  get lost, because programs start themselves again.) `dev/libtests` clears the environment, so RUBYOPT has to go into its `ALONE`.
- On ARM, YJIT (3.3 to 4.0) ends the process with `[BUG] YJIT: panicked at ./yjit/src/asm/arm64/mod.rs` where it compiles a call of a method or block with more
  than about 480 local variables. `widened` in src/codegen.rs keeps it away from ours, by a call of `Rust.wide` that nothing ever reaches (`tests/many_variables.rs`).

## Checking

Working on it needs cargo and rustc (with `rust-src`) and Ruby 3.4.6 and 4.0.6; using it needs only Ruby. Every script says at
its top how it is called.

| | |
|---|---|
| `dev/check [names]` | Builds natively and runs `tests/`. A second or two; run it all the time. |
| `dev/expect names` | Writes down what rustc's binaries print, for `tests/run` to compare with. For a test that main has already only with `--again`: a new one may have been given an old one's name. |
| `dev/self` | Does the compiler still compile itself? |
| `dev/same [commit]` | Is the Ruby still the same as at that commit, for all of `tests/` in every mode, the compiler and `dev/programs`? For changes that are not meant to change any, and to see what others do change. |
| `dev/land` | The way to main. Rebases, works in a copy (`target/clean`, so you can go on editing), regenerates `bin/fuse`, runs all of the next group on both Rubies, checks that the compiler reproduces itself, and fast-forwards main. |
| | *What a landing runs* |
| `tests/run` | Every program in `tests/`, each a fork of a compiler loaded once (`tests/hosted.rb`). `--full-too`: with the whole runtime as well. |
| `dev/docs`, `dev/ui`, `dev/libtests` | The examples in std's documentation, rustc's own test suite, and the tests of core, alloc and std. Little finds wrong answers in the library as fast as the last one. |
| `dev/ui --accepts --quick` | The other half of rustc's test suite: what rustc only has to take. A `main` that does something is compared like any program, 989 of them; 2020 are libraries or have an empty `main`, and are only compiled, functions that nobody calls included. |
| `dev/books` | The examples in Rust's official books (the book, the reference, Rust by Example, the Rustonomicon, the edition guide, the error codes), read from an installed toolchain that has them. NOT RUN where none has. `FLAME_FUSION_FLAGS=--low dev/books` (or `--boxes`, `--named`, `--apart`) has to say the same. |
| `dev/miri-tests` | The programs of Miri's own test suite that are meant to run: raw pointers, unions, layouts, threads, C. Those that stable rustc builds, in a sandbox (`tests/sandbox.rb`), against rustc's binaries. The crates that some need are built with cargo once, at the first run; NOT RUN where that has not been, and where there is no `sandbox-exec`. |
| `dev/programs/check` | Programs that use well-known crates, against what cargo's do. A landing downloads nothing, and says NOT RUN of what lacks crates. |
| `dev/crates --landing` | The test suites of real crates, all of `dev/crates.list` without the tests in `dev/crates.slow`: 9 of 10. No test may fail that `dev/crates.scores` of main does not list; what the time limit stops counts as nothing. |
| `dev/breadth/check --landing` | A small program for each of the 150 most downloaded crates that nothing else here covers. What is right on main stays right, and nothing becomes wrong that was rejected. Writes `dev/breadth/scores`. Neither of these two downloads anything; they say NOT RUN too. |
| `dev/reach` | Is it safe to leave out what `src/trim.rs` leaves out? |
| `dev/budget` | Is the compiler still quick as Ruby? Instructions count. If only CPU time is over, it asks an old compiler at the same moment whether that is the machine's fault. The same commit gives the same within 1 %, whatever else runs; only in the background (`taskpolicy -b`) or in a sandbox it is 1 to 3 % more. If both programs are slower by a quarter at once: does our own source use one of the names in `LOW` (src/parser.rs, `std::ptr::eq`)? Then the compiler comes with the runtime for raw memory. |
| | *Beyond that* |
| `dev/ui --accepts` | Does what those 2020 compile to load, too? (`-l`: without asking the network. With a filter, `dev/ui --accepts -l traits/`, it says what fails there and why.) After changes to how constants, statics, types and vtables are written. |
| `dev/fuzz` | Random programs, compared with rustc, of 27 kinds; most are in `dev/fuzzers/`. What rustc says no to is cut out of them. `dev/fuzzers/reduce.py target/fuzz/KIND/SEED.rs` makes what differs small, any other program too. It takes the first and the last seed: `bounds 5000 300` runs none. Whoever runs for more than 60 s of CPU time (rustc's side twice) is counted apart, as `cut short: rustc's program`, `fuse` or `our program`; the latter two count as a failure. What `raw` writes has to be defined behaviour: `dev/miri raw 0 40` asks Miri, and has to after changes to it. A few hundred of each kind with new seeds after changes to codegen, and after bringing branches together. |
| `dev/modes --low` | All of `tests/`, compiled as programs that look at memory (`--low`, `--boxes`), or with finer types (`--named`, `--apart`). Half a minute each. After changes to codegen or `runtime/memory.rb`. |
| `dev/shake` | Changes all tests in ways that must not show. After touching templates, or parts of the runtime that only some programs get. A template that assigns or takes a block parameter needs `free_name`, `self.temp()` or `\|x; local\|`. |
| `dev/crates` | The test suites of real crates in full, with a score for each. This is where most real bugs were found: reduce what fails to ten lines, and that goes into `tests/`. |
| `dev/wild` | Programs by other people, from GitHub: read all of one before adding it, and ask the owner before adding more. Never change a program because of what comes out. For a large one build with `CARGO_PROFILE_DEV_OPT_LEVEL=1` first: what `dev/check` leaves is not optimized, and may not be done within the limit of 300 s. |
| `dev/sandbox/check` | Does the sandbox hold? A package of ours tries to get out, from its build script, a macro and as a program, native and as Ruby. After changes to `tests/sandbox.rb`, or a new macOS. |
| `dev/speed/run` | How fast the programs are that we make. A check may only go where `src/bounds.rs` can prove it needless; `dev/fuzz bounds` makes programs at the edges. |
| `dev/traces` | Do backtraces have the functions and lines that rustc's have? |
| `dev/called` | Is everything that a program calls, Ruby itself included, in the runtime that it gets? |
| `dev/layouts`, `dev/widths`, `dev/unicode`, `dev/having` | After a new rustc: compare layouts; write `src/widths.rs` (columns of panics), what Ruby's Unicode tables lack, and `src/having.rs`. |

**What others wrote runs only in a sandbox**, natively or as Ruby, its macros and build scripts included: the owner's rule. `tests/sandbox.rb` does it, with
macOS's `sandbox-exec`; where there is none, the scripts say NOT RUN. Inside, a program writes only where the script says, reaches no network but this machine (in
`dev/wild` not even that), and cannot read `~/.ssh` and its like. `Sandbox.command` gives the words to put before one command; with `Sandbox.again` a script starts itself once
more, locked up as a whole. Whatever has to be downloaded comes before, outside, and runs nothing of it (`cargo fetch`, `fuse-cargo fetch`, cargo never in
the package's own directory, whose settings it would read). A sandbox cannot start another. Never run such a program by hand: `dev/wild -v NAME` and the others do it.

Lists of failures (`dev/*.failing`) only shrink: what counts is the one on main where the branch left it. A landing does not write the scores of `dev/crates`,
`dev/wild` and `dev/speed`: commit them with what changed them. `dev/prune.rb` takes out of the
library's tests what stable Rust does not build; dozens of them make one program, `target/libtests/core/part0.rb`, which takes `cargo
test`'s arguments: `--exact name --nocapture`.
`dev/insides.rb` does the same for the unit tests inside std's and alloc's sources (`std_src::fs::tests::..`): it builds a crate with a module wherever
the library has one with tests, which passes on what a program can see of the original, or has its source if nobody outside can see
anything of it. Each run of any of the library's tests has a sandbox and a temporary directory of its own, with rustc as well. `dev/libtests -k _src` says what became of each. A test that main does not run yet may fail when it
first lands, and gets on the list; `on_main` in dev/libtests finds out from the cache of rustc's answers for main.

What finds most is ordinary Rust that nobody wrote with us in mind: a batch of new programs, 150 to 500 lines each, written without looking
at `tests/` and tried once. What they showed is in `tests/fresh_*.rs`. Mostly it was types that inference left open; with crates, impls
chosen by the name of a method and not by its trait. A batch is used up after that.

New behaviour gets a program in `tests/`. Write it, and let `dev/expect name` ask the real rustc what it prints (`tests/name.out`, and
`tests/name.err` for stderr); never write those by hand. `// exit: N` on the first line if it should not exit 0; `tests/name.in` is stdin. What
rustc takes and we have good reason to refuse goes in `tests/refused/`, with part of our message on its first line; `dev/expect refused/name` makes sure of rustc. A
Cargo package goes in `tests/packages/`, with what `cargo run` prints in `run.out` and `run.err` (`dev/expect` again), the sorted
`test ... ok` lines of `cargo test` in `test.out`, and the first error of every binary that must not compile in `fail.out`; no network. The
documentation examples are easy ones, so also try the feature the way an awkward user would: through generics, trait objects,
closures, `&mut`, and with values that have a `Drop`. Every chapter of the Rust reference has been gone through like that
(`tests/reference_*`), and with a panic at each point in turn (`tests/panics_everywhere_*`).

`bin/fuse`, `dev/{docs,books,ui,accepts,libtests,miri-tests}.failing` and `dev/breadth/scores` are generated. Do not commit them; `dev/land` does, by amending your last commit. It takes
no warnings from rustc: what is not used any more goes.

### When something is wrong

- An error in a generic function says for which types it was compiled, and who asked: `FLAME_FUSION_TRAIL=1`
  shows all of the way there.
- `FLAME_FUSION_UNSETTLED=1 fuse x.rs` names type parameters of the program's functions that inference left open. rustc
  knows them all, and here they become `()`: that can be a wrong answer. A few that are none are
  named too; else it is a bug, whether or not the output is right.
- A compiler that never ends is mostly making instances without end, not slow: print what `Gen::instance` is asked for.
  What Ruby calls by name (`RUNTIME_TRAITS`) is compiled as soon as a type appears, so a method there that makes a larger
  type of its own kind goes on forever. That is why `{:x}` and its like wait until somebody formats so (`formats_as`).
- An object must never get an instance variable per item, address or key: Ruby 4.0 crashes at around 100000. `Mem.at_key`.
- Only one Ruby thread runs at a time, for up to a tenth of a second. What waits by looking again and again has to let the
  others go (`Thread.pass`), as `Mutex#lock` does now and then, and `while !ready.load(..) {}`.
  `loop { if ready.load(..) { break } }` does not yet.
- What takes too long is stopped with a backtrace of each thread. Mostly it is not a deadlock but a wrong value met while dropping: every
  `ensure` on the way out starts the next round, and nothing short of SIGKILL ends that. By hand:
  `RUBYOPT=-r$PWD/tests/where.rb ruby x.rb`, then `kill -USR2`.
- `src/` itself must not change a `Ty`, an `ExprKind` or a `PatKind` from the inside (`if let Ty::Con(_, args) = &mut t`), nor move a part out of
  one through a tuple or another enum: one such pattern, and all of their clones are copies again (`Gen::shares_clones`), which is 7 % of the
  compiler's time. `grep -B1 clones_are_shared bin/fuse` shows which enums share. Build a new value instead.
- A crate's test that is slow: `dev/profile -r -l target/crates/NAME/target/flame-fusion/X-test.rb --exact test -- -o`; with quickcheck, `QUICKCHECK_TESTS=10`
  makes it a tenth.
- Too slow: `dev/profile tests/hello.rs` shows where the compiler's time goes, `-r -l` by line, `-a` which lines make the most objects.
  A method of the runtime that runs all the time must not make a Range, a block or a list to do its work: `(@a, @b = a, b)` as the last thing in an
  `initialize` makes one to give back, and with `; nil` after it does not. Above 2^62 every number is an object.
  Small gains drown in the noise of YJIT (0.1 to 0.3 units on `src/main.rs`): to compare two compilers, measure them without it as well.
- What the compiler remembers, and when that is over: `Modules::found` (where a path leads) until the module changes, so whoever adds to a
  module or takes from it calls `Modules::changes`; `Gen::own_types` until `Cx::clear` begins with another body, since `types` is
  filled anew for each instance of a generic function. A new cache beside `types` has to go by `Cx::inferred`, too: expressions alone do not tell instances apart.
  What makes Ruby slow is mostly copying: look at a type before cloning it. Text that is not all ASCII is much slower to cut up, `match` on
  plain values without guards much faster than any other. On an enum it asks one class after the other: the common ones go first.
  A guard on one arm makes all of them slower; an `if` inside, or a `match` without any before it, does not.

### Scripts of your own

Scripts that start test programs share a limit on how many run at once, across all checkouts: `Slots.hold { }` from `tests/slots.rb`, once
per job and never nested. A landing goes first: it takes all slots but a few, and keeps them until it is over. Nothing they start runs
forever: `Limit.run` and `Limit.both` in `tests/limit.rb` instead of `Open3`.

## Known differences from rustc

Each with a program that shows it. Take one out when it is fixed.

- How often a HashMap asks the `hash` and `eq` of its keys, if those can be heard (they print or count). std hashes once for each call, and all keys that
  are there when the table grows: 1 + 3 for the 4th key, 1 + 7 for the 8th, 1 + 14 for the 15th. Here `insert` takes 2 (3 if the key is there),
  `entry(k).or_insert(..)` 4 or 5, `clone` one for each key (std: none), and Ruby's table hashes all of them again at the 9th key instead. A HashSet
  asks once. To be exact would take std's table itself: 400 times `remove` and `insert` on 28 keys took 854, 881 or 908 with rustc, from run to run.
  And Ruby's table does not ask at all whether a key equals itself: one that says no to that (`eq` is `false`, or it has a NaN, in spite of its `Eq`) is
  found by the very same object.
- `let f: fn(&RefCell<u8>) -> RefCell<u8> = Clone::clone;`, called with one that is mutably borrowed, blames the line in std for a call through a
  generic (function.rs), and not the one of `clone` itself, as for a function pointer.
- The size of a future, and of a closure whose parts are not known, is made up (`Cx::layout_of`, `made_up`). Crates ask for it to
  decide between keeping one in place and in a Box (tokio), and any answer does as long as it is always the same; so a dependency gets one,
  while the program itself is refused. A crate that prints such a size, or hands it on to be printed, prints another than rustc's.
- On macOS the system refuses `set_read_timeout` on a socket whose other end is gone (EINVAL); here a timeout is kept in Ruby, so
  it is Ok. And a program started with `>&-` on Linux still finds a broken pipe there, where Rust has put `/dev/null` (`Rust.deaf?`).
- A function that runs before `main` is on a thread called `main` already; in rustc it has no name yet, as a panic there would show.
- A global allocator that counts is not told what the test harness allocates on its own threads, before and after each test: it depends on how many
  there are, and on the names. (A panic in a test is told of in full.) So the count a test starts with is another; what it adds is right.
- Backtraces have the program's own functions, and of std's only the first ones and the one below `main`; std promises nothing about
  them. Type arguments are `_`, since several instances may share one Ruby method, and `RUST_BACKTRACE=full` has no addresses. The line of a
  frame is missing where Rust drops something, formats or runs a derived impl. In a macro of the program's it is the line that calls the
  macro, in rustc one inside of it. The initializers of constants and statics are not there. `dev/traces` compares.
- A crate's own `overflow-checks` holds for its own arithmetic, but not for what it calls of std (`iter.sum()`), except for `next` and `nth` of a
  `RangeFromIter` (a method called `.._otherwise` in src/std is taken by crates that differ from the program). In an optimized
  build rustc inlines small functions into other crates, where the setting of those counts.
- Crates from crates.io are compiled with `cfg(miri)`, because Ruby can no more run their assembly than Miri can (`bin/fuse-cargo`). What
  they then say of themselves is what rustc has them say with `--cfg miri`. But a constant that is only `true` or `false`, in a module that is there
  only for Miri, says what this machine can do: whoever asks (`portable_atomic::AtomicU128::is_lock_free()`) is stopped (`Module::for_miri`).
- A `&mut Holder<u8>` as a `&mut Holder<dyn Shape>` leaves the trait object in the Holder if `dyn Shape` has a Debug, PartialEq, PartialOrd, Ord or
  Hash that the program wrote for it, since a derived one of the Holder's has to find that. Whoever goes on with a `bool` afterwards has one
  that is always true, with others it mostly stops with a NoMethodError.
- `x = S { .. }` puts the new one where the old one was (`Gen::move_in`), also after `x` was moved away while somebody had its address: what goes is
  then a copy, and the place stays behind in the variable (`Renewed` in src/cuts.rs, `Rust.vacate` and `Rust.put`). Two cases are refused:
  a pattern that takes all of such a variable (`match x { y => .. }`), and a map that is pointed to as well as something inside of it.
- An enum is a new object for each value, so who points into one is led on to what comes next: `Rust::Mem.follow`, written by `Gen::assign_to` for
  variables and fields, and called by `Mem#put` for whatever goes through a pointer. A pointer into a variant is refused once there was another one.
- A panic that wants to leave an `extern "C"` function aborts (`FnDef::keeps_panics`, `Rust.no_unwind`), before anything in that function is dropped.
- A pointer that `Cell::as_ptr` gave knows only that Cell, an object, and has to hear when something else comes to where that is (`Type#enums?`: a type
  with such parts). Assignments write `Rust::Mem.follow`, or give the type to `swap_in` and `trade_in` if something is dropped; calls of std's that move
  things are wrapped in `Rust::Mem.staying` (`Gen::staying` has the list of them). What one of them misses is a silent wrong answer.
- Only a program that makes a number of a pointer links receivers and `&*p` to what they are a part of (`found`: `where`), as that takes time.
  Where in a RefCell the value lies is not rustc's place: ours says 0.
