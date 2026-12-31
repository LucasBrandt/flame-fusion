// Which of std's functions throw values away is written down nowhere in std.rsi, and nobody would miss
// a drop that does not happen. So this is the list of those that were tried with values that have a
// destructor, and do the right thing (often through Gen::tidy or Gen::may_refuse). A function that
// could throw something away and is not here cannot be used with such values, and `--audit`, which
// dev/check runs, names it. Try it next to rustc, for instance in tests/thrown_away.rs; then add it.

use crate::ast::*;
use crate::infer::*;

// Could a value with a destructor come in here and not go out again? Whatever is given by value may,
// and whatever is reached through `&mut self` of something that holds values.
pub fn may_discard(sig: &Sig) -> bool {
    let owned = !payload(&sig.self_ty).is_empty() || sig.owner == "Any";
    let by_self = match sig.self_kind {
        SelfKind::Value | SelfKind::Mut => owned,
        _ => false,
    };
    !sig.user && (by_self || sig.params.iter().any(|p| gives(p, sig)))
}

// Does a parameter of this type hand over something of a type the caller chooses?
fn gives(t: &Ty, sig: &Sig) -> bool {
    match t {
        Ty::Param(_) => true,
        Ty::Con(n, args) => {
            if args.is_empty() { sig.generics.contains(n) || n == "Self" } else { args.iter().any(|a| gives(a, sig)) }
        }
        _ => false,
    }
}

// Numbers and such have nothing to drop, and raw memory leaves dropping to the program.
fn is_plain_owner(owner: &str) -> bool {
    if ["ptr", "*ptr", "NonNull", "AtomicPtr", "MaybeUninit", "ManuallyDrop", "Waker", "RawWaker"].contains(&owner) {
        return true;
    }
    let plain = ["Int", "UInt", "Float", "char", "bool", "str", "Ordering", "fmt"];
    owner.is_empty() || plain.contains(&owner) || owner.starts_with("Debug") || owner.starts_with("Atomic") && owner != "AtomicPtr" || owner.starts_with("std::")
}

pub fn is_known(sig: &Sig) -> bool {
    !may_discard(sig) || is_plain_owner(&sig.owner) || KNOWN.iter().any(|(owner, names)| *owner == sig.owner && names.split(' ').any(|n| n == sig.name))
}

#[rustfmt::skip]
const KNOWN: [(&str, &str); 69] = [
    ("Any", "itself neg not add sub mul div rem bitand bitor bitxor shl shr add_assign sub_assign mul_assign div_assign rem_assign bitand_assign \
        bitor_assign bitxor_assign shl_assign shr_assign borrow_mut clone_from into into_future into_iter_itself map_unchecked try_into try_from max min as_mut get_mut clamp \
        downcast_mut downcast"),
    ("String", "from from_iter retain extend"),
    ("Vec", "as_mut windows_mut array_windows_mut first_chunk_mut last_chunk_mut split_first_chunk_mut split_last_chunk_mut as_mut_array as_chunks_unchecked_mut \
        as_chunks_mut as_rchunks_mut split_at_mut_unchecked split_at_mut_checked split_first_mut split_last_mut get_unchecked_mut \
        chunks_exact_mut rchunks_mut make_ascii_uppercase make_ascii_lowercase rchunks_exact_mut chunk_by chunk_by_mut split split_mut \
        split_inclusive split_inclusive_mut rsplit rsplit_mut splitn splitn_mut rsplitn rsplitn_mut split_once rsplit_once \
        get_disjoint_mut get_disjoint_unchecked_mut select_nth_unstable select_nth_unstable_by select_nth_unstable_by_key fill_with \
        copy_within swap_with_slice is_sorted_by is_sorted_by_key as_flattened_mut into_flattened sort_by_cached_key reserve_exact \
        try_reserve try_reserve_exact shrink_to set_len retain_mut dedup_by pop_if resize_with extend_from_within splice extract_if \
        write_str flush from push push_mut insert_mut try_remove from_fn pop iter_mut into_iter get get_mut first_mut last_mut insert \
        remove swap_remove truncate clear extend extend_from_slice append sort sort_unstable sort_by sort_unstable_by sort_by_key \
        sort_unstable_by_key reverse dedup retain drain split_off swap split_at_mut chunks_mut copy_from_slice clone_from_slice \
        rotate_left rotate_right as_mut_slice into_boxed_slice into_vec leak reserve shrink_to_fit dedup_by_key binary_search_by \
        binary_search_by_key partition_point as_mut_ptr write_all from_iter fill resize"),
    ("Array", "map each_mut"),
    ("VecDeque", "append from_iter as_mut_slices range_mut pop_front_if pop_back_if push_front_mut push_back_mut insert_mut retain_back swap_remove_front \
        swap_remove_back reserve reserve_exact from push_back push_front pop_back pop_front clear extend front_mut back_mut get_mut \
        swap truncate retain drain insert remove split_off rotate_left rotate_right make_contiguous get iter_mut into_iter"),
    ("LinkedList", "from_iter from push_back push_front push_back_mut push_front_mut pop_back pop_front front_mut back_mut clear append extend split_off \
        retain retain_mut extract_if iter_mut into_iter"),
    ("Iter", "next next_back iter into_iter by_ref map filter filter_map flat_map flatten enumerate zip rev take skip step_by chain cycle \
        take_while skip_while map_while scan inspect intersperse fuse peekable peek peek_mut next_if next_if_eq next_if_map \
        next_if_map_mut cloned copied collect partition is_partitioned unzip sum product count last nth nth_back fold rfold reduce \
        try_fold try_rfold try_for_each for_each all any find rfind find_map position rposition min max min_by max_by min_by_key \
        max_by_key eq ne lt le gt ge cmp partial_cmp is_sorted is_sorted_by is_sorted_by_key into_string as_mut_slice into_slice \
        into_remainder"),
    ("Option", "from_iter unwrap_unchecked map_or_default iter_mut as_mut_slice unzip from is_some_and unwrap expect unwrap_or unwrap_or_else \
        unwrap_or_default map map_or map_or_else and_then or or_else ok_or ok_or_else filter as_mut as_pin_mut as_pin_ref as_deref_mut cloned copied \
        into_iter take replace insert get_or_insert_with zip xor and is_none_or inspect take_if get_or_insert_default get_or_insert \
        flatten transpose"),
    ("Result", "from_iter unwrap_unchecked unwrap_err_unchecked map_or_default as_deref_mut iter_mut copied flatten ok err unwrap unwrap_err expect \
        unwrap_or unwrap_or_else unwrap_or_default map map_err and_then or_else expect_err map_or map_or_else is_ok_and is_err_and or \
        and inspect inspect_err into_iter cloned as_mut transpose"),
    ("HashMap", "from_iter with_hasher with_capacity_and_hasher get_disjoint_mut get_disjoint_unchecked_mut try_reserve shrink_to reserve shrink_to_fit \
        extract_if from insert get_mut remove entry into_keys into_values values_mut iter_mut into_iter clear extend retain \
        remove_entry drain"),
    ("BTreeMap", "from_iter from insert get_mut remove remove_entry entry first_entry last_entry pop_first pop_last values_mut into_keys into_values \
        iter_mut into_iter range range_mut extract_if retain append extend split_off clear"),
    ("OccupiedEntry", "get_mut into_mut insert remove remove_entry"),
    ("VacantEntry", "insert insert_entry into_key"),
    ("Entry", "insert_entry or_insert or_insert_with or_default and_modify or_insert_with_key"),
    ("HashSet", "from_iter with_hasher with_capacity_and_hasher try_reserve shrink_to reserve shrink_to_fit extract_if from insert remove into_iter clear \
        extend take replace drain retain"),
    ("BTreeSet", "from_iter from insert replace remove take pop_first pop_last into_iter range extract_if retain append extend split_off clear"),
    ("BinaryHeap", "from_iter from push pop peek_mut into_iter into_sorted_vec into_vec drain retain append extend clear reserve reserve_exact try_reserve \
        try_reserve_exact shrink_to_fit shrink_to"),
    ("PeekMut", "pop"),
    ("RangeInclusive", "new into_inner"),
    ("tuple", "extend"),
    ("Bound", "map cloned copied"),
    ("Rc", "from_iter downcast try_unwrap into_inner unwrap_or_clone map new_cyclic from new clone_from"),
    ("RefCell", "new into_inner replace get_mut replace_with"),
    ("Ref", "map filter_map map_split"),
    ("RefMut", "map filter_map map_split"),
    ("Cell", "get_mut new set replace into_inner update from"),
    ("UnsafeCell", "from replace new get_mut into_inner"),
    ("ManuallyDrop", "new into_inner"),
    ("ControlFlow", "break_value continue_value break_ok continue_ok map_break map_continue"),
    ("OnceCell", "set get_or_init get_mut_or_init into_inner take get_mut from get_or_try_init"),
    ("OnceLock", "from get_mut set get_or_init get_mut_or_init take into_inner"),
    ("LazyLock", "new"),
    ("LazyCell", "new"),
    ("LocalKey", "with try_with set replace update with_borrow with_borrow_mut"),
    ("Mutex", "new from into_inner get_mut"),
    ("RwLock", "new from into_inner get_mut"),
    ("RwLockWriteGuard", "downgrade"),
    ("Condvar", "wait wait_while"),
    ("Once", "call_once"),
    ("AtomicPtr", "fetch_update try_update update get_mut into_inner"),
    ("thread", "spawn scope"),
    ("Scope", "spawn"),
    ("JoinHandle", "join"),
    ("Sender", "send"),
    ("SyncSender", "send try_send"),
    ("Receiver", "into_iter"),
    ("Future", "poll"),
    ("Poll", "map"),
    ("panic", "catch_unwind AssertUnwindSafe"),
    ("SyncView", "new from from_mut from_pin_mut"),
    ("Pin", "new_unchecked into_inner into_inner_unchecked get_ref into_ref get_mut get_unchecked_mut static_ref static_mut map_unchecked \
        map_unchecked_mut set"),
    ("PtrTo", "set map_unchecked_mut write"),
    ("PoisonError", "new into_inner get_mut"),
    ("ptr", "write"),
    ("hint", "black_box select_unpredictable"),
    ("convert", "identity"),
    ("cmp", "max_by min_by max_by_key min_by_key max min"),
    ("iter", "repeat repeat_n repeat_with once once_with from_fn successors zip chain"),
    ("array", "repeat from_fn from_ref from_mut"),
    ("Cow", "into_owned to_mut from from_iter"),
    ("()", "from_iter"),
    ("mem", "transmute forget replace drop"),
    ("Rc", "into_raw from_raw increment_strong_count decrement_strong_count assume_init write"), // low mode
    ("Weak", "into_raw from_raw"), // low mode
    ("UnsafeCell", "raw_get"), // low mode
    ("Box", "leak into_raw from_raw into_non_null from_non_null as_ptr as_mut_ptr into_inner into_pin \
        write take map new_in from_raw_in from_non_null_in into_raw_with_allocator into_non_null_with_allocator"), // low mode
    ("Vec", "assume_init assume_init_mut assume_init_drop write_copy_of_slice write_clone_of_slice from_raw_parts new_in with_capacity_in from_parts \
        from_parts_in from_raw_parts_in into_raw_parts into_parts into_raw_parts_with_allocator into_parts_with_allocator as_mut_ptr_range spare_capacity_mut element_offset \
        align_to_mut"), // low mode
    ("slice", "from_raw_parts from_raw_parts_mut from_ref from_mut"), // low mode
    ("mem", "transmute_copy size_of_val_raw align_of_val_raw"), // low mode
];
