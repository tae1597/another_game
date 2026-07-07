# Another Game (CSES 2208) — Low-Level Systems Rust Optimization

An elite, hardware-aware, low-level Rust implementation of the CSES Task 2208 ("Another Game"). This project demonstrates the difference between a simple short-circuiting linear scan (Algorithm A) and a branchless, loop-unrolled, cache-optimized bitwise-OR reduction (Algorithm B).

---

## 1. Algorithmic Breakdown & Game Theory

### Game Theory Principles
The game is played on $n$ heaps. A valid move consists of choosing a non-empty subset of heaps and removing exactly one coin from each selected heap. The player making the last move wins.

Let the state of the game be represented by the heap sizes $X = (x_1, x_2, \dots, x_n)$. We define:
- **P-positions (Losing)**: All heaps have an **even** number of coins ($x_i \pmod 2 = 0$ for all $i$).
- **N-positions (Winning)**: At least one heap has an **odd** number of coins (there exists some $x_i$ such that $x_i \pmod 2 \neq 0$).

#### Mathematical Induction Proof:
1. **Terminal State**: The game ends when all heaps are empty $(0, 0, \dots, 0)$. Since $0$ is even, the terminal state is a P-position.
2. **Transition from P to N**: If a player starts at a P-position, they must select a subset of $k \ge 1$ non-empty heaps and remove 1 coin from each. Because $even - 1 = odd$, these $k$ heaps become odd. The remaining unselected heaps remain even. Thus, the new state will contain at least one odd heap, which is an N-position.
3. **Transition from N to P**: If a player starts at an N-position, there is at least one odd heap. Since odd numbers are $\ge 1$, all odd heaps are non-empty. The player can select *exactly all the odd heaps* and remove 1 coin from each. This transforms all odd heaps to even ($odd - 1 = even$) while keeping all already-even heaps even. This leaves the opponent with a P-position.
4. **Conclusion**: Assuming optimal play, the first player wins if and only if the starting state is an N-position (at least one odd heap). Otherwise, the second player wins.

---

### Low-Level Design & Terminology

This project implements two distinct systems-level algorithms to check this condition on a contiguous buffer:

```
Algorithm A (Conditional Scan):
[ Even ] -> [ Even ] -> [ Odd ] -(Short-circuit!)-> First wins
                              ^ Branch misprediction risk

Algorithm B (Branchless unrolled OR-Reduction):
[ Even | Even | Odd | Even | Even | Even | Even | Even ]
 \____________________  ____________________________/
                      \/
               Bitwise OR-Accumulator (8-way unrolled) -> LSB check
```

#### Algorithm A: Conditional Short-Circuiting Scan
We iterate sequentially through the memory slice of heaps using a raw index offset `offset_idx`.
* We load the value `val_lookup = heaps[offset_idx]`.
* We filter the least significant bit using a bitmask filter `bitmask_filter = 1u32`.
* If `(val_lookup & bitmask_filter) != 0`, we immediately short-circuit and return `true` (first player wins).
* If we reach the end of the `stride_length` without short-circuiting, we return `false` (second player wins).

#### Algorithm B: Branchless Loop-Unrolled Bitwise-OR Reduction
Instead of branching on each element, this algorithm accumulates the states of all elements by taking their bitwise OR.
* We initialize `accumulated_or = 0u32`.
* To maximize **Instruction-Level Parallelism (ILP)**, we process the array in strides of 8. The loop body computes:
  ```rust
  accumulated_or |= heaps[offset_idx]
      | heaps[offset_idx + 1]
      | heaps[offset_idx + 2]
      | heaps[offset_idx + 3]
      | heaps[offset_idx + 4]
      | heaps[offset_idx + 5]
      | heaps[offset_idx + 6]
      | heaps[offset_idx + 7];
  ```
* Any remainder is accumulated sequentially.
* Finally, we check if `(accumulated_or & bitmask_filter) != 0`.
* **Zero Branches**: The loop has zero internal conditional branches, completely eliminating branch mispredictions and enabling compiler-driven auto-vectorization (SIMD).

---

## 2. Asymptotic Complexity

Let $N$ be the number of heaps in a test case.

| Metric | Algorithm A (Conditional Scan) | Algorithm B (Branchless OR-Reduction) |
| :--- | :--- | :--- |
| **Best-case Time** | $O(1)$ (when `heaps[0]` is odd) | $O(N)$ (must process entire array) |
| **Worst-case Time**| $O(N)$ (when all heaps are even) | $O(N)$ (deterministic execution) |
| **Average-case Time**| $O(1)$ (for random inputs, short-circuits in $O(1)$ steps) | $O(N)$ (deterministic execution) |
| **Space Complexity** | $O(1)$ auxiliary space | $O(1)$ auxiliary space |

---

## 3. Hardware & Memory Analysis

### Caching Behavior & Memory Locality
1. **Spatial Locality**: Both algorithms access heap sizes stored in a flat, contiguous heap-allocated `Vec<u32>`. The CPU loads data from RAM in **64-byte cache lines**. Since each `u32` is 4 bytes, a single cache line contains 16 consecutive heap sizes. When the CPU accesses `heaps[0]`, the hardware prefetcher automatically pulls the subsequent 15 elements into the L1 data cache. Both algorithms perform sequential streaming reads, achieving a 100% cache-line utilization rate.
2. **Temporal Locality**: The input data is processed in a single pass. The `heaps_buffer` vector is pre-allocated and cleared between test cases, ensuring that the same memory region is reused. This keeps the buffer hot in the CPU L1/L2 caches across subsequent test cases.
3. **No Pointer Indirections**: Unlike node-based structures (like linked lists or binary trees), our design avoids pointer chasing entirely. There are no virtual table lookups or scattered heap allocations, ensuring zero cache thrashing.

### CPU Pipeline & Branching Mechanics
* **Branch Predictor Stalls**: Modern CPUs rely on deep execution pipelines. When a conditional branch (like `if x % 2 != 0`) is encountered, the CPU guesses the outcome.
  * If the guess is correct, execution continues smoothly.
  * If the guess is incorrect (**branch misprediction**), the CPU must flush its entire pipeline, discarding partially executed instructions. This incurs a penalty of **15–20 clock cycles**.
* **Branchless Advantage**: In Algorithm B, the loop body compiles into pure bitwise OR instructions (`or` on x86, or vector ORs under SIMD). There are no conditional branches. The CPU pipeline executes at maximum frequency without ever stalling due to mispredictions.
* **Instruction-Level Parallelism (ILP) & Loop Unrolling**: By unrolling the loop by a factor of 8, we reduce the loop control branch overhead (incrementing `offset_idx` and checking if it's less than `limit`) by 8x. The CPU can execute multiple independent OR operations in parallel on its execution units.

---

## 4. Compilation & Local Run

### Prerequisites
* Rust toolchain (stable).

### Commands

1. **Run Unit Tests**:
   ```bash
   cargo test
   ```

2. **Run Benchmarks**:
   ```bash
   cargo bench
   ```

3. **Production Release Build**:
   ```bash
   cargo build --release
   ```
   The binary will be compiled under `target/release/another_game`.
