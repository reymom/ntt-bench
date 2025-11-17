/// Reorder `a` in-place into bit-reversed index order.
///
/// This matches the access pattern of an iterative radix-2 FFT/NTT, so we
/// don't have to recursively split into even/odd slices.
pub fn bit_reverse<T>(a: &mut [T]) {
    let n = a.len();
    assert!(n.is_power_of_two(), "NTT length must be a power of two");

    let mut j: usize = 0;
    // Standard iterative bit-reversal algorithm.
    for i in 0..n {
        if i < j {
            a.swap(i, j);
        }
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
    }
}
