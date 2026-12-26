//! A reference that shares no code with Mesa or the bridge: an evaluator of the trait's flat form (`Flat`), written
//! from NIR's documented meaning of each operation (nir_opcodes.py's descriptions, nir_intrinsics.py's sources) and
//! the bridge's comments on the flat form (flat.h). The suite runs a variant's flat form on inputs it chooses, with
//! buffers and textures it makes, and states what the outputs must be; so a step of the bridge that reads an argument
//! wrong gives an output the test can say is wrong, not only different.
//!
//! It takes what the suite's programs need: straight code, ifs and loops, registers, the ALU operations of 32-bit
//! values, stage loads and stores, emitted vertices, buffer loads through derefs, and texture size, level count,
//! texel loads and samples. A sample (of a float texture) reads the texture's one colour: the suite's float textures
//! hold one colour on every texel of every level, so no filtering rule is needed to know the right value.

use std::collections::BTreeMap;

use wcontainers_mesa_compiler::{Flat, FlatInstr, constants};

/// The four 32-bit words of a value (fewer used for a narrower one); a boolean is 0 or 1.
pub type Words = [u32; 4];

/// A texture the evaluator reads: its levels' sizes (width, height, layers), a texel of an integer texture by level
/// and place, and the one colour of a float texture.
#[derive(Clone, Debug)]
pub struct Texture {
    pub sizes: Vec<[u32; 3]>,
    pub integer: bool,
    pub colour: Words,
}

impl Texture {
    /// The texel the suite's integer textures hold: words that name the level and the place, so a test can say which
    /// texel was read (level 1000s, x 10s, y units; the four components 0 to 3 apart).
    pub fn texel(level: u32, x: u32, y: u32) -> Words {
        let base = level * 1000 + x * 10 + y;
        [base, base + 1, base + 2, base + 3]
    }
}

/// What a run gives: every vertex emitted (a geometry program) or the stage's outputs at its end (any other), each
/// output by (built-in, location) with the components written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outputs {
    pub values: BTreeMap<(u32, u32), Words>,
    pub written: BTreeMap<(u32, u32), u32>,
}

impl Outputs {
    /// The output at the built-in (or, for `BUILTIN_NONE`, at the generic location) as floats, None where not written.
    pub fn floats(&self, builtin: u32, location: u32) -> Option<[f32; 4]> {
        self.values.get(&(builtin, location)).map(|words| words.map(f32::from_bits))
    }
}

/// What the evaluator is given: stage inputs by (built-in, location), one value per input vertex, and generic inputs
/// by their component count where the location is the linker's (`generic`); uniform and storage buffers' words by
/// (set, binding); textures by (set, binding).
#[derive(Clone, Debug, Default)]
pub struct Given {
    pub inputs: BTreeMap<(u32, u32), Vec<Words>>,
    pub generic: BTreeMap<u32, Vec<Words>>,
    pub buffers: BTreeMap<(u32, u32), Vec<u32>>,
    pub textures: BTreeMap<(u32, u32), Texture>,
}

/// A value of the run: words, a place in memory (a deref), or a buffer's descriptor.
#[derive(Clone, Debug)]
enum Value {
    Words(Words),
    /// A variable (by index) and a byte offset into it, with the type now pointed at.
    Place { var: u32, buffer: Option<(u32, u32)>, offset: u32, type_: u32 },
    Resource { set: u32, binding: u32 },
}

/// Why a run stopped short.
pub type Refusal = String;

struct Run<'a> {
    flat: &'a Flat,
    given: &'a Given,
    values: BTreeMap<u32, Value>,
    registers: BTreeMap<u32, Words>,
    /// The words of the program's own variables (function and private), by variable and byte offset.
    memory: BTreeMap<(u32, u32), Words>,
    outputs: Outputs,
    emitted: Vec<Outputs>,
}

/// Each structured instruction's partner: an if's else, an else's end, a loop's end and an end's loop; and each
/// instruction's innermost loop.
struct Shape {
    partner: Vec<usize>,
    innermost_loop: Vec<Option<usize>>,
}

fn shape(instrs: &[FlatInstr]) -> Result<Shape, Refusal> {
    let mut partner = vec![usize::MAX; instrs.len()];
    let mut innermost_loop = vec![None; instrs.len()];
    let mut ifs: Vec<usize> = Vec::new();
    let mut loops: Vec<usize> = Vec::new();
    for (at, instr) in instrs.iter().enumerate() {
        innermost_loop[at] = loops.last().copied();
        match instr.kind {
            constants::FLAT_IF => ifs.push(at),
            constants::FLAT_ELSE => {
                let opened = *ifs.last().ok_or("an else outside an if")?;
                partner[opened] = at;
                ifs.pop();
                ifs.push(at);
            }
            constants::FLAT_END_IF => {
                let opened = ifs.pop().ok_or("an end of if outside an if")?;
                partner[opened] = at;
            }
            constants::FLAT_LOOP => loops.push(at),
            constants::FLAT_END_LOOP => {
                let opened = loops.pop().ok_or("an end of loop outside a loop")?;
                partner[opened] = at;
                partner[at] = opened;
            }
            _ => {}
        }
    }
    if ifs.is_empty() && loops.is_empty() { Ok(Shape { partner, innermost_loop }) } else { Err("an if or loop left open".to_string()) }
}

/// The most instructions one run takes (a loop that never ends is refused).
const STEPS: usize = 1_000_000;

/// Runs the flat form on what is given; the outputs at the end and every vertex emitted.
pub fn run(flat: &Flat, given: &Given) -> Result<(Outputs, Vec<Outputs>), Refusal> {
    let shape = shape(&flat.instrs)?;
    let mut run = Run { flat, given, values: BTreeMap::new(), registers: BTreeMap::new(), memory: BTreeMap::new(), outputs: Outputs::default(), emitted: Vec::new() };
    let mut pc = 0;
    let mut steps = 0;
    while pc < flat.instrs.len() {
        steps += 1;
        if steps > STEPS {
            return Err("more steps than a run takes".to_string());
        }
        let instr = &flat.instrs[pc];
        pc = match instr.kind {
            constants::FLAT_IF => {
                let condition = run.words(instr.src[0].def)?[0];
                if condition != 0 { pc + 1 } else { shape.partner[pc] + 1 }
            }
            // The end of the then-list: past the else-list.
            constants::FLAT_ELSE => shape.partner[pc] + 1,
            constants::FLAT_END_IF | constants::FLAT_LOOP => pc + 1,
            constants::FLAT_END_LOOP => shape.partner[pc] + 1,
            constants::FLAT_BREAK => shape.partner[shape.innermost_loop[pc].ok_or("a break outside a loop")?] + 1,
            constants::FLAT_CONTINUE => shape.innermost_loop[pc].ok_or("a continue outside a loop")? + 1,
            constants::FLAT_RETURN => flat.instrs.len(),
            _ => {
                run.step(instr)?;
                pc + 1
            }
        };
    }
    Ok((run.outputs, run.emitted))
}

fn float(word: u32) -> f32 {
    f32::from_bits(word)
}

fn bits(value: f32) -> u32 {
    value.to_bits()
}

fn signed(word: u32) -> i32 {
    i32::from_ne_bytes(word.to_ne_bytes())
}

fn word(value: i32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

fn truth(value: bool) -> u32 {
    u32::from(value)
}

fn name(instr: &FlatInstr) -> String {
    instr.name.as_deref().map(|bytes| String::from_utf8_lossy(bytes).into_owned()).unwrap_or_default()
}

impl Run<'_> {
    fn value(&self, def: u32) -> Result<&Value, Refusal> {
        self.values.get(&def).ok_or_else(|| format!("value {def} read before it is made"))
    }

    fn words(&self, def: u32) -> Result<Words, Refusal> {
        match self.value(def)? {
            Value::Words(words) => Ok(*words),
            other => Err(format!("value {def} is {other:?}, not words")),
        }
    }

    fn set(&mut self, instr: &FlatInstr, words: Words) {
        self.values.insert(instr.def, Value::Words(words));
    }

    /// Source `at` of an ALU instruction, its components picked by the swizzle.
    fn swizzled(&self, instr: &FlatInstr, at: usize) -> Result<Words, Refusal> {
        let source = &instr.src[at];
        let words = self.words(source.def)?;
        Ok(std::array::from_fn(|c| words[usize::from(source.swizzle[c] & 3)]))
    }

    fn step(&mut self, instr: &FlatInstr) -> Result<(), Refusal> {
        match instr.kind {
            constants::FLAT_CONST => {
                self.set(instr, instr.value);
                Ok(())
            }
            constants::FLAT_UNDEF => {
                self.set(instr, [0; 4]);
                Ok(())
            }
            constants::FLAT_ALU => self.alu(instr),
            constants::FLAT_DEREF => self.deref(instr),
            constants::FLAT_INTRINSIC => self.intrinsic(instr),
            constants::FLAT_TEX => self.tex(instr),
            _ => Err(format!("an instruction the reference does not take: {instr:?}")),
        }
    }

    fn alu(&mut self, instr: &FlatInstr) -> Result<(), Refusal> {
        let op = name(instr);
        let n = usize::try_from(instr.components).unwrap_or(4).clamp(1, 4);
        let sources = usize::try_from(instr.sources).unwrap_or(0);
        let mut s: Vec<Words> = Vec::with_capacity(sources);
        for at in 0..sources {
            s.push(self.swizzled(instr, at)?);
        }
        let first = |c: usize| s[0][c];
        let result: Words = match op.as_str() {
            "vec2" | "vec3" | "vec4" => std::array::from_fn(|c| if c < sources { s[c][0] } else { 0 }),
            "fdot2" | "fdot3" | "fdot4" => {
                let k = usize::from(op.as_bytes()[4] - b'0');
                let sum: f32 = (0..k).map(|c| float(s[0][c]) * float(s[1][c])).sum();
                [bits(sum), 0, 0, 0]
            }
            "ball_fequal2" | "ball_fequal3" | "ball_fequal4" | "ball_iequal2" | "ball_iequal3" | "ball_iequal4" => {
                let k = usize::from(op.as_bytes()[op.len() - 1] - b'0');
                let float_kind = op.contains('f');
                [truth((0..k).all(|c| if float_kind { float(s[0][c]) == float(s[1][c]) } else { s[0][c] == s[1][c] })), 0, 0, 0]
            }
            "bany_fnequal2" | "bany_fnequal3" | "bany_fnequal4" | "bany_inequal2" | "bany_inequal3" | "bany_inequal4" => {
                let k = usize::from(op.as_bytes()[op.len() - 1] - b'0');
                let float_kind = op.contains("fn");
                [truth((0..k).any(|c| if float_kind { float(s[0][c]) != float(s[1][c]) } else { s[0][c] != s[1][c] })), 0, 0, 0]
            }
            _ => {
                let mut out = [0; 4];
                for (c, slot) in out.iter_mut().enumerate().take(n) {
                    let a = first(c);
                    let b = s.get(1).map_or(0, |words| words[c]);
                    let d = s.get(2).map_or(0, |words| words[c]);
                    *slot = componentwise(&op, a, b, d).ok_or_else(|| format!("an operation the reference does not take: {op}"))?;
                }
                out
            }
        };
        self.set(instr, result);
        Ok(())
    }

    fn deref(&mut self, instr: &FlatInstr) -> Result<(), Refusal> {
        let made = match instr.op {
            constants::DEREF_VAR => {
                let var = instr.value[0];
                let declared = self.flat.vars.get(usize::try_from(var).unwrap_or(usize::MAX)).ok_or("a deref of no variable")?;
                let buffer = matches!(declared.mode, constants::VAR_UNIFORM_BUFFER | constants::VAR_STORAGE_BUFFER).then_some((declared.set, declared.binding));
                Value::Place { var, buffer, offset: 0, type_: instr.type_ }
            }
            constants::DEREF_CAST => match self.value(instr.src[0].def)?.clone() {
                Value::Place { var, buffer, offset, .. } => Value::Place { var, buffer, offset, type_: instr.type_ },
                Value::Resource { set, binding } => Value::Place { var: u32::MAX, buffer: Some((set, binding)), offset: 0, type_: instr.type_ },
                Value::Words(_) => return Err("a cast of words".to_string()),
            },
            constants::DEREF_STRUCT => {
                let Value::Place { var, buffer, offset, type_ } = self.value(instr.src[0].def)?.clone() else {
                    return Err("a field of no place".to_string());
                };
                let outer = self.flat.types.get(usize::try_from(type_).unwrap_or(usize::MAX)).ok_or("a place of no type")?;
                let field = self.flat.fields.get(usize::try_from(outer.element + instr.value[0]).unwrap_or(usize::MAX)).ok_or("no such field")?;
                Value::Place { var, buffer, offset: offset + u32::try_from(field.offset).unwrap_or(0), type_: instr.type_ }
            }
            constants::DEREF_ARRAY => {
                let Value::Place { var, buffer, offset, type_ } = self.value(instr.src[0].def)?.clone() else {
                    return Err("an element of no place".to_string());
                };
                let index = self.words(instr.src[1].def)?[0];
                let outer = self.flat.types.get(usize::try_from(type_).unwrap_or(usize::MAX)).ok_or("a place of no type")?;
                let stride = if outer.stride != 0 { outer.stride } else { self.size_of(outer.element) };
                Value::Place { var, buffer, offset: offset + index * stride, type_: instr.type_ }
            }
            _ => return Err(format!("a deref the reference does not take: {instr:?}")),
        };
        self.values.insert(instr.def, made);
        Ok(())
    }

    /// The bytes a value of the type takes where it has no explicit stride (32-bit scalars, vectors packed).
    fn size_of(&self, type_: u32) -> u32 {
        self.flat.types.get(usize::try_from(type_).unwrap_or(usize::MAX)).map_or(4, |t| match t.kind {
            constants::TYPE_VECTOR => 4 * t.components,
            constants::TYPE_ARRAY => t.length * if t.stride != 0 { t.stride } else { self.size_of(t.element) },
            _ => 4,
        })
    }

    fn load_place(&self, def: u32, components: u32) -> Result<Words, Refusal> {
        let Value::Place { var, buffer, offset, .. } = self.value(def)? else {
            return Err("a load of no place".to_string());
        };
        let Some(buffer) = buffer else {
            // The program's own variable: what was stored there, zero before.
            return Ok(self.memory.get(&(*var, *offset)).copied().unwrap_or([0; 4]));
        };
        let words = self.given.buffers.get(buffer).ok_or_else(|| format!("a load from buffer {buffer:?}, which is not given"))?;
        let first = usize::try_from(offset / 4).unwrap_or(usize::MAX);
        let mut out = [0; 4];
        for (c, slot) in out.iter_mut().enumerate().take(usize::try_from(components).unwrap_or(0).min(4)) {
            *slot = *words.get(first + c).ok_or_else(|| format!("a load past buffer {buffer:?}'s end"))?;
        }
        Ok(out)
    }

    /// The components of a stage variable's type (of its element, for a per-vertex array).
    fn components_of(&self, var: u32) -> u32 {
        let mut type_ = self.flat.vars.get(usize::try_from(var).unwrap_or(usize::MAX)).map_or(u32::MAX, |declared| declared.type_);
        while let Some(ty) = self.flat.types.get(usize::try_from(type_).unwrap_or(usize::MAX)) {
            match ty.kind {
                constants::TYPE_ARRAY => type_ = ty.element,
                constants::TYPE_VECTOR => return ty.components,
                _ => return 1,
            }
        }
        0
    }

    /// The (built-in, location) of a stage variable.
    fn slot(&self, var: u32) -> Result<(u32, u32), Refusal> {
        let declared = self.flat.vars.get(usize::try_from(var).unwrap_or(usize::MAX)).ok_or("a stage value of no variable")?;
        Ok((declared.builtin, if declared.builtin == constants::BUILTIN_NONE { declared.location } else { 0 }))
    }

    fn intrinsic(&mut self, instr: &FlatInstr) -> Result<(), Refusal> {
        let op = name(instr);
        let components = usize::try_from(instr.components).unwrap_or(0).min(4);
        match op.as_str() {
            "store_output" | "store_per_vertex_output" => {
                let slot = self.slot(instr.value[0])?;
                let value = self.words(instr.src[0].def)?;
                let first = usize::try_from(instr.component).unwrap_or(0);
                let stored = self.outputs.values.entry(slot).or_insert([0; 4]);
                let mut mask = 0;
                for c in 0..4 {
                    if instr.value[2] & (1 << c) != 0 && first + c < 4 {
                        stored[first + c] = value[c];
                        mask |= 1 << (first + c);
                    }
                }
                *self.outputs.written.entry(slot).or_insert(0) |= mask;
            }
            "load_input" | "load_interpolated_input" | "load_per_vertex_input" => {
                let slot = self.slot(instr.value[0])?;
                let vertex = if op == "load_per_vertex_input" { usize::try_from(self.words(instr.src[0].def)?[0]).unwrap_or(usize::MAX) } else { 0 };
                let given = match self.given.inputs.get(&slot) {
                    Some(given) => given,
                    None if slot.0 == constants::BUILTIN_NONE => {
                        let count = self.components_of(instr.value[0]);
                        self.given.generic.get(&count).ok_or_else(|| format!("input {slot:?} of {count} components is not given"))?
                    }
                    None => return Err(format!("input {slot:?} is not given")),
                };
                let value = given.get(vertex).ok_or_else(|| format!("input {slot:?} of vertex {vertex} is not given"))?;
                let first = usize::try_from(instr.component).unwrap_or(0);
                let loaded = std::array::from_fn(|c| if c < components && first + c < 4 { value[first + c] } else { 0 });
                self.set(instr, loaded);
            }
            "decl_reg" => {
                self.registers.insert(instr.def, [0; 4]);
            }
            "load_reg" => {
                let register = *self.registers.get(&instr.src[0].def).ok_or("a load of no register")?;
                self.set(instr, register);
            }
            "store_reg" => {
                let value = self.words(instr.src[0].def)?;
                let register = self.registers.get_mut(&instr.src[1].def).ok_or("a store to no register")?;
                for c in 0..4 {
                    if instr.value[2] & (1 << c) != 0 {
                        register[c] = value[c];
                    }
                }
            }
            "vulkan_resource_index" => {
                self.values.insert(instr.def, Value::Resource { set: instr.value[0], binding: instr.value[1] });
            }
            "load_vulkan_descriptor" => {
                let value = self.value(instr.src[0].def)?.clone();
                self.values.insert(instr.def, value);
            }
            "store_deref" => {
                let Value::Place { var, buffer: None, offset, .. } = self.value(instr.src[0].def)?.clone() else {
                    return Err("a store to a buffer or no place".to_string());
                };
                let value = self.words(instr.src[1].def)?;
                let stored = self.memory.entry((var, offset)).or_insert([0; 4]);
                for c in 0..4 {
                    if instr.value[2] & (1 << c) != 0 {
                        stored[c] = value[c];
                    }
                }
            }
            "load_deref" => {
                let loaded = self.load_place(instr.src[0].def, instr.components)?;
                self.set(instr, loaded);
            }
            "emit_vertex" | "emit_vertex_with_counter" => {
                self.emitted.push(std::mem::take(&mut self.outputs));
            }
            "end_primitive" | "end_primitive_with_counter" => {}
            _ => return Err(format!("an intrinsic the reference does not take: {op}")),
        }
        Ok(())
    }

    /// The texture a texture instruction names, by its variable's (set, binding).
    fn texture(&self, instr: &FlatInstr) -> Result<&Texture, Refusal> {
        let at = usize::try_from(constants::TEX_SRC_TEXTURE).unwrap_or(0);
        let Value::Place { var, .. } = self.value(instr.tex[at])? else {
            return Err("a texture of no place".to_string());
        };
        let declared = self.flat.vars.get(usize::try_from(*var).unwrap_or(usize::MAX)).ok_or("a texture of no variable")?;
        let key = (declared.set, declared.binding);
        self.given.textures.get(&key).ok_or_else(|| format!("texture {key:?} is not given"))
    }

    fn tex_source(&self, instr: &FlatInstr, source: u32) -> Result<Option<Words>, Refusal> {
        let def = instr.tex[usize::try_from(source).unwrap_or(0)];
        if def == u32::MAX { Ok(None) } else { self.words(def).map(Some) }
    }

    fn tex(&mut self, instr: &FlatInstr) -> Result<(), Refusal> {
        let texture = self.texture(instr)?.clone();
        let level_count = u32::try_from(texture.sizes.len()).unwrap_or(0);
        let lod = self.tex_source(instr, constants::TEX_SRC_LOD)?.map_or(0, |words| words[0]);
        let result: Words = match instr.op {
            constants::TEX_SIZE => {
                let size = texture.sizes.get(usize::try_from(lod).unwrap_or(usize::MAX)).ok_or("a size of a level the texture lacks")?;
                [size[0], size[1], size[2], 0]
            }
            constants::TEX_LEVELS => [level_count, 0, 0, 0],
            constants::TEX_LOAD => {
                let coord = self.tex_source(instr, constants::TEX_SRC_COORD)?.ok_or("a load with no coordinate")?;
                let size = texture.sizes.get(usize::try_from(lod).unwrap_or(usize::MAX)).ok_or("a load of a level the texture lacks")?;
                // Out of range is undefined in NIR: the suite's right values never read there, so it is refused.
                if coord[0] >= size[0] || coord[1] >= size[1] {
                    return Err(format!("a texel load outside level {lod}: {coord:?} of {size:?}"));
                }
                if texture.integer { Texture::texel(lod, coord[0], coord[1]) } else { texture.colour }
            }
            constants::TEX_SAMPLE | constants::TEX_BIAS | constants::TEX_LEVEL | constants::TEX_GRADIENT => texture.colour,
            _ => return Err(format!("a texture operation the reference does not take: {instr:?}")),
        };
        self.set(instr, result);
        Ok(())
    }
}

/// One component of a componentwise operation, by NIR's meaning of it (nir_opcodes.py), None for one it does not take.
fn componentwise(op: &str, a: u32, b: u32, c: u32) -> Option<u32> {
    let (fa, fb, fc) = (float(a), float(b), float(c));
    let (ia, ib) = (signed(a), signed(b));
    Some(match op {
        // fcanonicalize: the value itself where denormals are kept (nir_opcodes.py).
        "mov" | "b2b1" | "u2u32" | "fcanonicalize" => a,
        "b2b32" => if a != 0 { u32::MAX } else { 0 },
        "fadd" => bits(fa + fb),
        "fsub" => bits(fa - fb),
        "fmul" => bits(fa * fb),
        "ffma" | "ffma_weak" => bits(fa.mul_add(fb, fc)),
        "flrp" => bits(fa * (1.0 - fc) + fb * fc),
        "fdiv" => bits(fa / fb),
        "fneg" => bits(-fa),
        "fabs" => bits(fa.abs()),
        "fsign" => bits(if fa > 0.0 { 1.0 } else if fa < 0.0 { -1.0 } else { 0.0 }),
        "fmin" => bits(fa.min(fb)),
        "fmax" => bits(fa.max(fb)),
        "ffloor" => bits(fa.floor()),
        "fceil" => bits(fa.ceil()),
        "ffract" => bits(fa - fa.floor()),
        "ftrunc" => bits(fa.trunc()),
        "fround_even" => bits(fa.round_ties_even()),
        "fsqrt" => bits(fa.sqrt()),
        "frsq" => bits(1.0 / fa.sqrt()),
        "frcp" => bits(1.0 / fa),
        "fexp2" => bits(fa.exp2()),
        "flog2" => bits(fa.log2()),
        "fpow" => bits(fa.powf(fb)),
        "flt" => truth(fa < fb),
        "fge" => truth(fa >= fb),
        "feq" => truth(fa == fb),
        "fneu" => truth(fa != fb),
        "iadd" => a.wrapping_add(b),
        "isub" => a.wrapping_sub(b),
        "imul" => a.wrapping_mul(b),
        "ineg" => word(ia.wrapping_neg()),
        "iabs" => word(ia.wrapping_abs()),
        "imin" => word(ia.min(ib)),
        "imax" => word(ia.max(ib)),
        "umin" => a.min(b),
        "umax" => a.max(b),
        "ishl" => a.wrapping_shl(b & 31),
        "ishr" => word(ia.wrapping_shr(b & 31)),
        "ushr" => a.wrapping_shr(b & 31),
        "iand" => a & b,
        "ior" => a | b,
        "ixor" => a ^ b,
        "inot" => !a,
        "ilt" => truth(ia < ib),
        "ige" => truth(ia >= ib),
        "ieq" => truth(a == b),
        "ine" => truth(a != b),
        "ult" => truth(a < b),
        "uge" => truth(a >= b),
        "bcsel" => if a != 0 { b } else { c },
        "i2f32" => bits(ia as f32),
        "u2f32" => bits(a as f32),
        "f2i32" => word(fa as i32),
        "f2u32" => fa as u32,
        "b2f32" => bits(if a != 0 { 1.0 } else { 0.0 }),
        "b2i32" => u32::from(a != 0),
        "fmod" => bits(fa - fb * (fa / fb).floor()),
        "imod" | "irem" | "idiv" | "udiv" | "umod" if b == 0 => 0,
        "idiv" => word(ia.wrapping_div(ib)),
        "udiv" => a / b,
        "irem" => word(ia.wrapping_rem(ib)),
        "umod" => a % b,
        "imod" => word(ia.rem_euclid(ib)),
        _ => return None,
    })
}

/// Flat forms built by hand, for the helpers' own tests.
#[cfg(test)]
pub(crate) mod build {
    use wcontainers_mesa_compiler::{Flat, FlatGeometry, FlatInstr, FlatSrc, FlatTessellation, FlatType, FlatVar, constants};

    /// A flat form of the types, variables and instructions given (a vertex program, nothing else set).
    pub(crate) fn flat(types: Vec<FlatType>, vars: Vec<FlatVar>, instrs: Vec<FlatInstr>) -> Flat {
        Flat {
            stage: constants::FLAT_VERTEX,
            workgroup_size: [0; 3],
            early_fragment_tests: 0,
            values: 64,
            types,
            fields: Vec::new(),
            vars,
            initialisers: Vec::new(),
            instrs,
            geometry: FlatGeometry { input: 0, output: 0, vertices_in: 0, max_vertices: 0, invocations: 0, streams: 0 },
            tessellation: FlatTessellation { points_in: 0, points_out: 0, domain: 0, spacing: 0, counter_clockwise: 0, point_mode: 0 },
        }
    }

    /// A type of `kind`: its scalar and components (a vector's), or its element, length and stride (an array's).
    pub(crate) fn ty(kind: u32, scalar: u32, components: u32, element: u32, length: u32, stride: u32) -> FlatType {
        FlatType { kind, scalar, bits: 32, components, columns: 1, length, element, stride, row_major: 0, dim: 0, arrayed: 0, shadow: 0, multisampled: 0, sampled: 0 }
    }

    /// A variable of `mode` and type, at a built-in and location, and a set and binding; readable, writable, of no
    /// format and no initialiser.
    pub(crate) fn var(mode: u32, type_: u32, builtin: u32, location: u32, set: u32, binding: u32) -> FlatVar {
        FlatVar {
            mode,
            type_,
            builtin,
            location,
            set,
            binding,
            interpolation: 0,
            centroid: 0,
            sample: 0,
            readable: 1,
            writable: 1,
            format: constants::FORMAT_NONE,
            initialised: u32::MAX,
            stream: 0,
            blend_source: 0,
            patch: 0,
            invariant: 0,
        }
    }

    /// An instruction of `kind` and `op`, making `def`, with its sources (each read whole, in order), its value words, its
    /// components and its name.
    pub(crate) fn instr(kind: u32, op: u32, def: u32, sources: &[u32], value: [u32; 4], components: u32, name: &str) -> FlatInstr {
        let src: [FlatSrc; 5] = std::array::from_fn(|at| FlatSrc { def: sources.get(at).copied().unwrap_or(u32::MAX), swizzle: [0, 1, 2, 3] });
        FlatInstr {
            kind,
            op,
            def,
            components,
            bits: 32,
            sources: u32::try_from(sources.len()).unwrap_or(0),
            src,
            value,
            type_: 0,
            tex: [u32::MAX; 10],
            dim: 0,
            arrayed: 0,
            shadow: 0,
            component: 0,
            name: (!name.is_empty()).then(|| name.as_bytes().to_vec()),
        }
    }

    /// A constant `def` of the words.
    pub(crate) fn constant(def: u32, value: [u32; 4]) -> FlatInstr {
        instr(constants::FLAT_CONST, 0, def, &[], value, 4, "")
    }

    /// An ALU operation `name` making `def` of `components` from the sources.
    pub(crate) fn alu(name: &str, def: u32, sources: &[u32], components: u32) -> FlatInstr {
        instr(constants::FLAT_ALU, 0, def, sources, [0; 4], components, name)
    }

    /// An intrinsic `name` making `def`, with its sources and its index words.
    pub(crate) fn intrinsic(name: &str, def: u32, sources: &[u32], value: [u32; 4], components: u32) -> FlatInstr {
        instr(constants::FLAT_INTRINSIC, 0, def, sources, value, components, name)
    }

    /// A structured instruction (if, else, end, loop, break...), reading `sources`.
    pub(crate) fn control(kind: u32, sources: &[u32]) -> FlatInstr {
        instr(kind, 0, u32::MAX, sources, [0; 4], 0, "")
    }
}

#[cfg(test)]
mod tests {
    use super::build::{alu, constant, control, flat, instr, intrinsic, ty, var};
    use super::{Given, Outputs, Texture, componentwise, run};
    use wcontainers_mesa_compiler::{FlatField, constants};

    /// The operations by NIR's meaning (nir_opcodes.py), each on numbers worked by hand: every operation the reference
    /// takes.
    #[test]
    fn operations_as_nir_means_them() {
        let f = f32::to_bits;
        let i = |value: i32| u32::from_ne_bytes(value.to_ne_bytes());
        let max = u32::MAX;
        let cases: &[(&str, u32, u32, u32, u32)] = &[
            ("mov", 5, 0, 0, 5),
            ("b2b1", 5, 0, 0, 5),
            ("u2u32", 5, 0, 0, 5),
            ("fcanonicalize", f(1.5), 0, 0, f(1.5)),
            ("b2b32", 2, 0, 0, max),
            ("b2b32", 0, 0, 0, 0),
            ("fadd", f(1.5), f(2.25), 0, f(3.75)),
            ("fsub", f(2.0), f(0.75), 0, f(1.25)),
            ("fmul", f(1.5), f(2.5), 0, f(3.75)),
            ("ffma", f(2.0), f(3.0), f(0.5), f(6.5)),
            ("ffma_weak", f(2.0), f(3.0), f(0.5), f(6.5)),
            ("flrp", f(2.0), f(4.0), f(0.25), f(2.5)),
            ("fdiv", f(2.75), f(2.0), 0, f(1.375)),
            ("fneg", f(0.5), 0, 0, f(-0.5)),
            ("fabs", f(-2.5), 0, 0, f(2.5)),
            ("fsign", f(3.0), 0, 0, f(1.0)),
            ("fsign", f(-3.0), 0, 0, f(-1.0)),
            ("fsign", f(0.0), 0, 0, f(0.0)),
            ("fmin", f(1.0), f(-2.0), 0, f(-2.0)),
            ("fmax", f(1.0), f(-2.0), 0, f(1.0)),
            ("ffloor", f(-0.5), 0, 0, f(-1.0)),
            ("fceil", f(1.25), 0, 0, f(2.0)),
            ("ffract", f(-0.25), 0, 0, f(0.75)),
            ("ftrunc", f(-1.75), 0, 0, f(-1.0)),
            ("fround_even", f(2.5), 0, 0, f(2.0)),
            ("fround_even", f(3.5), 0, 0, f(4.0)),
            ("fsqrt", f(6.25), 0, 0, f(2.5)),
            ("frsq", f(0.25), 0, 0, f(2.0)),
            ("frcp", f(4.0), 0, 0, f(0.25)),
            ("fexp2", f(3.0), 0, 0, f(8.0)),
            ("flog2", f(8.0), 0, 0, f(3.0)),
            ("fpow", f(2.0), f(10.0), 0, f(1024.0)),
            ("flt", f(1.0), f(2.0), 0, 1),
            ("flt", f(2.0), f(2.0), 0, 0),
            ("fge", f(2.0), f(2.0), 0, 1),
            ("fge", f(1.0), f(2.0), 0, 0),
            ("feq", f(f32::NAN), f(f32::NAN), 0, 0),
            ("feq", f(2.0), f(2.0), 0, 1),
            ("fneu", f(f32::NAN), f(f32::NAN), 0, 1),
            ("fneu", f(2.0), f(2.0), 0, 0),
            ("iadd", max, 2, 0, 1),
            ("isub", 1, 2, 0, max),
            ("imul", 0x1_0000, 0x1_0001, 0, 0x1_0000),
            ("ineg", 5, 0, 0, i(-5)),
            ("iabs", i(-7), 0, 0, 7),
            ("iabs", i(i32::MIN), 0, 0, i(i32::MIN)),
            ("imin", max, 1, 0, max),
            ("imax", max, 1, 0, 1),
            ("umin", max, 1, 0, 1),
            ("umax", max, 1, 0, max),
            ("ishl", 1, 33, 0, 2),
            ("ishr", i(-8), 1, 0, i(-4)),
            ("ushr", 0xFFFF_FFF8, 33, 0, 0x7FFF_FFFC),
            ("iand", 0b1100, 0b1010, 0, 0b1000),
            ("ior", 0b1100, 0b1010, 0, 0b1110),
            ("ixor", 0b1100, 0b1010, 0, 0b0110),
            ("inot", 0, 0, 0, max),
            ("ilt", max, 0, 0, 1),
            ("ilt", 0, 0, 0, 0),
            ("ige", 0, max, 0, 1),
            ("ige", max, 0, 0, 0),
            ("ieq", 3, 3, 0, 1),
            ("ieq", 3, 4, 0, 0),
            ("ine", 3, 4, 0, 1),
            ("ine", 3, 3, 0, 0),
            ("ult", max, 0, 0, 0),
            ("ult", 0, max, 0, 1),
            ("ult", 3, 3, 0, 0),
            ("uge", max, 0, 0, 1),
            ("uge", 0, max, 0, 0),
            ("bcsel", 1, 7, 9, 7),
            ("bcsel", 0, 7, 9, 9),
            ("i2f32", i(-2), 0, 0, f(-2.0)),
            ("u2f32", 3, 0, 0, f(3.0)),
            ("u2f32", max, 0, 0, f(4_294_967_296.0)),
            ("f2i32", f(-1.0), 0, 0, max),
            ("f2i32", f(2.75), 0, 0, 2),
            ("f2u32", f(3.5), 0, 0, 3),
            ("b2f32", 7, 0, 0, f(1.0)),
            ("b2f32", 0, 0, 0, f(0.0)),
            ("b2i32", 7, 0, 0, 1),
            ("b2i32", 0, 0, 0, 0),
            ("fmod", f(5.5), f(2.0), 0, f(1.5)),
            ("fmod", f(-1.0), f(3.0), 0, f(2.0)),
            ("imod", 7, 0, 0, 0),
            ("irem", 7, 0, 0, 0),
            ("idiv", 7, 0, 0, 0),
            ("udiv", 7, 0, 0, 0),
            ("umod", 7, 0, 0, 0),
            ("idiv", i(-7), 2, 0, i(-3)),
            ("udiv", 7, 2, 0, 3),
            ("irem", i(-7), 2, 0, i(-1)),
            ("umod", 7, 2, 0, 1),
            ("imod", i(-7), 2, 0, 1),
            ("imod", max, 4, 0, 3),
        ];
        for (op, a, b, c, expected) in cases {
            assert_eq!(componentwise(op, *a, *b, *c), Some(*expected), "{op} {a:#x} {b:#x} {c:#x}");
        }
        assert_eq!(componentwise("no such operation", 0, 0, 0), None);
    }

    /// The integer textures' texels name their level (1000s), place (10s and units) and component.
    #[test]
    fn a_texel_names_its_level_and_place() {
        assert_eq!(Texture::texel(2, 3, 4), [2034, 2035, 2036, 2037]);
        assert_eq!(Texture::texel(0, 0, 0), [0, 1, 2, 3]);
    }

    /// An output read as floats, at its built-in and location; none where not written.
    #[test]
    fn outputs_read_as_floats() {
        let mut outputs = Outputs::default();
        outputs.values.insert((constants::BUILTIN_NONE, 2), [1.5_f32, -2.0, 0.0, 8.0].map(f32::to_bits));
        assert_eq!(outputs.floats(constants::BUILTIN_NONE, 2), Some([1.5, -2.0, 0.0, 8.0]));
        assert_eq!(outputs.floats(constants::BUILTIN_NONE, 3), None);
        assert_eq!(outputs.floats(constants::BUILTIN_POSITION, 2), None);
    }

    /// A vec4 output at location 3 (variable 0) and its type.
    fn one_output() -> (Vec<wcontainers_mesa_compiler::FlatType>, Vec<wcontainers_mesa_compiler::FlatVar>) {
        (vec![ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 4, 0, 0, 0)], vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0)])
    }

    /// A store of value `def` to the output, its first component (write mask 1).
    fn store(def: u32) -> wcontainers_mesa_compiler::FlatInstr {
        intrinsic("store_output", u32::MAX, &[def], [0, 0, 1, 0], 1)
    }

    /// Straight code: 2 - 0.75 stored to the output's first component, which alone is written.
    #[test]
    fn straight_code_runs() {
        let (types, vars) = one_output();
        let program = flat(types, vars, vec![constant(1, [2.0_f32.to_bits(), 0, 0, 0]), constant(2, [0.75_f32.to_bits(), 0, 0, 0]), alu("fsub", 3, &[1, 2], 1), store(3)]);
        let (outputs, emitted) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[1.25_f32.to_bits(), 0, 0, 0]));
        assert_eq!(outputs.written.get(&(constants::BUILTIN_NONE, 3)), Some(&1));
        assert!(emitted.is_empty());
    }

    /// An if takes its then-list where its condition is not zero, else its else-list.
    #[test]
    fn an_if_takes_one_list() {
        for (condition, stored) in [(1, 10), (0, 20)] {
            let (types, vars) = one_output();
            let program = flat(
                types,
                vars,
                vec![
                    constant(1, [condition, 0, 0, 0]),
                    constant(2, [10, 0, 0, 0]),
                    constant(3, [20, 0, 0, 0]),
                    control(constants::FLAT_IF, &[1]),
                    store(2),
                    control(constants::FLAT_ELSE, &[]),
                    store(3),
                    control(constants::FLAT_END_IF, &[]),
                ],
            );
            let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
            assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)).map(|words| words[0]), Some(stored), "condition {condition}");
        }
    }

    /// A loop counting a register up from 0, broken out of at 3, and the register stored after it.
    #[test]
    fn a_loop_runs_to_its_break() {
        let (types, vars) = one_output();
        let program = flat(
            types,
            vars,
            vec![
                intrinsic("decl_reg", 10, &[], [0; 4], 1),
                constant(1, [0; 4]),
                intrinsic("store_reg", u32::MAX, &[1, 10], [0, 0, 1, 0], 1),
                control(constants::FLAT_LOOP, &[]),
                intrinsic("load_reg", 2, &[10], [0; 4], 1),
                constant(3, [1, 0, 0, 0]),
                alu("iadd", 4, &[2, 3], 1),
                intrinsic("store_reg", u32::MAX, &[4, 10], [0, 0, 1, 0], 1),
                constant(5, [3, 0, 0, 0]),
                alu("uge", 6, &[4, 5], 1),
                control(constants::FLAT_IF, &[6]),
                control(constants::FLAT_BREAK, &[]),
                control(constants::FLAT_END_IF, &[]),
                control(constants::FLAT_CONTINUE, &[]),
                // (Never reached: past the continue. It would write the output's second component.)
                intrinsic("store_output", u32::MAX, &[3], [0, 0, 2, 0], 1),
                control(constants::FLAT_END_LOOP, &[]),
                intrinsic("load_reg", 7, &[10], [0; 4], 1),
                store(7),
            ],
        );
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)).map(|words| words[0]), Some(3));
        assert_eq!(outputs.written.get(&(constants::BUILTIN_NONE, 3)), Some(&1), "nothing past the continue ran");
    }

    /// Each vertex emitted keeps the outputs stored before it, and the next starts with none.
    #[test]
    fn emitted_vertices_keep_their_outputs() {
        let (types, vars) = one_output();
        let program = flat(types, vars, vec![constant(1, [7, 0, 0, 0]), store(1), intrinsic("emit_vertex", u32::MAX, &[], [0; 4], 0), intrinsic("emit_vertex", u32::MAX, &[], [0; 4], 0)]);
        let (outputs, emitted) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(emitted.len(), 2);
        assert_eq!(emitted[0].values.get(&(constants::BUILTIN_NONE, 3)), Some(&[7, 0, 0, 0]));
        assert_eq!(emitted[1], Outputs::default());
        assert_eq!(outputs, Outputs::default());
    }

    /// An input read from what is given at its location (one of two components given by count where its location is the
    /// linker's), a buffer's word through a deref of its element, and an integer texture's texel.
    #[test]
    fn inputs_buffers_and_texels_are_read() {
        let types = vec![
            ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 4, 0, 0, 0),
            ty(constants::TYPE_SCALAR, constants::SCALAR_UINT, 1, 0, 0, 0),
            ty(constants::TYPE_ARRAY, 0, 0, 1, 4, 4),
            ty(constants::TYPE_TEXTURE, 0, 0, 0, 0, 0),
        ];
        let vars = vec![
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0),
            var(constants::VAR_INPUT, 0, constants::BUILTIN_NONE, 5, 0, 0),
            var(constants::VAR_UNIFORM_BUFFER, 2, constants::BUILTIN_NONE, 0, 0, 1),
            var(constants::VAR_HANDLE, 3, constants::BUILTIN_NONE, 0, 0, 2),
        ];
        let mut deref_var = instr(constants::FLAT_DEREF, constants::DEREF_VAR, 20, &[], [2, 0, 0, 0], 1, "");
        deref_var.type_ = 2;
        let mut element = instr(constants::FLAT_DEREF, constants::DEREF_ARRAY, 21, &[20, 2], [0; 4], 1, "");
        element.type_ = 1;
        let texture = instr(constants::FLAT_DEREF, constants::DEREF_VAR, 30, &[], [3, 0, 0, 0], 1, "");
        let mut load = instr(constants::FLAT_TEX, constants::TEX_LOAD, 31, &[], [0; 4], 4, "");
        load.tex[usize::try_from(constants::TEX_SRC_TEXTURE).unwrap_or(0)] = 30;
        load.tex[usize::try_from(constants::TEX_SRC_COORD).unwrap_or(0)] = 2;
        // The buffer's word stored at the output's second component, the texel's first word at its third.
        let mut word_stored = intrinsic("store_output", u32::MAX, &[22], [0, 0, 1, 0], 1);
        word_stored.component = 1;
        let mut texel_stored = intrinsic("store_output", u32::MAX, &[31], [0, 0, 1, 0], 1);
        texel_stored.component = 2;
        let program = flat(
            types,
            vars,
            vec![
                intrinsic("load_input", 1, &[], [1, 0, 0, 0], 4),
                alu("fadd", 4, &[1, 1], 4),
                constant(2, [2, 1, 0, 0]),
                deref_var,
                element,
                intrinsic("load_deref", 22, &[21], [0; 4], 1),
                texture,
                load,
                intrinsic("store_output", u32::MAX, &[4], [0, 0, 1, 0], 1),
                word_stored,
                texel_stored,
            ],
        );
        let mut given = Given::default();
        given.generic.insert(4, vec![[1.5_f32.to_bits(), 0, 0, 0]]);
        given.buffers.insert((0, 1), vec![10, 11, 12, 13]);
        given.textures.insert((0, 2), Texture { sizes: vec![[4, 4, 1]], integer: true, colour: [0; 4] });
        let (outputs, _) = run(&program, &given).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[3.0_f32.to_bits(), 12, 21, 0]));
        assert_eq!(outputs.written.get(&(constants::BUILTIN_NONE, 3)), Some(&0b111));
    }

    /// How a loop's turn goes on to the next: through an else-list it ends (then the end of the loop), or by a continue.
    #[derive(Clone, Copy)]
    enum Turn {
        Else,
        Continue,
    }

    /// A loop counting a register up from 0 that turns while the count is below `turns` and breaks out at it, after
    /// `before` constants and the four steps that start it. A turn through the else-list takes nine steps (six, the if,
    /// the else, the end of the loop), one by a continue eight (six, the if, the continue), the last eight (six, the if,
    /// the break).
    fn turning(turn: Turn, before: usize, turns: u32) -> wcontainers_mesa_compiler::Flat {
        let (types, vars) = one_output();
        let mut instrs: Vec<wcontainers_mesa_compiler::FlatInstr> = (0..before).map(|at| constant(100 + u32::try_from(at).unwrap_or(0), [0; 4])).collect();
        instrs.extend([
            intrinsic("decl_reg", 10, &[], [0; 4], 1),
            constant(1, [0; 4]),
            intrinsic("store_reg", u32::MAX, &[1, 10], [0, 0, 1, 0], 1),
            control(constants::FLAT_LOOP, &[]),
            intrinsic("load_reg", 2, &[10], [0; 4], 1),
            constant(3, [1, 0, 0, 0]),
            alu("iadd", 4, &[2, 3], 1),
            intrinsic("store_reg", u32::MAX, &[4, 10], [0, 0, 1, 0], 1),
            constant(5, [turns, 0, 0, 0]),
            alu("ult", 6, &[4, 5], 1),
            control(constants::FLAT_IF, &[6]),
        ]);
        match turn {
            Turn::Else => instrs.extend([control(constants::FLAT_ELSE, &[]), control(constants::FLAT_BREAK, &[]), control(constants::FLAT_END_IF, &[])]),
            Turn::Continue => instrs.extend([control(constants::FLAT_CONTINUE, &[]), control(constants::FLAT_ELSE, &[]), control(constants::FLAT_BREAK, &[]), control(constants::FLAT_END_IF, &[])]),
        }
        instrs.push(control(constants::FLAT_END_LOOP, &[]));
        flat(types, vars, instrs)
    }

    /// A run of exactly the most steps a run takes (1000000) runs; one step more is refused. Through else-lists: 7
    /// constants, 4 steps, 111109 turns of 9 and the last of 8; by continues: 4 constants, 4 steps, 124998 turns of 8 and
    /// the last of 8.
    #[test]
    fn a_run_takes_at_most_its_steps() {
        assert!(run(&turning(Turn::Else, 7, 111_110), &Given::default()).is_ok());
        assert_eq!(run(&turning(Turn::Else, 8, 111_110), &Given::default()).err().unwrap_or_default(), "more steps than a run takes");
        assert!(run(&turning(Turn::Continue, 4, 124_999), &Given::default()).is_ok());
        assert_eq!(run(&turning(Turn::Continue, 5, 124_999), &Given::default()).err().unwrap_or_default(), "more steps than a run takes");
    }

    /// The vector operations: dot products of two, three and four components; all-equal and any-unequal of two, three
    /// and four, by float (not a number unequal to itself, -0 equal to 0) or by bits; vectors made of their sources'
    /// first components; an undefined value zero.
    #[test]
    fn vector_operations_and_undefined_values() {
        let f = f32::to_bits;
        let (nan, negative_zero) = (f(f32::NAN), f(-0.0));
        let cases: [(&str, [u32; 4], [u32; 4], u32); 15] = [
            ("fdot2", [f(1.0), f(2.0), f(3.0), f(4.0)], [f(5.0), f(6.0), f(7.0), f(8.0)], f(17.0)),
            ("fdot3", [f(1.0), f(2.0), f(3.0), f(4.0)], [f(5.0), f(6.0), f(7.0), f(8.0)], f(38.0)),
            ("fdot4", [f(1.0), f(2.0), f(3.0), f(4.0)], [f(5.0), f(6.0), f(7.0), f(8.0)], f(70.0)),
            ("ball_fequal2", [1, 2, 3, 4], [1, 2, 9, 9], 1),
            ("ball_fequal3", [f(1.0), f(2.0), f(3.0), 0], [f(1.0), f(2.0), f(4.0), 0], 0),
            ("ball_fequal4", [0, 0, 0, negative_zero], [0, 0, 0, 0], 1),
            ("ball_fequal2", [nan, 0, 0, 0], [nan, 0, 0, 0], 0),
            ("ball_iequal2", [nan, 0, 0, 0], [nan, 0, 0, 0], 1),
            ("ball_iequal4", [0, 0, 0, negative_zero], [0, 0, 0, 0], 0),
            ("ball_iequal3", [1, 2, 3, 4], [1, 2, 3, 5], 1),
            ("bany_fnequal2", [nan, 0, 0, 0], [nan, 0, 0, 0], 1),
            ("bany_inequal2", [nan, 0, 7, 0], [nan, 0, 8, 0], 0),
            ("bany_fnequal3", [f(1.0), f(2.0), f(3.0), 0], [f(1.0), f(2.0), f(4.0), 0], 1),
            ("bany_inequal4", [1, 2, 3, 4], [1, 2, 3, 5], 1),
            ("bany_fnequal2", [f(1.0), f(2.0), 0, 0], [f(1.0), f(2.0), 0, 0], 0),
        ];
        for (op, a, b, expected) in cases {
            let (types, vars) = one_output();
            let program = flat(types, vars, vec![constant(1, a), constant(2, b), alu(op, 3, &[1, 2], 1), store(3)]);
            let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
            assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)).map(|words| words[0]), Some(expected), "{op}");
        }
        let (types, vars) = one_output();
        let mut whole = intrinsic("store_output", u32::MAX, &[4], [0, 0, 0b1111, 0], 4);
        whole.component = 0;
        let program = flat(
            types,
            vars,
            vec![constant(1, [7, 70, 700, 7000]), constant(2, [8, 80, 800, 8000]), instr(constants::FLAT_UNDEF, 0, 3, &[], [5; 4], 4, ""), alu("vec3", 4, &[1, 2, 3], 4), whole],
        );
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[7, 8, 0, 0]));
    }

    /// Places in buffers: an element of an array of no stride (its element's size: a vec2's 8 bytes, an array of two
    /// words' 8), a field of a struct in an element of an array of structs (its offset added to the element's), and a
    /// buffer reached by its descriptor and a cast; a cast of words refused.
    #[test]
    fn places_in_buffers() {
        let (scalar, vector, array, structure) = (constants::TYPE_SCALAR, constants::TYPE_VECTOR, constants::TYPE_ARRAY, constants::TYPE_STRUCT);
        let types = vec![
            ty(vector, constants::SCALAR_FLOAT, 4, 0, 0, 0),
            ty(scalar, constants::SCALAR_UINT, 1, 0, 0, 0),
            ty(vector, constants::SCALAR_UINT, 2, 0, 0, 0),
            ty(array, 0, 0, 2, 4, 0),
            ty(array, 0, 0, 1, 2, 0),
            ty(array, 0, 0, 4, 3, 0),
            ty(structure, 0, 0, 1, 2, 0),
            ty(array, 0, 0, 6, 2, 16),
            ty(array, 0, 0, 1, 64, 4),
        ];
        let vars = vec![
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0),
            var(constants::VAR_UNIFORM_BUFFER, 3, constants::BUILTIN_NONE, 0, 0, 1),
            var(constants::VAR_STORAGE_BUFFER, 5, constants::BUILTIN_NONE, 0, 0, 2),
            var(constants::VAR_UNIFORM_BUFFER, 7, constants::BUILTIN_NONE, 0, 0, 3),
        ];
        let deref = |op: u32, def: u32, sources: &[u32], value: u32, type_: u32| {
            let mut made = instr(constants::FLAT_DEREF, op, def, sources, [value, 0, 0, 0], 1, "");
            made.type_ = type_;
            made
        };
        let stored = |def: u32, component: u32| {
            let mut made = intrinsic("store_output", u32::MAX, &[def], [0, 0, 1, 0], 1);
            made.component = component;
            made
        };
        let mut program = flat(
            types,
            vars,
            vec![
                constant(1, [1, 0, 0, 0]),
                constant(2, [2, 0, 0, 0]),
                // Element 2 of the vec2s (8 bytes each): word 4.
                deref(constants::DEREF_VAR, 10, &[], 1, 3),
                deref(constants::DEREF_ARRAY, 11, &[10, 2], 0, 2),
                intrinsic("load_deref", 12, &[11], [0; 4], 1),
                stored(12, 0),
                // Element 1 of the pairs of words (8 bytes each), its element 1: word 3.
                deref(constants::DEREF_VAR, 20, &[], 2, 5),
                deref(constants::DEREF_ARRAY, 21, &[20, 1], 0, 4),
                deref(constants::DEREF_ARRAY, 22, &[21, 1], 0, 1),
                intrinsic("load_deref", 23, &[22], [0; 4], 1),
                stored(23, 1),
                // Element 1 of the structs (16 bytes each), its field 1 (at 8): word 6.
                deref(constants::DEREF_VAR, 30, &[], 3, 7),
                deref(constants::DEREF_ARRAY, 31, &[30, 1], 0, 6),
                deref(constants::DEREF_STRUCT, 32, &[31], 1, 2),
                intrinsic("load_deref", 33, &[32], [0; 4], 1),
                stored(33, 2),
                // The buffer at (0, 2) by its descriptor, cast to an array of words: element 2, word 2.
                intrinsic("vulkan_resource_index", 40, &[], [0, 2, 0, 0], 1),
                intrinsic("load_vulkan_descriptor", 41, &[40], [0; 4], 1),
                deref(constants::DEREF_CAST, 42, &[41], 0, 8),
                deref(constants::DEREF_ARRAY, 43, &[42, 2], 0, 1),
                intrinsic("load_deref", 44, &[43], [0; 4], 1),
                stored(44, 3),
            ],
        );
        program.fields = vec![FlatField { type_: 1, offset: 0 }, FlatField { type_: 1, offset: 0 }, FlatField { type_: 1, offset: 8 }];
        let mut given = Given::default();
        given.buffers.insert((0, 1), (100..120).collect());
        given.buffers.insert((0, 2), (200..220).collect());
        given.buffers.insert((0, 3), (300..320).collect());
        let (outputs, _) = run(&program, &given).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[104, 203, 306, 202]));
        let (types, vars) = one_output();
        let cast = flat(types, vars, vec![constant(1, [0; 4]), deref(constants::DEREF_CAST, 2, &[1], 0, 0)]);
        assert_eq!(run(&cast, &Given::default()).err().unwrap_or_default(), "a cast of words");
    }

    /// Stage values stored and loaded part by part: a store from a component (1) writes the components its mask names
    /// up to the last, and marks them written; a load from a component takes as many as it has, zero past them; a
    /// built-in input not given is refused (only a generic one is taken by its count).
    #[test]
    fn stage_values_by_component() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 4, 0, 0, 0)];
        let vars = vec![
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0),
            var(constants::VAR_INPUT, 0, constants::BUILTIN_NONE, 0, 0, 0),
            var(constants::VAR_INPUT, 0, constants::BUILTIN_POSITION, 0, 0, 0),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 4, 0, 0),
        ];
        let mut from_one = intrinsic("store_output", u32::MAX, &[1], [0, 0, 0b1111, 0], 4);
        from_one.component = 1;
        let mut loaded_from_one = intrinsic("load_input", 2, &[], [1, 0, 0, 0], 4);
        loaded_from_one.component = 1;
        let program = flat(
            types.clone(),
            vars.clone(),
            vec![constant(1, [10, 20, 30, 40]), from_one, loaded_from_one, intrinsic("load_input", 3, &[], [1, 0, 0, 0], 2), intrinsic("store_output", u32::MAX, &[2], [3, 0, 0b1111, 0], 4), intrinsic("store_output", u32::MAX, &[3], [3, 0, 0b1111, 0], 4)],
        );
        let mut given = Given::default();
        given.inputs.insert((constants::BUILTIN_NONE, 0), vec![[1, 2, 3, 4]]);
        let (outputs, _) = run(&program, &given).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[0, 10, 20, 30]));
        assert_eq!(outputs.written.get(&(constants::BUILTIN_NONE, 3)), Some(&0b1110));
        // (The second load, of two components from 0, stored after the first, of three from 1.)
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 4)), Some(&[1, 2, 0, 0]));
        let position = flat(types, vars, vec![intrinsic("load_input", 1, &[], [2, 0, 0, 0], 4)]);
        let mut generic = Given::default();
        generic.generic.insert(4, vec![[1, 2, 3, 4]]);
        assert_eq!(run(&position, &generic).err().unwrap_or_default(), format!("input ({}, 0) is not given", constants::BUILTIN_POSITION));
    }

    /// Registers and the program's own variables keep the components a store's mask names (0b0101: the first and third),
    /// the rest as they were (zero).
    #[test]
    fn masked_stores_keep_the_rest() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_UINT, 4, 0, 0, 0)];
        let vars = vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0), var(constants::VAR_FUNCTION, 0, constants::BUILTIN_NONE, 0, 0, 0), var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 4, 0, 0)];
        let own = instr(constants::FLAT_DEREF, constants::DEREF_VAR, 20, &[], [1, 0, 0, 0], 1, "");
        let program = flat(
            types,
            vars,
            vec![
                constant(1, [5, 6, 7, 8]),
                intrinsic("decl_reg", 10, &[], [0; 4], 4),
                intrinsic("store_reg", u32::MAX, &[1, 10], [0, 0, 0b0101, 0], 4),
                intrinsic("load_reg", 2, &[10], [0; 4], 4),
                intrinsic("store_output", u32::MAX, &[2], [0, 0, 0b1111, 0], 4),
                own,
                intrinsic("store_deref", u32::MAX, &[20, 1], [0, 0, 0b0101, 0], 4),
                intrinsic("load_deref", 3, &[20], [0; 4], 4),
                intrinsic("store_output", u32::MAX, &[3], [2, 0, 0b1111, 0], 4),
            ],
        );
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[5, 0, 7, 0]));
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 4)), Some(&[5, 0, 7, 0]));
        // The other two components, the last among them: each stored at its own place, from its own component.
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_UINT, 4, 0, 0, 0)];
        let vars = vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0), var(constants::VAR_FUNCTION, 0, constants::BUILTIN_NONE, 0, 0, 0)];
        let own = instr(constants::FLAT_DEREF, constants::DEREF_VAR, 20, &[], [1, 0, 0, 0], 1, "");
        let program = flat(
            types,
            vars,
            vec![
                constant(1, [5, 6, 7, 8]),
                own,
                intrinsic("store_deref", u32::MAX, &[20, 1], [0, 0, 0b1010, 0], 4),
                intrinsic("load_deref", 3, &[20], [0; 4], 4),
                intrinsic("store_output", u32::MAX, &[3], [0, 0, 0b1111, 0], 4),
            ],
        );
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[0, 6, 0, 8]));
    }

    /// A three-source operation reads each component of its third source at its own place, the last among them:
    /// bcsel of a false condition is its third source, component by component.
    #[test]
    fn a_third_source_is_read_component_by_component() {
        let (types, vars) = one_output();
        let mut whole = intrinsic("store_output", u32::MAX, &[4], [0, 0, 0b1111, 0], 4);
        whole.component = 0;
        let program = flat(types, vars, vec![constant(1, [0; 4]), constant(2, [5, 6, 7, 8]), constant(3, [9, 10, 11, 12]), alu("bcsel", 4, &[1, 2, 3], 4), whole]);
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[9, 10, 11, 12]));
    }

    /// A structure open at the end of a flat form (its last instruction an if, an else, a loop, or a break or continue
    /// inside a loop) is refused before any instruction runs: no run reads the partner or loop of a last instruction
    /// of those kinds.
    #[test]
    fn a_structure_open_at_the_end_is_refused() {
        let condition = constant(1, [1, 0, 0, 0]);
        let endings: [Vec<wcontainers_mesa_compiler::FlatInstr>; 5] = [
            vec![condition.clone(), control(constants::FLAT_IF, &[1])],
            vec![condition.clone(), control(constants::FLAT_IF, &[1]), control(constants::FLAT_ELSE, &[])],
            vec![control(constants::FLAT_LOOP, &[])],
            vec![control(constants::FLAT_LOOP, &[]), control(constants::FLAT_BREAK, &[])],
            vec![control(constants::FLAT_LOOP, &[]), control(constants::FLAT_CONTINUE, &[])],
        ];
        for instrs in endings {
            let (types, vars) = one_output();
            let last = instrs.last().map(|instr| instr.kind);
            assert_eq!(run(&flat(types, vars, instrs), &Given::default()).map(|_| ()), Err("an if or loop left open".to_string()), "a flat form ending in {last:?}");
        }
    }

    /// A texel load outside its level, on either axis, is refused (NIR leaves it undefined); inside, the texel.
    #[test]
    fn texel_loads_inside_their_level() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_UINT, 4, 0, 0, 0), ty(constants::TYPE_TEXTURE, 0, 0, 0, 0, 0)];
        let vars = vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0), var(constants::VAR_HANDLE, 1, constants::BUILTIN_NONE, 0, 0, 2)];
        let loaded = |coord: [u32; 4]| {
            let mut load = instr(constants::FLAT_TEX, constants::TEX_LOAD, 31, &[], [0; 4], 4, "");
            load.tex[usize::try_from(constants::TEX_SRC_TEXTURE).unwrap_or(0)] = 30;
            load.tex[usize::try_from(constants::TEX_SRC_COORD).unwrap_or(0)] = 1;
            let program = flat(types.clone(), vars.clone(), vec![constant(1, coord), instr(constants::FLAT_DEREF, constants::DEREF_VAR, 30, &[], [1, 0, 0, 0], 1, ""), load]);
            let mut given = Given::default();
            given.textures.insert((0, 2), Texture { sizes: vec![[4, 2, 1]], integer: true, colour: [0; 4] });
            run(&program, &given).map(|_| ())
        };
        assert_eq!(loaded([3, 1, 0, 0]), Ok(()));
        assert_eq!(loaded([4, 1, 0, 0]), Err("a texel load outside level 0: [4, 1, 0, 0] of [4, 2, 1]".to_string()));
        assert_eq!(loaded([3, 2, 0, 0]), Err("a texel load outside level 0: [3, 2, 0, 0] of [4, 2, 1]".to_string()));
    }

    /// The texture operations on a texture of two levels (4x2x1 and 2x1x1): a level's size, the count of levels, a
    /// float texture's one colour from a sample; and a primitive's end, which changes nothing.
    #[test]
    fn texture_sizes_levels_and_samples() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_UINT, 4, 0, 0, 0), ty(constants::TYPE_TEXTURE, 0, 0, 0, 0, 0)];
        let vars = vec![
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0),
            var(constants::VAR_HANDLE, 1, constants::BUILTIN_NONE, 0, 0, 2),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 4, 0, 0),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 5, 0, 0),
        ];
        let tex = |op: u32, def: u32| {
            let mut made = instr(constants::FLAT_TEX, op, def, &[], [0; 4], 4, "");
            made.tex[usize::try_from(constants::TEX_SRC_TEXTURE).unwrap_or(0)] = 30;
            made.tex[usize::try_from(constants::TEX_SRC_LOD).unwrap_or(0)] = 1;
            made
        };
        let whole = |def: u32, var: u32| intrinsic("store_output", u32::MAX, &[def], [var, 0, 0b1111, 0], 4);
        let program = flat(
            types,
            vars,
            vec![
                constant(1, [1, 0, 0, 0]),
                instr(constants::FLAT_DEREF, constants::DEREF_VAR, 30, &[], [1, 0, 0, 0], 1, ""),
                tex(constants::TEX_SIZE, 31),
                tex(constants::TEX_LEVELS, 32),
                tex(constants::TEX_SAMPLE, 33),
                intrinsic("end_primitive", u32::MAX, &[], [0; 4], 0),
                whole(31, 0),
                whole(32, 2),
                whole(33, 3),
            ],
        );
        let mut given = Given::default();
        given.textures.insert((0, 2), Texture { sizes: vec![[4, 2, 1], [2, 1, 1]], integer: false, colour: [9, 8, 7, 6] });
        let (outputs, emitted) = run(&program, &given).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[2, 1, 1, 0]));
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 4)), Some(&[2, 0, 0, 0]));
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 5)), Some(&[9, 8, 7, 6]));
        assert!(emitted.is_empty());
    }

    /// A per-vertex input (an array of vec4s, one a vertex) given by its components' count where its location is the
    /// linker's, the vertex picked by its index; a buffer's load of two words takes the word at the place and the next.
    #[test]
    fn per_vertex_inputs_and_wide_loads() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_UINT, 4, 0, 0, 0), ty(constants::TYPE_ARRAY, 0, 0, 0, 3, 0), ty(constants::TYPE_ARRAY, 0, 0, 0, 8, 4)];
        let vars = vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0), var(constants::VAR_INPUT, 1, constants::BUILTIN_NONE, 7, 0, 0), var(constants::VAR_UNIFORM_BUFFER, 2, constants::BUILTIN_NONE, 0, 0, 1)];
        let mut words = instr(constants::FLAT_DEREF, constants::DEREF_VAR, 20, &[], [2, 0, 0, 0], 1, "");
        words.type_ = 2;
        let mut element = instr(constants::FLAT_DEREF, constants::DEREF_ARRAY, 21, &[20, 1], [0; 4], 1, "");
        element.type_ = 0;
        let mut second = intrinsic("store_output", u32::MAX, &[22], [0, 0, 0b11, 0], 2);
        second.component = 2;
        let program = flat(
            types,
            vars,
            vec![
                constant(1, [1, 0, 0, 0]),
                intrinsic("load_per_vertex_input", 2, &[1], [1, 0, 0, 0], 2),
                intrinsic("store_output", u32::MAX, &[2], [0, 0, 0b11, 0], 2),
                words,
                element,
                intrinsic("load_deref", 22, &[21], [0; 4], 2),
                second,
            ],
        );
        let mut given = Given::default();
        given.generic.insert(4, vec![[10, 11, 12, 13], [20, 21, 22, 23], [30, 31, 32, 33]]);
        given.buffers.insert((0, 1), (100..108).collect());
        let (outputs, _) = run(&program, &given).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[20, 21, 101, 102]));
    }

    /// A return ends the run: what is stored before it is kept, nothing after it runs.
    #[test]
    fn a_return_ends_the_run() {
        let (types, vars) = one_output();
        let program = flat(types, vars, vec![constant(1, [4, 0, 0, 0]), constant(2, [5, 0, 0, 0]), store(1), control(constants::FLAT_RETURN, &[]), store(2)]);
        let (outputs, _) = run(&program, &Given::default()).expect("the program runs");
        assert_eq!(outputs.values.get(&(constants::BUILTIN_NONE, 3)), Some(&[4, 0, 0, 0]));
    }

    /// What a run refuses: an else outside an if, a loop left open, a value read before it is made, an operation it does
    /// not take, a loop that never ends.
    #[test]
    fn a_run_refuses_what_it_cannot_take() {
        let (types, vars) = one_output();
        let refused = |instrs| run(&flat(types.clone(), vars.clone(), instrs), &Given::default()).err().unwrap_or_default();
        assert_eq!(refused(vec![control(constants::FLAT_ELSE, &[])]), "an else outside an if");
        assert_eq!(refused(vec![control(constants::FLAT_LOOP, &[])]), "an if or loop left open");
        assert_eq!(refused(vec![store(9)]), "value 9 read before it is made");
        assert_eq!(refused(vec![constant(1, [0; 4]), alu("no such operation", 2, &[1], 1)]), "an operation the reference does not take: no such operation");
        assert_eq!(refused(vec![control(constants::FLAT_LOOP, &[]), control(constants::FLAT_END_LOOP, &[])]), "more steps than a run takes");
    }
}
