use criterion::{Criterion, criterion_group, criterion_main};
use quote::quote;
use std::hint::black_box;

/// `(label, sql)` pairs fed through `ddlds_impl`.
///
/// Every column type used below maps to an implemented `conv` arm — the
/// `unimplemented!` arms (Blob, Struct, Enum, …) would panic the harness.
fn cases() -> Vec<(String, String)> {
    let mut cases: Vec<(String, String)> = vec![
        // Smallest possible input: one column.
        (
            "single-col".into(),
            "Create Table T (id Int not null)".into(),
        ),
        // The original case: two columns, mixed integer/text.
        (
            "create-t1".into(),
            "Create Table T1 (id UTinyInt not null, Value Text not null)".into(),
        ),
        // Exercises a wide spread of `conv` arms in one pass.
        (
            "mixed-types".into(),
            "Create Table Mixed (\
                id BigInt not null, \
                name Varchar(255) not null, \
                score Double not null, \
                active Boolean not null, \
                created Timestamp not null, \
                uid Uuid not null)"
                .into(),
        ),
        // Hits both the nullable and non-nullable `Field` branches.
        (
            "nullable-cols".into(),
            "Create Table Nulls (id Int not null, note Text null, extra Int)".into(),
        ),
        // Two `CREATE TABLE` statements parsed and visited in one call.
        (
            "multi-table".into(),
            "Create Table A (id Int not null); \
             Create Table B (id Int not null, label Text not null)"
                .into(),
        ),
    ];

    // A wide table — shows how parsing/generation scales with column count.
    let wide = (0..32)
        .map(|i| format!("c{i} Int not null"))
        .collect::<Vec<_>>()
        .join(", ");
    cases.push(("wide-32-cols".into(), format!("Create Table Wide ({wide})")));

    cases
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("ddlds_impl");
    for (name, sql) in cases() {
        group.bench_function(name.as_str(), |b| {
            b.iter(|| black_box(ddlds_core::ddlds_impl(black_box(quote! { #sql }))));
        });
    }
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
