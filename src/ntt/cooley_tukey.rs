use crate::{ntt::NttField, utils::bit_reverse};

/// Basic in-place Cooley–Tukey NTT over any NttField.
/// iterative radix-2 NTT:
/// 1. Bit-reversal permutation of the input.
/// 2. Loop over stages `len = 2, 4, 8, ...`:
/// - Precompute stage twiddles ω^(step * j).
/// - Perform butterflies:
/// `u = a[i]; v = a[i + len/2] * twiddle; a[i] = u + v; a[i + len/2] = u - v`.
pub fn ntt_cooley_tukey<F: NttField>(a: &mut [F], omega: F) {
    let n = a.len();
    assert!(n.is_power_of_two());

    // 1. bit-reverse reordering (aligns data for iterative butterflies)
    bit_reverse(a);

    // 2. Cooley–Tukey stages
    //
    // len = current transform size: 2, 4, 8, ..., n
    // half = len / 2
    //
    // For each block of size `len`, the first `half` elements are "E_k",
    // the second `half` are "O_k", and we apply the butterfly:
    //
    //   X_k       = E_k + w^j * O_k
    //   X_{k+N/2} = E_k - w^j * O_k
    //
    // where w^j is the appropriate twiddle for this position/stagiterative stages
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let step = n / len;

        // For this stage, the base twiddle is w^{step}.
        // We can precompute w_len = ω^{step} and then walk powers: 1, w_len, w_len^2, ...
        let w_len = omega.pow(step as u64);

        // Process blocks of size `len`
        let mut start = 0;
        while start < n {
            let mut w = F::one(); // current twiddle in this block
            for j in 0..half {
                let u = a[start + j]; // "E_k"
                let v = a[start + j + half]; // "O_k"
                let t = v.mul(w); // w^j * O_k  (twiddle multiply)

                // Butterfly:
                // X_k       = E_k + w^j * O_k
                // X_{k+N/2} = E_k - w^j * O_k
                a[start + j] = u.add(t);
                a[start + j + half] = u.sub(t);

                w = w.mul(w_len); // move to next twiddle power in this block
            }
            start += len;
        }

        len <<= 1;
    }
}

/// In-place inverse NTT.
///
/// We reuse the forward Cooley–Tukey but with ω^{-1} and then multiply
/// by n^{-1} so that NTT^{-1}(NTT(a)) = a.
pub fn intt_cooley_tukey<F: NttField>(a: &mut [F], omega: F) {
    let n = a.len();
    assert!(n.is_power_of_two());

    // ω^{-1} = ω^{n-1} because ω^n = 1
    let omega_inv = omega.pow((n as u64) - 1);

    // Forward NTT with ω^{-1}
    ntt_cooley_tukey(a, omega_inv);

    // Multiply by n^{-1} (mod p)
    let n_inv = F::from_u64(n as u64).pow(F::modulus() - 2); // Fermat's little theorem
    for x in a.iter_mut() {
        *x = x.mul(n_inv);
    }
}
