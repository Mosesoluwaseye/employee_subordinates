# Employee Subordinates

A Rust implementation of the CSES Employee Subordinates problem using two different algorithms.

## Problem Description

A company has `n` employees numbered from `1` to `n`.

Employee `1` is the CEO. For every other employee, the direct manager is given.

For each employee, determine how many subordinates they have, both direct and indirect.

## Project Structure

```text
employee_subordinates/
├── src/
│   ├── lib.rs
│   └── main.rs
├── tests/
│   └── subordinates_tests.rs
├── benches/
│   └── benchmark.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

---

## Algorithm 1: DFS Tree Traversal

### Description

The employee hierarchy is represented as a tree.

The algorithm builds an adjacency list where each employee stores a list of direct subordinates.

A depth-first search is then performed starting from the CEO.

For each employee:

1. Visit all direct subordinates.
2. Recursively compute the number of descendants for each subordinate.
3. Sum all descendant counts.
4. Store the result.

### Time Complexity

O(n)

Each employee is visited exactly once.

### Space Complexity

O(n)

The tree structure and result vector require linear memory.

---

## Algorithm 2: Naive Subtree Counting

### Description

For every employee:

1. Examine every other employee.
2. Follow the management chain upward.
3. Check whether the current employee appears in that chain.
4. Count all matching employees.

This method repeatedly traverses management relationships.

### Time Complexity

O(n²)

Each employee may require scanning a large portion of the hierarchy.

### Space Complexity

O(n)

Only the hierarchy and result storage are maintained.

---

## Benchmark Results

Benchmark executed using Criterion.

| Algorithm              | Time   |
| ---------------------- | ------ |
| DFS Tree Traversal     | 208 µs |
| Naive Subtree Counting | 674 ms |

---

## Benchmark Interpretation

The DFS implementation significantly outperformed the naive implementation.

The DFS algorithm traverses the employee hierarchy exactly once and computes subordinate counts during a single depth-first traversal. Its runtime grows linearly with the number of employees.

The naive implementation repeatedly examines employee relationships and revisits sections of the hierarchy many times. This causes substantially more work as the company size increases.

In the benchmark, the DFS implementation completed execution in approximately 208 microseconds, while the naive implementation required approximately 674 milliseconds.

This demonstrates a performance difference of several orders of magnitude.

### Assessment of Time Complexity

DFS Tree Traversal:

* O(n)

Naive Subtree Counting:

* O(n²)

The DFS algorithm scales efficiently even for large organizational structures.

The naive algorithm becomes increasingly expensive as the number of employees grows.

### Assessment of Space Complexity

DFS Tree Traversal:

* O(n)

Naive Subtree Counting:

* O(n)

Both algorithms require storage for the hierarchy and the result vector.

### Memory Impact

Memory consumption is similar for both implementations because both store the company hierarchy and subordinate counts.

The primary difference between the algorithms is execution time rather than memory usage.

### Cache Behaviour

The DFS implementation exhibits better cache locality because nodes are processed in a predictable traversal order.

The naive implementation repeatedly revisits hierarchy relationships, generating additional memory accesses and instruction overhead.

### Why DFS Performs Better

The DFS algorithm processes each employee exactly once.

The naive algorithm repeatedly traverses management chains for many employees.

As input size increases, the DFS implementation maintains linear growth while the naive implementation experiences quadratic growth.

### Conclusion

The DFS Tree Traversal algorithm is the preferred solution.

It provides:

* Optimal O(n) runtime
* O(n) memory usage
* Better cache efficiency
* Excellent scalability

The naive implementation remains useful for correctness verification and benchmarking purposes but is not suitable for large datasets.

---

## Running the Program

```bash
cargo run
```

---

## Running Tests

```bash
cargo test
```

---

## Running Benchmarks

```bash
cargo bench
```
