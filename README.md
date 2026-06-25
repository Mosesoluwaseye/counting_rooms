# Counting Rooms

A Rust implementation of the CSES Counting Rooms problem using two different graph traversal algorithms.

## Problem Description

Given a grid consisting of walls (`#`) and floor cells (`.`), determine the number of separate rooms.

A room is a connected group of floor cells connected vertically or horizontally.

## Project Structure

```text
counting_rooms/
├── src/
│   ├── lib.rs
│   └── main.rs
├── tests/
│   └── counting_rooms_tests.rs
├── benches/
│   └── benchmark.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Algorithm 1: Depth-First Search (DFS)

### Description

The DFS algorithm scans every cell in the grid.

Whenever an unvisited floor cell is found, a depth-first search explores every connected floor cell using a stack.

Each complete traversal represents one room.

### Time Complexity

O(n × m)

where n is the number of rows and m is the number of columns.

### Space Complexity

O(n × m)

The visited matrix requires additional memory.

---

## Algorithm 2: Breadth-First Search (BFS)

### Description

The BFS algorithm also scans the grid.

Whenever an unvisited floor cell is found, a queue is used to visit all reachable floor cells level by level.

Each traversal counts one room.

### Time Complexity

O(n × m)

### Space Complexity

O(n × m)

---

## Benchmark Results

Benchmark executed using Criterion.

| Algorithm | Time |
|-----------|------:|
| DFS | 2.77 µs |
| BFS | 2.23 µs |

---

## Benchmark Interpretation

Both algorithms correctly identify the number of connected rooms.

The benchmark shows that the BFS implementation performs slightly faster than the DFS implementation on the benchmark grid.

The DFS algorithm uses a stack to explore one path completely before backtracking.

The BFS algorithm processes neighbouring cells level by level using a queue.

### Assessment of Time Complexity

DFS

- O(n × m)

BFS

- O(n × m)

Both algorithms visit every floor cell at most once.

### Assessment of Space Complexity

DFS

- O(n × m)

BFS

- O(n × m)

Both algorithms allocate a visited matrix and maintain a traversal data structure.

### Memory Impact

Memory usage is similar because both algorithms store the same visited information.

The primary difference lies in the order of traversal rather than memory consumption.

### Cache Behaviour

The BFS implementation showed slightly better performance during benchmarking.

The queue-based traversal accessed neighbouring cells efficiently for the benchmark input, resulting in marginally lower execution time.

The DFS implementation remained highly efficient but required slightly more time on the measured workload.

### Conclusion

Both implementations solve the problem efficiently with linear complexity.

The benchmark indicates that BFS performs slightly better for this implementation, although both algorithms scale well for large grids.

## Running the Program

```bash
cargo run
```

## Running Tests

```bash
cargo test
```

## Running Benchmarks

```bash
cargo bench
```