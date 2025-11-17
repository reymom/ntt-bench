mod cooley_tukey;
mod parallel;
pub mod roots;

pub use cooley_tukey::{intt_cooley_tukey, ntt_cooley_tukey};
pub use parallel::ntt_parallel;

// For a given size n = 2^k, a primitive n-th root of unity ω.
// Precompute powers ω^0, ω^1, …, ω^(n-1).

/// Generic NTT interface over any small prime field.
pub trait NttField: Copy + Clone {
    fn from_u64(x: u64) -> Self;
    fn zero() -> Self;
    fn one() -> Self;
    fn add(self, rhs: Self) -> Self;
    fn sub(self, rhs: Self) -> Self;
    fn mul(self, rhs: Self) -> Self;
    fn pow(self, exp: u64) -> Self;
    fn modulus() -> u64;
}
