//! Methods of the types [`crate::state`] declares.

use crate::state::{BlendDesc, RenderTargetBlend};

impl BlendDesc {
    /// What is done with the colour target at `slot`: the first one's where the block is the same for all.
    pub fn target(&self, slot: usize) -> &RenderTargetBlend {
        &self.targets[if self.same_for_all { 0 } else { slot }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ColorWrites;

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
