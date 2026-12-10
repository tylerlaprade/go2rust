//! internal/chacha8rand's block function, which Go writes in assembly:
//! its block_generic, the same computation in Rust (little-endian).

use crate::mem::Ptr;

fn qr(mut a: u32, mut b: u32, mut c: u32, mut d: u32) -> (u32, u32, u32, u32) {
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(16);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(12);
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(8);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(7);
    (a, b, c, d)
}

/// Four ChaCha8 blocks of the seed at the counter, interlaced as
/// [16][4]uint32 in the 32 words of buf.
pub fn block(seed: Ptr<[u64; 4]>, buf: Ptr<[u64; 32]>, counter: u32) {
    let seed = seed.load();
    let mut b = [[0u32; 4]; 16];
    let consts = [0x61707865u32, 0x3320646e, 0x79622d32, 0x6b206574];
    for (row, c) in consts.iter().enumerate() {
        b[row] = [*c; 4];
    }
    for k in 0..4 {
        b[4 + 2 * k] = [seed[k] as u32; 4];
        b[5 + 2 * k] = [(seed[k] >> 32) as u32; 4];
    }
    b[12] = [counter, counter.wrapping_add(1), counter.wrapping_add(2), counter.wrapping_add(3)];
    for i in 0..4 {
        let mut x: [u32; 16] = std::array::from_fn(|r| b[r][i]);
        for _ in 0..4 {
            (x[0], x[4], x[8], x[12]) = qr(x[0], x[4], x[8], x[12]);
            (x[1], x[5], x[9], x[13]) = qr(x[1], x[5], x[9], x[13]);
            (x[2], x[6], x[10], x[14]) = qr(x[2], x[6], x[10], x[14]);
            (x[3], x[7], x[11], x[15]) = qr(x[3], x[7], x[11], x[15]);
            (x[0], x[5], x[10], x[15]) = qr(x[0], x[5], x[10], x[15]);
            (x[1], x[6], x[11], x[12]) = qr(x[1], x[6], x[11], x[12]);
            (x[2], x[7], x[8], x[13]) = qr(x[2], x[7], x[8], x[13]);
            (x[3], x[4], x[9], x[14]) = qr(x[3], x[4], x[9], x[14]);
        }
        for r in 0..16 {
            // b4..b11 are added back to the key material; the rest are
            // stored as they are.
            b[r][i] = if (4..12).contains(&r) { b[r][i].wrapping_add(x[r]) } else { x[r] };
        }
    }
    let mut out = [0u64; 32];
    for r in 0..16 {
        out[2 * r] = b[r][0] as u64 | (b[r][1] as u64) << 32;
        out[2 * r + 1] = b[r][2] as u64 | (b[r][3] as u64) << 32;
    }
    buf.store(out);
}
