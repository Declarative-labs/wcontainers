//! Views of one storage buffer. dxil-spirv declares a raw or structured buffer once for each element
//! type its analysis finds the buffer read or written in (`analyze_aliased_access`: words, and
//! vectors of words where an access could be vectorised), each a variable of its own at the same
//! descriptor set and binding, and WGSL forbids two resource variables at one binding. These buffers
//! are bound scalar aligned with conservative vectorisation (`cpp/dxil.cpp`), under which dxil-spirv
//! accesses every one through its words alone (`build_buffer_access` blocks vectorisation unless a
//! physical pointer's alignment is known), so a vector view is declared and never used: each binding
//! keeps its first view, its words, and the others are dropped. A program using another view of a
//! storage buffer is refused by name. (A constant buffer's second
//! view, which dxil-spirv does use, is `components`'.)

use super::staged::{self, id, literal};
use crate::ConvertError;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use rspirv::dr::{self, Operand};
use spirv::{Decoration, Op};

/// The literal of decoration `d` on `target`, if decorated.
fn decorated(spirv: &dr::Module, target: u32, d: Decoration) -> Option<u32> {
    spirv
        .annotations
        .iter()
        .find(|i| staged::decorates(i, d) && id(i, staged::DECORATION_TARGET) == Some(target))
        .and_then(|i| literal(i, staged::DECORATION_LITERAL))
}

/// Keeps one storage buffer variable of each descriptor set and binding: the first, its words.
pub(super) fn merge(spirv: &mut dr::Module) -> Result<(), ConvertError> {
    let mut bindings: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    for i in &spirv.types_global_values {
        let (Op::Variable, Some(var)) = (i.class.opcode, i.result_id) else {
            continue;
        };
        let storage = Operand::StorageClass(spirv::StorageClass::StorageBuffer);
        if i.operands.get(staged::STORAGE_CLASS) != Some(&storage) {
            continue;
        }
        let set = decorated(spirv, var, Decoration::DescriptorSet);
        let binding = decorated(spirv, var, Decoration::Binding);
        if let (Some(set), Some(binding)) = (set, binding) {
            bindings.entry((set, binding)).or_default().push(var);
        }
    }
    let used: BTreeSet<u32> = spirv
        .functions
        .iter()
        .flat_map(|f| f.blocks.iter().flat_map(|b| &b.instructions))
        .flat_map(|i| i.operands.iter().filter_map(Operand::id_ref_any))
        .collect();
    // dxil-spirv declares a buffer's views words first (`analyze_aliased_access` declares each
    // element type in order of width and then of components), so the first view is the one used.
    let mut dropped = BTreeSet::new();
    for views in bindings.into_values() {
        let others = &views[1..];
        if others.iter().any(|v| used.contains(v)) {
            return Err(ConvertError::Unsupported(crate::refusal::ALIASED_VIEW));
        }
        dropped.extend(others.iter().copied());
    }
    spirv
        .types_global_values
        .retain(|i| !i.result_id.is_some_and(|r| dropped.contains(&r)));
    staged::forget(spirv, &|r| dropped.contains(&r));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SPIR-V dxil-spirv writes for the committed program `name` (tests/linux).
    fn spirv_of(name: &str) -> dr::Module {
        let dxil = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/linux")
                .join(format!("{name}.dxil")),
        )
        .unwrap();
        let (words, _) = super::super::to_spirv(&dxil, 0).unwrap();
        staged::load(&words).unwrap()
    }

    /// The (set, binding) of each variable with both, in order.
    fn bound(spirv: &dr::Module) -> Vec<(u32, u32)> {
        spirv
            .types_global_values
            .iter()
            .filter(|i| i.class.opcode == Op::Variable)
            .filter_map(|i| {
                let v = i.result_id?;
                Some((
                    decorated(spirv, v, Decoration::DescriptorSet)?,
                    decorated(spirv, v, Decoration::Binding)?,
                ))
            })
            .collect()
    }

    /// Whether a function of `spirv` names `v`.
    fn used(spirv: &dr::Module, v: u32) -> bool {
        spirv.functions.iter().any(|f| {
            f.blocks
                .iter()
                .flat_map(|b| &b.instructions)
                .any(|i| i.operands.contains(&Operand::IdRef(v)))
        })
    }

    /// Whether `spirv` still declares variable `v`.
    fn declared(spirv: &dr::Module, v: u32) -> bool {
        spirv
            .types_global_values
            .iter()
            .any(|i| i.class.opcode == Op::Variable && i.result_id == Some(v))
    }

    /// `cs_vector_views`' two buffers, each its views in declaration order: (words, vectors).
    fn views(spirv: &dr::Module) -> [(u32, u32); 2] {
        let mut bound: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
        for i in &spirv.types_global_values {
            if let (Op::Variable, Some(v)) = (i.class.opcode, i.result_id)
                && let (Some(set), Some(binding)) = (
                    decorated(spirv, v, Decoration::DescriptorSet),
                    decorated(spirv, v, Decoration::Binding),
                )
            {
                bound.entry((set, binding)).or_default().push(v);
            }
        }
        let pairs: Vec<(u32, u32)> = bound.into_values().map(|v| (v[0], v[1])).collect();
        assert_eq!(pairs.len(), 2, "{pairs:?}");
        for &(words, vectors) in &pairs {
            assert!(used(spirv, words) && !used(spirv, vectors));
        }
        [pairs[0], pairs[1]]
    }

    /// Sets the literal of decoration `d` on `target`, or with `None` removes that decoration.
    fn redecorate(spirv: &mut dr::Module, target: u32, d: Decoration, value: Option<u32>) {
        let on = |i: &dr::Instruction| {
            staged::decorates(i, d) && id(i, staged::DECORATION_TARGET) == Some(target)
        };
        match value {
            Some(value) => {
                for i in spirv.annotations.iter_mut().filter(|i| on(i)) {
                    i.operands[staged::DECORATION_LITERAL] = Operand::LiteralBit32(value);
                }
            }
            None => spirv.annotations.retain(|i| !on(i)),
        }
    }

    /// A storage buffer is one descriptor set and binding together: `cs_vector_views` with its
    /// second buffer's views moved to the first one's binding in the next set keeps each buffer's
    /// words, both used, and drops both vector views.
    #[test]
    fn views_are_grouped_by_set_and_binding_together() {
        let mut spirv = spirv_of("cs_vector_views");
        let [(w1, v1), (w2, v2)] = views(&spirv);
        let set = decorated(&spirv, w1, Decoration::DescriptorSet).unwrap();
        let binding = decorated(&spirv, w1, Decoration::Binding).unwrap();
        for v in [w2, v2] {
            redecorate(&mut spirv, v, Decoration::DescriptorSet, Some(set + 1));
            redecorate(&mut spirv, v, Decoration::Binding, Some(binding));
        }
        merge(&mut spirv).unwrap();
        let kept = [w1, v1, w2, v2].map(|v| declared(&spirv, v));
        assert_eq!(kept, [true, false, true, false]);
        let mut after = bound(&spirv);
        after.sort_unstable();
        assert_eq!(after, [(set, binding), (set + 1, binding)]);
    }

    /// A binding is refused when any view after its first is used, not only when all are: a third
    /// view of `cs_vector_views`' first buffer (a copy of its vector view) unused beside the vector
    /// view used for a length.
    #[test]
    fn one_used_view_of_two_dropped_is_refused() {
        let mut spirv = spirv_of("cs_vector_views");
        let [(_, vectors), _] = views(&spirv);
        let mut ids = staged::Ids::of(&spirv);
        let (third, length) = (ids.next(), ids.next());
        ids.store(&mut spirv);
        let at = spirv
            .types_global_values
            .iter()
            .position(|i| i.result_id == Some(vectors))
            .unwrap();
        let mut copy = spirv.types_global_values[at].clone();
        copy.result_id = Some(third);
        spirv.types_global_values.insert(at + 1, copy);
        let decorations: Vec<dr::Instruction> = spirv
            .annotations
            .iter()
            .filter(|i| id(i, staged::DECORATION_TARGET) == Some(vectors))
            .cloned()
            .map(|mut i| {
                i.operands[staged::DECORATION_TARGET] = Operand::IdRef(third);
                i
            })
            .collect();
        spirv.annotations.extend(decorations);
        let uint = spirv
            .types_global_values
            .iter()
            .find(|i| {
                i.class.opcode == Op::TypeInt
                    && i.operands == [Operand::LiteralBit32(u32::BITS), Operand::LiteralBit32(0)]
            })
            .and_then(|i| i.result_id)
            .unwrap();
        let block = &mut spirv.functions[0].blocks[0].instructions;
        let before_end = block.len() - 1;
        block.insert(
            before_end,
            dr::Instruction::new(
                Op::ArrayLength,
                Some(uint),
                Some(length),
                alloc::vec![Operand::IdRef(vectors), Operand::LiteralBit32(0)],
            ),
        );
        assert!(used(&spirv, vectors) && !used(&spirv, third));
        assert_eq!(
            merge(&mut spirv),
            Err(ConvertError::Unsupported(crate::refusal::ALIASED_VIEW))
        );
    }

    /// Only a variable with both a descriptor set and a binding is one view of a buffer: the
    /// vector view of `cs_vector_views`' first buffer (moved to set 0) with no set is kept, the
    /// other buffer's vector view dropped.
    #[test]
    fn a_view_with_no_set_is_no_buffers_view() {
        let mut spirv = spirv_of("cs_vector_views");
        let [(w1, v1), (w2, v2)] = views(&spirv);
        for v in [w1, v1] {
            redecorate(&mut spirv, v, Decoration::DescriptorSet, Some(0));
        }
        redecorate(&mut spirv, v1, Decoration::DescriptorSet, None);
        merge(&mut spirv).unwrap();
        let kept = [w1, v1, w2, v2].map(|v| declared(&spirv, v));
        assert_eq!(kept, [true, true, true, false]);
    }

    /// `cs_vector_views` reads and writes two structured buffers of float4, each of which
    /// dxil-spirv declares twice (words and vectors) at one binding and uses through its words: the
    /// merged module declares each binding once, and names no dropped view anywhere. The same
    /// program with a length taken through a dropped view too is refused by name.
    #[test]
    fn a_binding_keeps_the_one_view_its_program_uses() {
        let mut spirv = spirv_of("cs_vector_views");
        let mut before = bound(&spirv);
        before.sort_unstable();
        let distinct: BTreeSet<(u32, u32)> = before.iter().copied().collect();
        assert_eq!(before.len(), 2 * distinct.len(), "{before:?}");
        let used = |spirv: &dr::Module, v: u32| {
            spirv.functions.iter().any(|f| {
                f.blocks
                    .iter()
                    .flat_map(|b| &b.instructions)
                    .any(|i| i.operands.contains(&Operand::IdRef(v)))
            })
        };
        let unused: Vec<u32> = spirv
            .types_global_values
            .iter()
            .filter(|i| i.class.opcode == Op::Variable)
            .filter_map(|i| i.result_id)
            .filter(|&v| decorated(&spirv, v, Decoration::Binding).is_some() && !used(&spirv, v))
            .collect();
        assert_eq!(unused.len(), distinct.len());
        let mut twice = spirv.clone();
        merge(&mut spirv).unwrap();
        let after: BTreeSet<(u32, u32)> = bound(&spirv).into_iter().collect();
        assert_eq!((bound(&spirv).len(), after), (distinct.len(), distinct));
        for &v in &unused {
            let mentioned = spirv
                .all_inst_iter()
                .any(|i| i.result_id == Some(v) || i.operands.contains(&Operand::IdRef(v)));
            assert!(!mentioned, "{v}");
        }
        // A length taken through a view the program did not use: two views of one binding used.
        let uint = twice
            .types_global_values
            .iter()
            .find(|i| {
                i.class.opcode == Op::TypeInt
                    && i.operands == [Operand::LiteralBit32(u32::BITS), Operand::LiteralBit32(0)]
            })
            .and_then(|i| i.result_id)
            .unwrap();
        let mut ids = staged::Ids::of(&twice);
        let length = ids.next();
        ids.store(&mut twice);
        let block = &mut twice.functions[0].blocks[0].instructions;
        let before_end = block.len() - 1;
        block.insert(
            before_end,
            dr::Instruction::new(
                Op::ArrayLength,
                Some(uint),
                Some(length),
                alloc::vec![Operand::IdRef(unused[0]), Operand::LiteralBit32(0)],
            ),
        );
        assert_eq!(
            merge(&mut twice),
            Err(ConvertError::Unsupported(crate::refusal::ALIASED_VIEW))
        );
    }

    /// Of three views of one buffer the first may be used, however often and beside what else; any other used is refused.
    #[test]
    fn any_view_but_the_first_is_refused_where_it_is_used() -> Result<(), dr::Error> {
        use spirv::{AddressingModel, Capability, FunctionControl, MemoryModel, StorageClass};
        for used in 0..3 {
            for place in 0..3 {
                let mut b = dr::Builder::new();
                b.capability(Capability::Shader);
                b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
                let void = b.type_void();
                let function = b.type_function(void, []);
                let word = b.type_int(32, 0);
                let array = b.type_runtime_array(word);
                let block = b.type_struct([array]);
                let pointer = b.type_pointer(None, StorageClass::StorageBuffer, block);
                let mut views = [0; 3];
                for view in &mut views {
                    *view = b.variable(pointer, None, StorageClass::StorageBuffer, None);
                    b.decorate(*view, Decoration::DescriptorSet, [Operand::LiteralBit32(0)]);
                    b.decorate(*view, Decoration::Binding, [Operand::LiteralBit32(4)]);
                }
                b.begin_function(void, None, FunctionControl::NONE, function)?;
                b.begin_block(None)?;
                for n in 0..3 {
                    let view = if n == place { views[used] } else { views[0] };
                    b.array_length(word, None, view, 0)?;
                }
                b.ret()?;
                b.end_function()?;
                let mut spirv = b.module();
                let want = match used {
                    0 => Ok(()),
                    _ => Err(ConvertError::Unsupported(crate::refusal::ALIASED_VIEW)),
                };
                assert_eq!(merge(&mut spirv), want, "view {used} at {place}");
            }
        }
        Ok(())
    }
}
