use super::BigIntOps;

/// # Safety
///
/// `a` and `b` must point to distinct, 32-byte-aligned, initialized 32-byte
/// regions in RAM. The first must be exclusively writable even for equality.
/// The second must be readable for the duration of the operation.
#[inline(always)]
pub unsafe fn bigint_op_delegation_raw(a: *mut (), b: *const (), op: BigIntOps) -> u32 {
    crate::bigint_delegation::delegation::bigint_op_delegation_with_carry_bit(
        a.cast(),
        b.cast(),
        false,
        op,
    )
}

/// # Safety
///
/// `a` and `b` must point to distinct, 32-byte-aligned, initialized 32-byte
/// regions in RAM. The first must be exclusively writable even for equality.
/// The second must be readable for the duration of the operation.
#[inline(always)]
pub unsafe fn bigint_op_delegation_with_carry_bit_raw(
    a: *mut (),
    b: *const (),
    carry: bool,
    op: BigIntOps,
) -> u32 {
    crate::bigint_delegation::delegation::bigint_op_delegation_with_carry_bit(
        a.cast(),
        b.cast(),
        carry,
        op,
    )
}
