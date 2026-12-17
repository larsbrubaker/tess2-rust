//! Convert a signed sweep winding number to an interior decision.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum WindingRule {
    Odd,
    NonZero,
    Positive,
    Negative,
    AbsGeqTwo,
}

#[cfg_attr(verus_keep_ghost,verus_spec(ok =>
    ensures ok == match rule {
        WindingRule::Odd => n as int % 2 == 1,
        WindingRule::NonZero => n != 0,
        WindingRule::Positive => n > 0,
        WindingRule::Negative => n < 0,
        WindingRule::AbsGeqTwo => (if n<0 {-(n as int)} else {n as int}) >= 2,
    },
))]
pub(super) fn inside(rule: WindingRule, n: i32) -> bool {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((n & 1i32 != 0)==(n as int % 2 == 1)) by(bit_vector);
    }
    match rule {
        WindingRule::Odd => n & 1 != 0,
        WindingRule::NonZero => n != 0,
        WindingRule::Positive => n > 0,
        WindingRule::Negative => n < 0,
        WindingRule::AbsGeqTwo => n >= 2 || n <= -2,
    }
}
