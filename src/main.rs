use crate::{
    fields::{BabyBear, Goldilocks},
    ntt::{NttField, intt_cooley_tukey, ntt_cooley_tukey, roots::primitive_root_of_unity},
};

pub mod fields;
pub mod ntt;
pub mod utils;

fn main() {
    let n = 8usize;

    // BabyBear example
    let omega_bb: BabyBear = primitive_root_of_unity::<BabyBear>(n);
    let mut a_bb: Vec<BabyBear> = (0..n).map(|i| BabyBear::from_u64(i as u64)).collect();

    println!(
        "BabyBear before NTT: {:?}",
        a_bb.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    ntt_cooley_tukey(&mut a_bb, omega_bb);
    println!(
        "BabyBear after NTT:  {:?}",
        a_bb.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    intt_cooley_tukey(&mut a_bb, omega_bb);
    println!(
        "Recovered? {:?}",
        a_bb.iter().map(|x| x.0).collect::<Vec<_>>()
    );

    // Goldilocks example
    let omega_g: Goldilocks = primitive_root_of_unity::<Goldilocks>(n);
    let mut a_g: Vec<Goldilocks> = (0..n).map(|i| Goldilocks::from_u64(i as u64)).collect();

    println!(
        "Goldilocks before NTT: {:?}",
        a_g.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    ntt_cooley_tukey(&mut a_g, omega_g);
    println!(
        "Goldilocks after NTT:  {:?}",
        a_g.iter().map(|x| x.0).collect::<Vec<_>>()
    );
    intt_cooley_tukey(&mut a_g, omega_g);
    println!(
        "Recovered? {:?}",
        a_g.iter().map(|x| x.0).collect::<Vec<_>>()
    );
}
