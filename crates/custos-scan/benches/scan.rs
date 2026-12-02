#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use custos_core::ScanBudget;
use custos_platform::MacPlatform;
use custos_scan::{CancelToken, scan};

fn scan_generated_tree(criterion: &mut Criterion) {
    let temp = tempfile::tempdir().expect("temp");
    for directory in 0..40 {
        let folder = temp.path().join(format!("d{directory}"));
        fs::create_dir(&folder).expect("mkdir");
        for file in 0..500 {
            fs::File::create_new(folder.join(format!("f{file}"))).expect("file");
        }
    }
    let path = temp.path().to_str().expect("utf8").to_owned();
    let platform = MacPlatform::new();
    let mut group = criterion.benchmark_group("scan");
    group.sample_size(20);
    group.bench_function("metadata_scan_20k_entries_two_workers", |bench| {
        bench.iter(|| {
            let snapshot = scan(
                &platform,
                &path,
                ScanBudget::read_only_default(),
                &CancelToken::new(),
                &mut |_| {},
            );
            black_box(snapshot.visited_entries)
        });
    });
    group.finish();
}

criterion_group!(benches, scan_generated_tree);
criterion_main!(benches);
