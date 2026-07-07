use std::io::{self, Read, Write, BufWriter};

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

/// Algorithm B: Branchless Loop-Unrolled Bitwise-OR Reduction.
/// Accumulates all heap sizes via a bitwise OR, unrolling by 8 to leverage
/// instruction-level parallelism (ILP) and prevent pipeline branch mispredictions.
/// Time Complexity: O(N) deterministic.
/// Space Complexity: O(1) auxiliary space.
#[inline]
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

fn main() -> io::Result<()> {
    // Fast raw I/O: pre-allocate memory buffer matching CSES input limit (up to ~4MB)
    let mut raw_buffer = Vec::with_capacity(4_194_304);
    io::stdin().read_to_end(&mut raw_buffer)?;

    let mut byte_cursor = 0;

    // Parse the total number of test cases
    let t = match next_u32(&raw_buffer, &mut byte_cursor) {
        Some(val_lookup) => val_lookup,
        None => return Ok(()),
    };

    // Buffered writer to group stdout output operations and minimize syscall overhead
    let stdout = io::stdout();
    let mut out_handle = BufWriter::with_capacity(65536, stdout.lock());

    // Pre-allocate a single contiguous heaps vector to avoid heap-allocation thrashing across test cases
    let mut heaps_buffer = Vec::with_capacity(200_000);

    for _ in 0..t {
        let n = match next_u32(&raw_buffer, &mut byte_cursor) {
            Some(val_lookup) => val_lookup as usize,
            None => break,
        };

        heaps_buffer.clear();
        for _ in 0..n {
            if let Some(val_lookup) = next_u32(&raw_buffer, &mut byte_cursor) {
                heaps_buffer.push(val_lookup);
            } else {
                break;
            }
        }

        // Solve current test case using branchless bitwise OR-reduction solver
        let first_wins = solve_branchless(&heaps_buffer);

        if first_wins {
            out_handle.write_all(b"first\n")?;
        } else {
            out_handle.write_all(b"second\n")?;
        }
    }

    out_handle.flush()?;
    Ok(())
}
