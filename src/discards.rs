// Which of std's functions throw values away, for programs that would notice.

use crate::ast::*;
use crate::codegen::payload;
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
