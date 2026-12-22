//! SplitMix64 random numbers shared by the real and fake `random` providers.

pub(crate) struct SplitMix64 {
    pub(crate) state: u64,
}

impl SplitMix64 {
    pub(crate) fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform value in `[0, n)` for `n > 0`: redraw until `z < floor(2^64 / n) * n`.
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        if n <= 1 {
            // n == 1 still consumes one draw.
            self.next_u64();
            return 0;
        }
        let limit = ((u64::MAX as u128 + 1) / (n as u128)) * (n as u128);
        loop {
            let z = self.next_u64();
            if (z as u128) < limit {
                return (z as u128 % n as u128) as u64;
            }
        }
    }
}

/// OS entropy for the real random provider; falls back to time and process id.
pub(crate) fn os_seed() -> u64 {
    use std::io::Read;
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let mut buf = [0u8; 8];
        if f.read_exact(&mut buf).is_ok() {
            return u64::from_le_bytes(buf);
        }
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let pid = std::process::id() as u64;
    nanos ^ pid.rotate_left(32)
}
