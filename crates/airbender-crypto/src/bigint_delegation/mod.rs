use crate::BigInt;

// Squaring calls multiplication while its operand copy is live. Each invocation needs
// its own aligned scratch, including on a single-threaded guest.
macro_rules! with_scratch {
    ($scratch:ident => $body:block) => {{
        let mut $scratch = ScratchSpace::default();
        $body
    }};
}

pub(crate) mod delegation;
pub mod u256;
pub mod u512;

pub trait DelegatedModParams<const N: usize>: Default {
    const MODULUS_BITSIZE: usize;

    /// Provides a reference to the modululs for delegation purposes
    fn modulus() -> &'static BigInt<N>;
}

pub trait DelegatedMontParams<const N: usize>: DelegatedModParams<N> {
    /// Provides a reference to the reduction const (`-1/Self::modulus mod 2^256`) for Montgomerry reduction
    fn reduction_const() -> &'static BigInt<4>;
}

pub trait DelegatedBarretParams<const N: usize>: DelegatedModParams<N> {
    /// Provides a reference to `-Self::modulus mod 2^256` for Barret reduction
    fn neg_modulus() -> &'static BigInt<4>;
}
