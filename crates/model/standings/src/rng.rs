/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 13:48:26.690145
+ Revised: 	2026/12/25 17:59:58.388654
*/

//! A small seeded generator (SplitMix64): the same seed gives the same numbers on every target, wasm included.

/// The `SplitMix64` generator.
#[derive(Debug, Clone)]
pub struct SplitMix(u64);

impl SplitMix {
    /// A generator from `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from `0` up to `below` (exclusive); `below` must be at least 1.
    pub fn below(&mut self, below: usize) -> usize {
        let limit = u64::MAX - (u64::MAX % below as u64);
        loop {
            let value = self.next_u64();
            if value < limit {
                #[expect(clippy::cast_possible_truncation, reason = "the remainder is below `below`, a usize")]
                let index = (value % below as u64) as usize;
                return index;
            }
        }
    }

    /// A fair coin.
    pub fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    /// True with the chance `share` (0.0 never, 1.0 always).
    pub fn chance(&mut self, share: f64) -> bool {
        // 32 random bits are exact in an f64
        let drawn = (self.next_u64() >> 32) as u32;
        f64::from(drawn) < share * 4_294_967_296.0
    }

    /// Shuffles `items` in place (Fisher–Yates).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}
