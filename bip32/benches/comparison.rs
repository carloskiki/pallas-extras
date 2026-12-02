use bip32::{ExtendedSecretKey, HardIndex, SoftIndex};
use criterion::{Criterion, criterion_group, criterion_main};
use rand::random;
use std::hint::black_box;

pub fn private_derive(c: &mut Criterion) {
    let root = ExtendedSecretKey::from_nonextended(random(), random());
    c.bench_function("Private Key Derivation", |b| {
        b.iter_with_setup(random, |index: u32| {
            black_box(root.derive_child(HardIndex::new(index)));
        })
    });
}

pub fn public_derive(c: &mut Criterion) {
    let root = ExtendedSecretKey::from_nonextended(random(), random()).verifying_key();
    c.bench_function("Public Key Derivation", |b| {
        b.iter_with_setup(
            || random::<u32>() >> 1,
            |index| {
                let _ = black_box(root.derive_child(SoftIndex::new(index)));
            },
        )
    });
}

criterion_group!(benches, private_derive, public_derive);
criterion_main!(benches);
