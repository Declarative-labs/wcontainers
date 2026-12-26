//! Methods of the types [`crate::state`] declares.

use crate::error::GpuError;
use crate::state::{BlendDesc, RenderTargetBlend, VertexLayoutDesc};

impl BlendDesc {
    /// What is done with the colour target at `slot`: the first one's where the block is the same for all.
    pub fn target(&self, slot: usize) -> &RenderTargetBlend {
        &self.targets[if self.same_for_all { 0 } else { slot }]
    }
}

impl VertexLayoutDesc {
    /// Refuses an attribute of a stream the layout lacks, and two at one location, which one program input cannot read.
    pub fn check(&self) -> Result<(), GpuError> {
        let named = || self.attributes.iter().flatten();
        for (n, a) in named().enumerate() {
            if !matches!(self.streams.get(usize::from(a.stream)), Some(Some(_))) {
                return Err(GpuError::Invalid(
                    "an attribute names a stream the layout lacks",
                ));
            }
            if named().take(n).any(|b| b.location == a.location) {
                return Err(GpuError::Invalid("two attributes at one location"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{ColorWrites, StepMode, VertexAttribute, VertexFormat, VertexStream};

    /// Each attribute is of a stream the layout has, and no two are at one location, wherever they are among the others.
    #[test]
    fn a_layouts_attributes_have_their_streams_and_a_location_each() {
        let check = |attributes: [Option<(u32, u8)>; 4]| {
            let mut desc = VertexLayoutDesc {
                streams: [None; crate::MAX_VERTEX_STREAMS],
                attributes: [None; crate::MAX_VERTEX_STREAMS],
            };
            for stream in [0, 2] {
                desc.streams[stream] = Some(VertexStream {
                    stride: 8,
                    step: StepMode::Vertex,
                });
            }
            for (slot, a) in desc.attributes.iter_mut().zip(attributes) {
                *slot = a.map(|(location, stream)| VertexAttribute {
                    location,
                    stream,
                    offset: 0,
                    format: VertexFormat::Float32x2,
                });
            }
            desc.check()
        };
        assert_eq!(check([None; 4]), Ok(()));
        assert_eq!(
            check([Some((3, 0)), None, Some((0, 2)), Some((1, 2))]),
            Ok(())
        );
        let lacks = Err(GpuError::Invalid(
            "an attribute names a stream the layout lacks",
        ));
        for stream in [1, 3, u8::MAX] {
            assert_eq!(
                check([Some((0, stream)), Some((1, 0)), Some((2, 2)), None]),
                lacks
            );
            assert_eq!(
                check([Some((0, 0)), Some((1, stream)), Some((2, 2)), None]),
                lacks
            );
            assert_eq!(
                check([Some((0, 0)), None, Some((1, 2)), Some((2, stream))]),
                lacks
            );
        }
        let twice = Err(GpuError::Invalid("two attributes at one location"));
        assert_eq!(
            check([Some((5, 0)), Some((5, 2)), Some((1, 0)), Some((2, 0))]),
            twice
        );
        assert_eq!(
            check([Some((5, 0)), Some((1, 2)), None, Some((5, 0))]),
            twice
        );
        assert_eq!(
            check([Some((1, 0)), Some((5, 2)), Some((5, 0)), Some((2, 0))]),
            twice
        );
        assert_eq!(
            check([Some((1, 0)), Some((2, 2)), Some((5, 0)), Some((5, 0))]),
            twice
        );
    }

    /// Each target has its own, but where the block is the same for all every one has the first's.
    #[test]
    fn a_target_has_its_own_blend_unless_all_share_the_first() {
        let writes = |writes| RenderTargetBlend {
            blend: None,
            writes,
        };
        let mut desc = BlendDesc {
            targets: [writes(ColorWrites::empty()); crate::MAX_COLOR_TARGETS],
            same_for_all: false,
            alpha_to_coverage: false,
            logic_op: None,
        };
        desc.targets[0] = writes(ColorWrites::all());
        for (same_for_all, second) in [(false, ColorWrites::empty()), (true, ColorWrites::all())] {
            desc.same_for_all = same_for_all;
            assert_eq!(desc.target(0).writes, ColorWrites::all());
            assert_eq!(desc.target(1).writes, second, "{same_for_all}");
        }
    }
}
