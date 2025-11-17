use crate::{ntt::NttField, utils::bit_reverse};
use rayon::prelude::*;

/// Parallel in-place Cooley–Tukey NTT using rayon.
///
/// Strategy:
/// - Same stages as the serial version.
/// - For each stage, split the array into disjoint chunks of size `len`.
/// - Each chunk is processed independently with the same butterfly pattern.
pub fn ntt_parallel<F>(a: &mut [F], omega: F)
where
    F: NttField + Send + Sync,
{
    let n = a.len();
    assert!(n.is_power_of_two());

    bit_reverse(a);

    let mut len = 2;
    while len <= n {
        let half = len / 2;
        let step = n / len;
        let w_len = omega.pow(step as u64);

        a.par_chunks_mut(len).for_each(|chunk| {
            let mut w = F::one();
            for j in 0..half {
                let u = chunk[j];
                let v = chunk[j + half].mul(w);
                chunk[j] = u.add(v);
                chunk[j + half] = u.sub(v);
                w = w.mul(w_len);
            }
        });

        len <<= 1;
    }
}
