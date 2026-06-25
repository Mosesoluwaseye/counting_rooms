use criterion::{black_box, criterion_group, criterion_main, Criterion};

use counting_rooms::{count_rooms_bfs, count_rooms_dfs};

fn sample_grid() -> Vec<Vec<char>> {
    vec![
        "########".chars().collect(),
        "#..#...#".chars().collect(),
        "####.#.#".chars().collect(),
        "#..#...#".chars().collect(),
        "########".chars().collect(),
    ]
}

fn benchmark_dfs(c: &mut Criterion) {
    let grid = sample_grid();

    c.bench_function("dfs", |b| {
        b.iter(|| {
            count_rooms_dfs(black_box(&grid));
        })
    });
}

fn benchmark_bfs(c: &mut Criterion) {
    let grid = sample_grid();

    c.bench_function("bfs", |b| {
        b.iter(|| {
            count_rooms_bfs(black_box(&grid));
        })
    });
}

criterion_group!(benches, benchmark_dfs, benchmark_bfs);
criterion_main!(benches);