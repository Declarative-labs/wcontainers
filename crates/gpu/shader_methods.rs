//! Methods of the types [`crate::shader`] declares.

use crate::shader::*;
use alloc::string::String;

impl ShaderModule {
    /// The content key of the entry point `entry` of the WGSL module `source`: BLAKE3 of the two.
    pub(crate) fn wgsl_key(source: &str, entry: &str) -> [u8; blake3::OUT_LEN] {
        *blake3::Hasher::new()
            .update(source.as_bytes())
            .update(entry.as_bytes())
            .finalize()
            .as_bytes()
    }

    /// The entry point `entry` of a WGSL module, for programs written in WGSL (built-ins, the present
    /// copy, tests).
    pub fn from_wgsl(
        source: &str,
        entry: &str,
        stage: ShaderStage,
    ) -> Result<Self, crate::error::GpuError> {
        let module = naga::front::wgsl::parse_str(source)
            .map_err(|_| crate::error::GpuError::Invalid("a WGSL module does not parse"))?;
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .map_err(|_| crate::error::GpuError::Invalid("a WGSL module does not validate"))?;
        Ok(ShaderModule {
            module,
            info,
            entry_point: String::from(entry),
            stage,
            key: Self::wgsl_key(source, entry),
        })
    }

    /// Where the module holds the entry point the shader names. Two stages may share a name, never one stage.
    pub fn entry(&self) -> Option<usize> {
        let stage = match self.stage {
            ShaderStage::Vertex => naga::ShaderStage::Vertex,
            ShaderStage::Fragment => naga::ShaderStage::Fragment,
            ShaderStage::Compute => naga::ShaderStage::Compute,
        };
        self.module
            .entry_points
            .iter()
            .position(|e| e.name == self.entry_point && e.stage == stage)
    }

    /// The entry point's output bindings, each with its array length (1 for what is not an array).
    pub fn outputs(&self) -> impl Iterator<Item = (naga::Binding, u32)> + '_ {
        let m = &self.module;
        let result = self
            .entry()
            .and_then(|i| m.entry_points[i].function.result.as_ref());
        let length = |ty: naga::Handle<naga::Type>| match m.types[ty].inner {
            naga::TypeInner::Array {
                size: naga::ArraySize::Constant(n),
                ..
            } => n.get(),
            _ => 1,
        };
        result.into_iter().flat_map(move |r| {
            let single = r.binding.clone().map(|b| (b, length(r.ty)));
            let fields = match &m.types[r.ty].inner {
                naga::TypeInner::Struct { members, .. } => &members[..],
                _ => &[],
            };
            single.into_iter().chain(
                fields
                    .iter()
                    .filter_map(move |f| Some((f.binding.clone()?, length(f.ty)))),
            )
        })
    }

    /// The colour targets a fragment shader has an output for, a bit a slot; none for another stage. WebGPU and WebGL refuse
    /// a draw into a target without one whose write mask is open.
    pub fn color_targets(&self) -> u8 {
        if self.stage != ShaderStage::Fragment {
            return 0;
        }
        self.outputs()
            .filter_map(|(b, _)| match b {
                naga::Binding::Location { location, .. } => 1u8.checked_shl(location),
                _ => None,
            })
            .fold(0, |all, slot| all | slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fragment program writes the targets its locations name, alone or in a structure, and none by its depth; a vertex
    /// program's locations are no targets.
    #[test]
    fn a_fragment_programs_locations_are_its_targets() {
        for (stage, source, targets) in [
            (ShaderStage::Fragment, "@fragment fn f() -> @location(2) vec4f { return vec4f(); }", 0b100),
            (
                ShaderStage::Fragment,
                "struct O { @location(0) a: vec4f, @builtin(frag_depth) d: f32, @location(7) b: vec2u }
                 @fragment fn f() -> O { return O(vec4f(), 0.5, vec2u()); }",
                0b1000_0001,
            ),
            (ShaderStage::Fragment, "@fragment fn f() -> @builtin(frag_depth) f32 { return 0.5; }", 0),
            (ShaderStage::Fragment, "@fragment fn f() {}", 0),
            (
                ShaderStage::Vertex,
                "struct O { @builtin(position) p: vec4f, @location(0) a: f32 }
                 @vertex fn f() -> O { return O(vec4f(), 1.0); }",
                0,
            ),
        ] {
            let module = ShaderModule::from_wgsl(source, "f", stage).expect("a program");
            assert_eq!(module.color_targets(), targets, "{source}");
        }
    }

    /// A program's content key is the hash of its text and then its entry point: two entry points of one module, or one of
    /// two modules, are two programs.
    #[test]
    fn a_programs_key_is_the_hash_of_its_text_and_entry_point() {
        let source = "@vertex fn a() -> @builtin(position) vec4f { return vec4f(); }
            @vertex fn b() -> @builtin(position) vec4f { return vec4f(1.0); }";
        for entry in ["a", "b"] {
            let module = ShaderModule::from_wgsl(source, entry, ShaderStage::Vertex);
            let module = module.expect("a program");
            let whole = [source, entry].concat();
            assert_eq!(module.key, *blake3::hash(whole.as_bytes()).as_bytes());
            assert_eq!(module.entry_point, entry);
        }
    }
}
