use crate::ntt::NttField;

/// Find a primitive n-th root of unity in the field.
///
/// - `n` must be a power of two.
/// - `n` must divide `p - 1`, where `p = F::modulus()`.
///
/// Strategy:
///   1. Let exp = (p - 1) / n.
///   2. For candidate a = 2, 3, 4, ...:
///        w = a^exp  (so w^n = 1)
///        if w^n != 1 -> skip
///        if n > 1 and w^(n/2) == 1 -> order divides n/2 -> skip
///        else w has exact order n -> return w.
pub fn primitive_root_of_unity<F: NttField + PartialEq>(n: usize) -> F {
    assert!(
        n.is_power_of_two(),
        "n must be a power of two for this helper"
    );

    let p = F::modulus();
    let p_minus_1 = p.checked_sub(1).expect("modulus must be > 1");
    assert!(
        p_minus_1 % (n as u64) == 0,
        "n must divide p-1 (group order) to have an n-th root of unity"
    );

    let exp = p_minus_1 / (n as u64);

    let mut candidate: u64 = 2;
    loop {
        let a = F::from_u64(candidate);
        let w = a.pow(exp);

        // w^n must be 1
        if w.pow(n as u64) != F::one() {
            candidate += 1;
            continue;
        }

        // For n = 1, any non-zero works; but for NTT we care about n >= 2.
        if n > 1 {
            // Check that order is not a proper divisor (since n is power-of-two,
            // it suffices to check n/2).
            if w.pow((n as u64) / 2) == F::one() {
                candidate += 1;
                continue;
            }
        }

        // Found element with exact order n.
        return w;
    }
}
