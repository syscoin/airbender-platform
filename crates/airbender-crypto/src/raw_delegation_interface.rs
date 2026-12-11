use super::{bigint_delegation::delegation, BigIntOps};

/// # Safety
///
/// Each pointer must address a 32-byte-aligned 32-byte region in RAM. Both
/// must be readable for equality. Otherwise `a` must be exclusively writable
/// and distinct from the initialized `b`. Only MemCpy may initialize `a`.
#[inline(always)]
pub unsafe fn bigint_op_delegation_raw(a: *mut (), b: *const (), op: BigIntOps) -> u32 {
    // SAFETY: the caller upholds the same operand requirements.
    unsafe { bigint_op_delegation_with_carry_bit_raw(a, b, false, op) }
}

/// # Safety
///
/// Each pointer must address a 32-byte-aligned 32-byte region in RAM. Both
/// must be readable for equality. Otherwise `a` must be exclusively writable
/// and distinct from the initialized `b`. Only MemCpy may initialize `a`.
#[inline(always)]
pub unsafe fn bigint_op_delegation_with_carry_bit_raw(
    a: *mut (),
    b: *const (),
    carry: bool,
    op: BigIntOps,
) -> u32 {
    if matches!(op, BigIntOps::Eq) {
        // SAFETY: equality accepts initialized, aligned operands and leaves both untouched.
        return unsafe { delegation::eq(&*a.cast(), &*b.cast()) };
    }
    delegation::bigint_op_delegation_with_carry_bit(a.cast(), b.cast(), carry, op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::MaybeUninit;

    #[repr(align(32))]
    struct Word([u64; 4]);

    #[test]
    fn raw_equality_accepts_read_only_and_identical_operands() {
        static LEFT: Word = Word([1, 2, 3, 4]);
        static RIGHT: Word = Word([4, 3, 2, 1]);
        let left = core::ptr::from_ref(&LEFT).cast::<()>();
        let right = core::ptr::from_ref(&RIGHT).cast::<()>();
        // SAFETY: both immutable words are aligned and initialized.
        unsafe {
            assert_eq!(
                bigint_op_delegation_raw(left.cast_mut(), left, BigIntOps::Eq),
                1
            );
            assert_eq!(
                bigint_op_delegation_raw(left.cast_mut(), right, BigIntOps::Eq),
                0
            );
        }
    }

    #[test]
    fn raw_copy_initializes_its_destination() {
        let source = Word([u64::MAX, 2, 3, 4]);
        let mut out = MaybeUninit::<Word>::uninit();
        // SAFETY: the aligned output has space for a word and is disjoint from the source.
        unsafe {
            let overflow = bigint_op_delegation_with_carry_bit_raw(
                out.as_mut_ptr().cast(),
                core::ptr::from_ref(&source).cast(),
                true,
                BigIntOps::MemCpy,
            );
            assert_eq!(overflow, 0);
            assert_eq!(out.assume_init().0, [0, 3, 3, 4]);
        }
    }
}
