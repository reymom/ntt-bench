use crate::ntt::NttField;

/// 32-bit BabyBear field element with basic arithmetic.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BabyBear(pub u32);

impl BabyBear {
    // p = 2^31 - 2^27 + 1
    pub const MOD: u32 = 2_013_265_921;

    #[inline]
    pub fn new(x: u64) -> Self {
        BabyBear((x % Self::MOD as u64) as u32)
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        let mut s = self.0 as u64 + other.0 as u64;
        if s >= Self::MOD as u64 {
            s -= Self::MOD as u64;
        }
        BabyBear(s as u32)
    }

    #[inline]
    pub fn sub(self, other: Self) -> Self {
        let a = self.0 as i64;
        let b = other.0 as i64;
        let mut d = a - b;
        if d < 0 {
            d += Self::MOD as i64;
        }
        BabyBear(d as u32)
    }

    #[inline]
    pub fn mul(self, other: Self) -> Self {
        let prod = self.0 as u64 * other.0 as u64;
        BabyBear::new(prod)
    }
}

impl NttField for BabyBear {
    fn zero() -> Self {
        BabyBear(0)
    }
    fn one() -> Self {
        BabyBear(1)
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
        BabyBear::new(x)
    }

    fn modulus() -> u64 {
        Self::MOD as u64
    }
}
