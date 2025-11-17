use crate::ntt::NttField;

/// 64-bit Goldilocks field element with basic arithmetic.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Goldilocks(pub u64);

impl Goldilocks {
    // 2^64 - 2^32 + 1
    pub const MOD: u64 = 0xFFFFFFFF00000001;

    #[inline]
    pub fn new(x: u128) -> Self {
        let r = x % (Self::MOD as u128);
        Goldilocks(r as u64)
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        // (a + b) mod p
        Goldilocks::new(self.0 as u128 + other.0 as u128)
    }

    #[inline]
    pub fn sub(self, other: Self) -> Self {
        // (a - b) mod p = (a + p - b) mod p
        Goldilocks::new(self.0 as u128 + Self::MOD as u128 - other.0 as u128)
    }

    #[inline]
    pub fn mul(self, other: Self) -> Self {
        let prod = (self.0 as u128) * (other.0 as u128);
        Goldilocks::new(prod)
    }
}

impl NttField for Goldilocks {
    fn zero() -> Self {
        Goldilocks(0)
    }
    fn one() -> Self {
        Goldilocks(1)
    }

    fn add(self, rhs: Self) -> Self {
        self.add(rhs)
    }
    fn sub(self, rhs: Self) -> Self {
        self.sub(rhs)
    }
    fn mul(self, rhs: Self) -> Self {
        self.mul(rhs)
    }

    fn pow(self, mut exp: u64) -> Self {
        let mut base = self;
        let mut acc = Self::one();
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(base);
            }
            base = base.mul(base);
            exp >>= 1;
        }
        acc
    }

    fn from_u64(x: u64) -> Self {
        Goldilocks::new(x as u128)
    }

    fn modulus() -> u64 {
        Self::MOD
    }
}

#[cfg(test)]
mod tests {
    use super::Goldilocks;

    #[test]
    fn add_matches_u128_mod() {
        let p = Goldilocks::MOD as u128;
        for a in [0u64, 1, 5, 123, u32::MAX as u64, u64::MAX >> 1] {
            for b in [0u64, 1, 7, 999, u32::MAX as u64, u64::MAX >> 1] {
                let x = Goldilocks(a).add(Goldilocks(b)).0 as u128;
                let y = (a as u128 + b as u128) % p;
                assert_eq!(x, y);
            }
        }
    }

    #[test]
    fn sub_matches_u128_mod() {
        let p = Goldilocks::MOD as u128;
        for a in [0u64, 1, 5, 123, u32::MAX as u64, u64::MAX >> 1] {
            for b in [0u64, 1, 7, 999, u32::MAX as u64, u64::MAX >> 1] {
                let x = Goldilocks(a).sub(Goldilocks(b)).0 as u128;
                let y = (a as u128 + p - b as u128) % p;
                assert_eq!(x, y);
            }
        }
    }
}
