/// Trims leading and trailing whitespace from a raw byte slice.
/// Avoids any heap allocation or copy by returning a sub-slice.
#[inline]
pub fn trim_whitespace(raw_buffer: &[u8]) -> &[u8] {
    let mut start_idx = 0;
    let stride_length = raw_buffer.len();
    while start_idx < stride_length && raw_buffer[start_idx].is_ascii_whitespace() {
        start_idx += 1;
    }
    let mut end_idx = stride_length;
    while end_idx > start_idx && raw_buffer[end_idx - 1].is_ascii_whitespace() {
        end_idx -= 1;
    }
    &raw_buffer[start_idx..end_idx]
}

/// Parses the next integer from a raw byte slice, starting at the cursor index.
/// Mutates `byte_cursor` to point to the character after the parsed number.
#[inline]
pub fn next_u32(raw_buffer: &[u8], byte_cursor: &mut usize) -> Option<u32> {
    let stride_length = raw_buffer.len();
    // Skip leading whitespace
    while *byte_cursor < stride_length && raw_buffer[*byte_cursor].is_ascii_whitespace() {
        *byte_cursor += 1;
    }
    if *byte_cursor >= stride_length {
        return None;
    }
    let mut val_lookup = 0u32;
    while *byte_cursor < stride_length && !raw_buffer[*byte_cursor].is_ascii_whitespace() {
        val_lookup = val_lookup * 10 + (raw_buffer[*byte_cursor] - b'0') as u32;
        *byte_cursor += 1;
    }
    Some(val_lookup)
}

/// Algorithm A: Conditional Short-Circuiting Scan.
/// Sequentially checks each heap size and immediately returns true (first player wins)
/// if an odd value is encountered.
/// Time Complexity: O(N) worst-case, O(1) best-case.
/// Space Complexity: O(1) auxiliary space.
pub fn solve_conditional(heaps: &[u32]) -> bool {
    let stride_length = heaps.len();
    let bitmask_filter = 1u32;
    for offset_idx in 0..stride_length {
        let val_lookup = heaps[offset_idx];
        if (val_lookup & bitmask_filter) != 0 {
            return true;
        }
    }
    false
}

/// Algorithm B: Branchless Loop-Unrolled Bitwise-OR Reduction.
/// Accumulates all heap sizes via a bitwise OR, unrolling by 8 to leverage
/// instruction-level parallelism (ILP) and prevent pipeline branch mispredictions.
/// Time Complexity: O(N) deterministic.
/// Space Complexity: O(1) auxiliary space.
pub fn solve_branchless(heaps: &[u32]) -> bool {
    let stride_length = heaps.len();
    let bitmask_filter = 1u32;
    let mut accumulated_or = 0u32;

    let unroll_factor = 8;
    let limit = stride_length - (stride_length % unroll_factor);

    let mut offset_idx = 0;
    while offset_idx < limit {
        accumulated_or |= heaps[offset_idx]
            | heaps[offset_idx + 1]
            | heaps[offset_idx + 2]
            | heaps[offset_idx + 3]
            | heaps[offset_idx + 4]
            | heaps[offset_idx + 5]
            | heaps[offset_idx + 6]
            | heaps[offset_idx + 7];
        offset_idx += unroll_factor;
    }

    // Process remaining elements
    while offset_idx < stride_length {
        accumulated_or |= heaps[offset_idx];
        offset_idx += 1;
    }

    (accumulated_or & bitmask_filter) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_and_single() {
        let empty_heaps: [u32; 0] = [];
        assert_eq!(solve_conditional(&empty_heaps), false);
        assert_eq!(solve_branchless(&empty_heaps), false);

        let single_even = [42u32];
        assert_eq!(solve_conditional(&single_even), false);
        assert_eq!(solve_branchless(&single_even), false);

        let single_odd = [13u32];
        assert_eq!(solve_conditional(&single_odd), true);
        assert_eq!(single_odd[0] & 1, 1);
        assert_eq!(solve_branchless(&single_odd), true);
    }

    #[test]
    fn test_all_even() {
        let heaps = [2u32, 4, 10, 100, 2000, 44444];
        assert_eq!(solve_conditional(&heaps), false);
        assert_eq!(solve_branchless(&heaps), false);
    }

    #[test]
    fn test_all_odd() {
        let heaps = [1u32, 3, 5, 7, 9, 9999];
        assert_eq!(solve_conditional(&heaps), true);
        assert_eq!(solve_branchless(&heaps), true);
    }

    #[test]
    fn test_mixed_positions() {
        // Odd at the end
        let heaps1 = [2u32, 4, 6, 8, 10, 11];
        assert_eq!(solve_conditional(&heaps1), true);
        assert_eq!(solve_branchless(&heaps1), true);

        // Odd at the beginning
        let heaps2 = [3u32, 4, 6, 8, 10, 12];
        assert_eq!(solve_conditional(&heaps2), true);
        assert_eq!(solve_branchless(&heaps2), true);
    }

    #[test]
    fn test_parser() {
        let raw_buffer = b"  123   4567   0   12 \t\n";
        let mut byte_cursor = 0;
        assert_eq!(next_u32(raw_buffer, &mut byte_cursor), Some(123));
        assert_eq!(next_u32(raw_buffer, &mut byte_cursor), Some(4567));
        assert_eq!(next_u32(raw_buffer, &mut byte_cursor), Some(0));
        assert_eq!(next_u32(raw_buffer, &mut byte_cursor), Some(12));
        assert_eq!(next_u32(raw_buffer, &mut byte_cursor), None);
    }

    #[test]
    fn test_randomized_equivalence() {
        let mut seed = 12345u64;
        let mut rng = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            seed
        };

        for _ in 0..500 {
            let length = (rng() % 300) as usize + 1;
            let mut heaps = Vec::with_capacity(length);
            for _ in 0..length {
                // Generates mostly even or mostly odd depending on random coin flip
                let val = (rng() % 1_000_000) as u32;
                heaps.push(val);
            }
            let res_cond = solve_conditional(&heaps);
            let res_branchless = solve_branchless(&heaps);
            assert_eq!(
                res_cond, res_branchless,
                "Failed on random case: {:?}",
                heaps
            );
        }
    }
}
