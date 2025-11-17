use criterion::{Criterion, criterion_group, criterion_main};
use rand::{Rng, SeedableRng, rngs::StdRng};

use stark_ntt_bench::fields::{BabyBear, Goldilocks};
use stark_ntt_bench::ntt::{
    NttField, ntt_cooley_tukey, ntt_parallel, roots::primitive_root_of_unity,
};

fn bench_ntt(c: &mut Criterion) {
    let mut group = c.benchmark_group("ntt");

    for &log_n in &[10_u32, 12, 14, 16] {
        let n = 1usize << log_n;
        let label = format!("n={}", n);

        // Compute primitive n-th roots once per (field, n)
        let omega_bb: BabyBear = primitive_root_of_unity::<BabyBear>(n);
        let omega_g: Goldilocks = primitive_root_of_unity::<Goldilocks>(n);

        // BabyBear
        {
            let mut rng = StdRng::seed_from_u64(42);
            let data: Vec<BabyBear> = (0..n)
                .map(|_| BabyBear::from_u64(rng.random::<u32>() as u64))
                .collect();

            group.bench_function(format!("babybear_serial_{}", label), |b| {
                b.iter(|| {
                    let mut v = data.clone();
                    ntt_cooley_tukey(&mut v, omega_bb);
                });
            });

            group.bench_function(format!("babybear_parallel_{}", label), |b| {
                b.iter(|| {
                    let mut v = data.clone();
                    ntt_parallel(&mut v, omega_bb);
                });
            });
        }

        // Goldilocks
        {
            let mut rng = StdRng::seed_from_u64(1337);
            let data: Vec<Goldilocks> = (0..n)
                .map(|_| Goldilocks::from_u64(rng.random::<u64>() as u64))
                .collect();

            group.bench_function(format!("goldilocks_serial_{}", label), |b| {
                b.iter(|| {
                    let mut v = data.clone();
                    ntt_cooley_tukey(&mut v, omega_g);
                });
            });

            group.bench_function(format!("goldilocks_parallel_{}", label), |b| {
                b.iter(|| {
                    let mut v = data.clone();
                    ntt_parallel(&mut v, omega_g);
                });
            });
        }
    }

    group.finish();
}

criterion_group!(benches, bench_ntt);
criterion_main!(benches);
