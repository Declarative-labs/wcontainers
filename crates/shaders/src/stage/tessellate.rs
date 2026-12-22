//! The tessellator's run time: three dispatches of `tessellator.wgsl` over a draw's patches, which
//! leave the domain points, the indices joining them and an indexed indirect draw of them in buffers
//! the tessellator owns.

use super::helper::{Owned, StageError, grow};
use super::{RECORD_SLOT_BYTES, WORKGROUP, tess};
use crate::build::WORD;
use core::mem::size_of;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, RingKind, draw::DispatchCall, draw::DispatchGroups,
    resource::BindingEntry, resource::BindingResource, resource::BufferRange,
    resource::BufferUsage, shader::Program, shader::StageSet,
};

/// The fixed-function tessellator's state, as a hull shader declares it (`StageExtras::Hull`'s
/// numbering).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tessellation {
    /// Triangle (0), quad (1) or isoline (2).
    pub domain: u8,
    /// Integer (0), powers of two (1), fractional odd (2), fractional even (3).
    pub partitioning: u8,
    /// Points (0), lines (1), clockwise (2) or counter-clockwise (3) triangles.
    pub output: u8,
    /// The largest factor the hull shader declares; every factor it writes is clamped to it.
    pub max_factor: f32,
}

/// The tessellator program and its output buffers, grown as draws need.
pub struct Tessellator<B: Gpu> {
    program: B::Program,
    counts: Option<Owned<B>>,
    points: Option<Owned<B>>,
    indices: Option<Owned<B>>,
}

/// The tessellator program's values (`tessellator.wgsl`'s `Values`), for its layout.
#[repr(C)]
#[allow(dead_code, reason = "read through its layout")]
struct Values {
    patches: u32,
    mode: u32,
    domain: u32,
    partitioning: u32,
    output: u32,
    primitives: u32,
    rotate: u32,
    pad: u32,
}

/// The program's passes in order, chosen by `Values::mode`: counting each patch's points and indices,
/// the scan giving each patch its first ones (one workgroup), and writing them.
const MODES: [u32; 3] = [0, 1, 2];
const SCAN_MODE: u32 = MODES[1];

/// Its bindings: its values, the hull stage's patches, the counts (the indirect draw first), the
/// points and the indices.
const TESSELLATOR_VALUES_BINDING: u32 = 0;
const TESSELLATOR_HULL_BINDING: u32 = 1;
const TESSELLATOR_COUNTS_BINDING: u32 = 2;
const TESSELLATOR_POINTS_BINDING: u32 = 3;
const TESSELLATOR_INDICES_BINDING: u32 = 4;

/// The bytes the counts, the points and the indices of `patches` patches take, each patch of at most
/// `per_points` points and `per_indices` indices: two counts a patch past the draw's arguments, a record slot a
/// point, and a word an index past the header.
fn buffer_bytes(patches: u32, (per_points, per_indices): (u32, u32)) -> [u64; 3] {
    let [patches, per_points, per_indices] = [patches, per_points, per_indices].map(u64::from);
    let words = |count: u64| count * u64::from(WORD);
    [
        words(u64::from(tess::COUNTS_BASE) + 2 * patches),
        patches * per_points * u64::from(RECORD_SLOT_BYTES),
        words(patches * per_indices + u64::from(tess::INDEX_HEADER)),
    ]
}

impl<B: Gpu> Tessellator<B> {
    pub fn new(backend: &mut B) -> Result<Self, StageError> {
        let shader = backend.create_shader(&super::tessellator_program()?)?;
        Ok(Tessellator {
            program: backend.create_program(&Program::Compute(&shader))?,
            counts: None,
            points: None,
            indices: None,
        })
    }

    /// Records the passes for `patches` patches (`primitives` per API instance) whose records are in
    /// `hull` (header first), each primitive's indices turned by `rotate` (`tessellator.wgsl`'s
    /// `Values::rotate`; 0 writes them as made). Afterwards [`Self::counts`] holds the indexed indirect draw of
    /// [`Self::indices`] (u32 point numbers) at offset 0, and [`Self::points`] the points.
    pub fn run(
        &mut self,
        backend: &mut B,
        t: &Tessellation,
        hull: BufferRange<&B::Buffer>,
        patches: u32,
        primitives: u32,
        rotate: u32,
    ) -> Result<(), StageError> {
        if t.domain > 2 || t.partitioning > 3 || t.output > 3 || (t.domain == 2 && t.output > 1) {
            return Err(StageError::Declaration);
        }
        let [counts_bytes, points_bytes, indices_bytes] =
            buffer_bytes(patches.max(1), tess::patch_bounds(t.max_factor));
        let usage = BufferUsage::STORAGE.union(BufferUsage::COPY_SRC);
        grow(
            backend,
            &mut self.counts,
            counts_bytes,
            usage.union(BufferUsage::INDIRECT),
        )?;
        grow(backend, &mut self.points, points_bytes, usage)?;
        grow(
            backend,
            &mut self.indices,
            indices_bytes,
            usage.union(BufferUsage::INDEX),
        )?;

        let limits = backend.caps().limits;
        let values = |mode: u32| -> [u8; size_of::<Values>()] {
            let words = [
                patches,
                mode,
                t.domain.into(),
                t.partitioning.into(),
                t.output.into(),
                primitives.max(1),
                rotate,
            ];
            let mut bytes = [0; size_of::<Values>()];
            for (b, w) in bytes.chunks_mut(size_of::<u32>()).zip(words) {
                b.copy_from_slice(&w.to_le_bytes());
            }
            bytes
        };
        let parts = MODES.map(values);
        let mut offsets = [0u64; MODES.len()];
        let ring = backend.write_buffer_ring(
            RingKind::Data,
            &parts.each_ref().map(|p| &p[..]),
            limits.min_uniform_offset_alignment,
            &mut offsets,
        )?;
        let groups = patches.div_ceil(WORKGROUP);
        for (mode, offset) in MODES.into_iter().zip(offsets) {
            let entries = [
                BindingEntry {
                    binding: TESSELLATOR_VALUES_BINDING,
                    stages: StageSet::COMPUTE,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &ring,
                        offset,
                        size: size_of::<Values>() as u64,
                    }),
                },
                BindingEntry {
                    binding: TESSELLATOR_HULL_BINDING,
                    stages: StageSet::COMPUTE,
                    resource: BindingResource::StorageBuffer {
                        range: hull,
                        writable: false,
                    },
                },
                storage(
                    TESSELLATOR_COUNTS_BINDING,
                    &self.counts.as_ref().unwrap().buffer,
                    counts_bytes,
                ),
                storage(
                    TESSELLATOR_POINTS_BINDING,
                    &self.points.as_ref().unwrap().buffer,
                    points_bytes,
                ),
                storage(
                    TESSELLATOR_INDICES_BINDING,
                    &self.indices.as_ref().unwrap().buffer,
                    indices_bytes,
                ),
            ];
            let set = backend.create_binding_set(&entries)?;
            let mut sets = [None; MAX_BINDING_SETS];
            sets[super::STAGE_SET as usize] = Some(&set);
            backend.dispatch(&DispatchCall {
                program: &self.program,
                bindings: sets,
                immediates: &[],
                groups: DispatchGroups::Direct([if mode == SCAN_MODE { 1 } else { groups }, 1, 1]),
            })?;
        }
        Ok(())
    }

    /// The counts, points and indices buffers with their sizes, after a run.
    pub(super) fn owned(&self) -> (&Owned<B>, &Owned<B>, &Owned<B>) {
        let ran = "the tessellator ran";
        (
            self.counts.as_ref().expect(ran),
            self.points.as_ref().expect(ran),
            self.indices.as_ref().expect(ran),
        )
    }

    /// Releases its program and buffers.
    pub fn destroy(self, backend: &mut B) {
        use wcontainers_gpu::Object;
        backend.destroy(Object::Program(self.program));
        for owned in [self.counts, self.points, self.indices]
            .into_iter()
            .flatten()
        {
            backend.destroy(Object::Buffer(owned.buffer));
        }
    }

    /// The indexed indirect draw's arguments (five words at offset 0), the draw's point total (word
    /// 5), and from word [`tess::COUNTS_BASE`] each patch's first point and first index.
    pub fn counts(&self) -> Option<&B::Buffer> {
        self.counts.as_ref().map(|o| &o.buffer)
    }

    /// The points: four u32 each, u and v (f32 bits), the patch's number in the draw and its
    /// primitive number in its API instance.
    pub fn points(&self) -> Option<&B::Buffer> {
        self.points.as_ref().map(|o| &o.buffer)
    }

    /// The indices: the draw's index total, then from word [`tess::INDEX_HEADER`] u32 point numbers,
    /// three per triangle, two per line, one per point.
    pub fn indices(&self) -> Option<&B::Buffer> {
        self.indices.as_ref().map(|o| &o.buffer)
    }
}

fn storage<B: Gpu>(binding: u32, buffer: &B::Buffer, size: u64) -> BindingEntry<'_, B> {
    BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource: BindingResource::StorageBuffer {
            range: BufferRange {
                buffer,
                offset: 0,
                size,
            },
            writable: true,
        },
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::evaluator::{Machine, Value, f, i, u};
    use wcontainers_gpu::{Object, StandaloneGpu};
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};

    /// A recorder whose limit on a workgroup's variables the tessellator's program is within.
    pub(crate) fn recorder() -> Recorder {
        let with =
            |caps| <Recorder as StandaloneGpu>::new(RecorderConfig { caps }).expect("a recorder");
        let mut caps = with(None).caps().clone();
        caps.limits.compute_workgroup_storage = u32::MAX;
        with(Some(caps))
    }

    /// Each object of `made` was released, once: the recorder names each one released again.
    pub(crate) fn released(b: &mut Recorder, made: &[<Recorder as Gpu>::Buffer]) {
        assert!(b.violations().is_empty(), "{:?}", b.violations());
        for &object in made {
            b.destroy(Object::Buffer(object));
        }
        assert_eq!(b.violations().len(), made.len(), "{:?}", b.violations());
    }

    /// Three patches of at most five points and seven indices: six counts after the eight words the draw's
    /// arguments take, fifteen slots of sixteen bytes, and twenty-one indices after
    /// their header of four words.
    #[test]
    fn each_buffer_holds_the_most_its_patches_make() {
        assert_eq!((tess::COUNTS_BASE, tess::INDEX_HEADER), (8, 4));
        assert_eq!(buffer_bytes(3, (5, 7)), [14 * 4, 15 * 16, 25 * 4]);
    }

    /// The tessellator program's function `name` of `arguments`, for an edge of an odd or an even number of
    /// segments (`parity`).
    fn asked(name: &str, arguments: Vec<Value>, parity: u32) -> u32 {
        let program = super::super::tessellator_program().expect("the program");
        let mut machine = Machine::new(&program.module);
        machine.set("parity", u(parity));
        machine.run(name, arguments).expect("a value").bits()
    }

    /// Factors at every edge of the tessellator's rules: zeros, denormals, halves of the last fixed place, ones
    /// and their neighbours, the largest that fits, infinities and NaNs of small and large payload, and each
    /// negated.
    fn factors() -> Vec<f32> {
        let step = 1.0 / 65536.0f32;
        let mut all: Vec<f32> = [
            [0.0, f32::from_bits(1), 1e-30, step / 4.0, step / 2.0],
            [step * 0.75, step, step * 1.5, step * 2.5, 0.3],
            [
                1.0f32.next_down(),
                1.0,
                1.0f32.next_up(),
                1.0 + step * 1.5,
                2.5,
            ],
            [7.7, 63.999, 64.0, 64.0f32.next_up(), 1000.123],
            [32767.998, 32768.0, 1e30, f32::INFINITY, f32::NAN],
        ]
        .concat();
        all.extend([0x7f80_0001, 0x7fff_ffff].map(f32::from_bits));
        all.extend(all.clone().into_iter().map(|v| -v));
        all
    }

    /// A factor culls its patch where it is not greater than zero, a NaN included; and one within bounds takes the
    /// lower for a NaN or a lesser factor and the upper for a greater, an infinity included.
    #[test]
    fn a_factor_is_culled_or_held_to_its_bounds() {
        for v in factors() {
            let above = v > 0.0;
            assert_eq!(asked("culls", [f(v)].into(), 0), u32::from(!above), "{v:e}");
            for (lower, upper) in [(1.0, 64.0), (2.0, 64.0), (1.0, 63.0)] {
                let held = asked("clamp_factor", [f(v), f(lower), f(upper)].into(), 0);
                // `max` and `min` give the other operand for a NaN.
                assert_eq!(held, v.max(lower).min(upper).to_bits(), "{v:e}");
            }
        }
    }

    /// A factor as 15.16 fixed point is the nearest, a tie the even one; negative ones are zero and those of 2^15
    /// and more the largest number.
    #[test]
    fn a_factor_is_rounded_to_the_nearest_fixed_point() {
        for v in factors().into_iter().filter(|v| !v.is_nan()) {
            let exact = f64::from(v) * 65536.0;
            let want = match v {
                v if v >= 32768.0 => u32::MAX,
                v if v <= 0.0 => 0,
                _ => exact.round_ties_even() as u32,
            };
            assert_eq!(asked("float_to_fixed", [f(v)].into(), 0), want, "{v:e}");
        }
    }

    /// In fixed point, a number's floor and ceiling are the whole numbers either side of it, itself where whole; it
    /// reads back as a float of its value; and an edge of a factor takes twice half the factor rounded up, and one
    /// point more, or for an odd number of segments twice half of one more than the factor rounded up.
    #[test]
    fn fixed_point_numbers_round_to_whole_ones_and_count_points() {
        let one = 1u32 << 16;
        for whole in [0, 1, 2, 5, 31, 64] {
            for part in [0, 1, 2, 0x5555, 0x8000, 0xaaaa, 0xfffe, 0xffff] {
                let x = whole * one + part;
                let ask = |name, parity| asked(name, [u(x)].into(), parity);
                assert_eq!(ask("fxp_floor", 0), whole * one, "{x:#x}");
                assert_eq!(ask("fxp_ceil", 0), x.div_ceil(one) * one, "{x:#x}");
                let value = (f64::from(x) / 65536.0) as f32;
                assert_eq!(ask("fixed_to_float", 0), value.to_bits(), "{x:#x}");
                assert_eq!(ask("num_points_for", 0), 2 * x.div_ceil(2 * one) + 1);
                assert_eq!(ask("num_points_for", 1), 2 * (x + one).div_ceil(2 * one));
            }
        }
        for v in 0..70 {
            let rest = [64, 32, 16, 8, 4, 2, 1].into_iter().find(|p| *p <= v);
            let rest = v - rest.unwrap_or(0);
            assert_eq!(asked("remove_msb", [i(v)].into(), 0), rest.cast_unsigned());
        }
        assert_eq!(asked("remove_msb", [i(-3)].into(), 0), 0);
    }

    /// Destroying the tessellator releases its program and the buffers its runs left.
    #[test]
    fn a_destroyed_tessellator_releases_what_it_made() {
        let mut b = recorder();
        let mut t = Tessellator::new(&mut b).expect("the tessellator");
        for owned in [&mut t.counts, &mut t.points, &mut t.indices] {
            grow(&mut b, owned, 64, BufferUsage::STORAGE).expect("a buffer");
        }
        let [counts, points, indices] =
            [t.counts(), t.points(), t.indices()].map(|o| *o.expect("a buffer"));
        let made = [t.program, counts, points, indices];
        t.destroy(&mut b);
        released(&mut b, &made);
    }
}
