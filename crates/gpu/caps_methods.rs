//! Methods of the types [`crate::caps`] declares.

use crate::caps::*;
use crate::format::Format;

impl FormatCaps {
    /// Whether a texture of `format` may have `count` samples.
    pub fn takes_samples(&self, format: Format, count: u32) -> bool {
        // A power of two above 128 keeps none of its bits in the byte of counts.
        count.is_power_of_two() && self.samples[format as usize] & (count as u8) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_counts_are_per_format() {
        let mut caps = FormatCaps {
            uses: [FormatUse::empty(); crate::format::FORMAT_COUNT],
            samples: [0b1; crate::format::FORMAT_COUNT],
        };
        caps.samples[Format::Rgba8Unorm as usize] = 0b1101;
        assert!(caps.takes_samples(Format::Rgba8Unorm, 1));
        assert!(caps.takes_samples(Format::Rgba8Unorm, 4));
        assert!(caps.takes_samples(Format::Rgba8Unorm, 8));
        assert!(!caps.takes_samples(Format::Rgba8Unorm, 2));
        assert!(!caps.takes_samples(Format::Rgba8Unorm, 3));
        assert!(!caps.takes_samples(Format::Rgba8Unorm, 256));
        assert!(!caps.takes_samples(Format::R32Float, 4));
        // Every count up to 128 held: 128 is taken, 256 and 512 never.
        caps.samples[Format::R8Unorm as usize] = 0xff;
        assert!(caps.takes_samples(Format::R8Unorm, 128));
        assert!(!caps.takes_samples(Format::R8Unorm, 256));
        assert!(!caps.takes_samples(Format::R8Unorm, 512));
        assert!(!caps.takes_samples(Format::R8Unorm, 0));
    }
}
