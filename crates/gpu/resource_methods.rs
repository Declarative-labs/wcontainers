//! Methods of the types [`crate::resource`] declares, and the reason back ends give for a handle
//! that names no live object ([`GpuError::GONE`]).

use crate::error::GpuError;
use crate::resource::*;

impl GpuError {
    /// Why a back end refuses a call naming a destroyed object, or one it never made.
    pub const GONE: &'static str =
        "a handle names an object destroyed before, or one this back end never made";
}

impl Extent {
    /// Whether a copy of it moves no texel: one of its sides is zero.
    pub fn is_empty(&self) -> bool {
        [self.width, self.height, self.depth_or_layers].contains(&0)
    }
}

impl TextureDesc {
    /// Whether `samples` a texel are several.
    pub fn multisampled(samples: u32) -> bool {
        samples > 1
    }

    /// How large level `mip` is: its texels across and down, and its slices in 3D, any other texture's layers.
    pub fn level(&self, mip: u32) -> Extent {
        let side = |n: u32| n.checked_shr(mip).unwrap_or(0).max(1);
        Extent {
            width: side(self.width),
            height: side(self.height),
            depth_or_layers: match self.dimension {
                TextureDimension::D3 => side(self.depth_or_layers),
                TextureDimension::D2 => self.depth_or_layers,
            },
        }
    }

    /// The dimension a view of the whole texture has: `Cube` for a cube texture of six layers,
    /// `CubeArray` for more, `D2Array` for a 2D texture of several layers, otherwise `D2` or `D3`.
    pub fn own_view(&self) -> ViewDimension {
        match (self.dimension, self.cube, self.depth_or_layers) {
            (TextureDimension::D3, _, _) => ViewDimension::D3,
            (TextureDimension::D2, true, 6) => ViewDimension::Cube,
            (TextureDimension::D2, true, _) => ViewDimension::CubeArray,
            (TextureDimension::D2, false, 1) => ViewDimension::D2,
            (TextureDimension::D2, false, _) => ViewDimension::D2Array,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One sample a texel is one, whatever the count of a texture of several.
    #[test]
    fn every_count_past_one_is_of_several_samples() {
        for samples in [2, 4, 8, 16] {
            assert!(TextureDesc::multisampled(samples), "{samples}");
        }
        assert!(!TextureDesc::multisampled(1));
    }

    /// Each level is half as wide and high as the one before, and half as deep in 3D, rounded down and never below one texel;
    /// layers stay.
    #[test]
    fn a_level_halves_each_side_down_to_a_texel() {
        let mut desc = TextureDesc {
            dimension: TextureDimension::D2,
            format: crate::format::Format::Rgba8Unorm,
            width: 21,
            height: 6,
            depth_or_layers: 10,
            mip_levels: 5,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        };
        let sizes = |desc: &TextureDesc| {
            [0, 1, 2, 3, 4, 40].map(|mip| {
                let e = desc.level(mip);
                [e.width, e.height, e.depth_or_layers]
            })
        };
        assert_eq!(
            sizes(&desc),
            [
                [21, 6, 10],
                [10, 3, 10],
                [5, 1, 10],
                [2, 1, 10],
                [1, 1, 10],
                [1, 1, 10]
            ]
        );
        desc.dimension = TextureDimension::D3;
        assert_eq!(
            sizes(&desc),
            [
                [21, 6, 10],
                [10, 3, 5],
                [5, 1, 2],
                [2, 1, 1],
                [1, 1, 1],
                [1, 1, 1]
            ]
        );
    }
}
