# Empirical Benchmarking & Performance Analysis

This document provides a detailed performance analysis of the two solvers implemented for CSES Task 2208 ("Another Game"). Benchmarks were collected using the `criterion` crate on a large array size ($N = 100,000$).

---

## 1. Benchmark Execution Results

Below is a summary of the execution latencies for both solvers across three distinct input scenarios:

| Benchmark Case | Algorithm A (Conditional Scan) | Algorithm B (Branchless unrolled OR) | Speedup / Comparison |
| :--- | :--- | :--- | :--- |
| **All Evens** (Worst Case) | $89.95\ \mu\text{s}$ | $25.19\ \mu\text{s}$ | **Algorithm B is ~3.57x faster** |
| **Early Odd** (Best Case) | $1.63\ \text{ns}$ | $25.13\ \mu\text{s}$ | **Algorithm A is ~15,400x faster** |
| **Late Odd** (Worst Case) | $85.55\ \mu\text{s}$ | $25.85\ \mu\text{s}$ | **Algorithm B is ~3.31x faster** |

---

## 2. Micro-architectural Analysis

### Scenario A: All Evens
In this case, all $100,000$ values in the array are even numbers. Both algorithms must scan all elements to verify that there are no odd heaps.

1. **Algorithm A (Conditional Scan)**:
   * **Time**: $89.95\ \mu\text{s}$.
   * **Analysis**: Each element involves loading `heaps[idx]`, performing `& 1`, and testing if it is non-zero. Although the branch predictor eventually learns that the branch is *never* taken (leading to a low misprediction rate), the execution remains bounded by serial instruction execution and loop branch overhead.
2. **Algorithm B (Branchless OR-Reduction)**:
   * **Time**: $25.19\ \mu\text{s}$.
   * **Analysis**: 
     * **No Branches**: By accumulating the parity bit via `accumulated_or |= heaps[idx]`, we completely eliminate the check-and-jump instructions.
     * **Loop Unrolling (8x)**: The compiler reduces the number of loop-control jumps by 8x.
     * **Auto-Vectorization (SIMD)**: The LLVM backend auto-vectorizes this unrolled loop. On modern architectures, the compiler generates packed bitwise OR instructions (e.g., `vpor` on x86 using AVX/AVX2), allowing the CPU to process up to 8 elements (256 bits) in a single instruction cycle. This yields a massive **3.57x throughput increase**.

---

### Scenario B: Early Odd
Here, the very first element of the array is odd (`heaps[0] = 3`).

1. **Algorithm A (Conditional Scan)**:
   * **Time**: $1.63\ \text{ns}$ (essentially a single CPU cycle).
   * **Analysis**: The solver checks `heaps[0]`, finds that it is odd, and immediately returns `true`. It avoids scanning the rest of the $100,000$ elements, making it incredibly fast.
2. **Algorithm B (Branchless OR-Reduction)**:
   * **Time**: $25.13\ \mu\text{s}$.
   * **Analysis**: Because it is designed to be branchless and deterministic, it is forced to scan the entire array, regardless of where the odd element resides. Thus, it runs in the same $25\ \mu\text{s}$ window.

---

### Scenario C: Late Odd
Here, the odd element is located at the very end of the array (`heaps[99_999] = 3`).

1. **Algorithm A (Conditional Scan)**:
   * **Time**: $85.55\ \mu\text{s}$.
   * **Analysis**: Similar to the "All Evens" worst case, the loop must execute all $100,000$ iterations before it finally finds the odd element and short-circuits. It suffers from the same branch overhead and serial performance limits.
2. **Algorithm B (Branchless OR-Reduction)**:
   * **Time**: $25.85\ \mu\text{s}$.
   * **Analysis**: Deterministic speed remains consistent. It processes the elements using SIMD registers and finishes in $25.85\ \mu\text{s}$, achieving a **3.31x speedup** over the conditional approach.

---

## 3. Engineering Decisions for CSES Submission

For the CSES grading platform:
* The sum of $N$ across all test cases is $\le 2 \cdot 10^5$.
* In realistic test suites, we expect a mixture of cases. When $N$ is small, both algorithms finish in sub-microsecond time. When $N$ is large, if all elements are even, the branchless algorithm's 3.5x speedup is highly beneficial.
* Therefore, the **Branchless Loop-Unrolled solver** is selected as the default implementation in `src/main.rs` due to its high throughput and immunity to branch misprediction thrashing, ensuring consistent $O(N)$ execution times in the worst-case scenarios.
