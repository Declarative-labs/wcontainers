//! A context for unit tests that looks at every call the back end makes (the method's name and its scalar
//! arguments) and then calls the wrapped context's own method; written by a script from the OpenGL ES crate's
//! trait, one method a method. It holds the back end to its rule that only GL values that differ are set: a call setting a piece of context state to the value the last call set it to is noted as
//! redundant, and a context dropped with such a call fails its test. Only state no other call changes behind
//! the set is judged: a deletion forgets the bindings it may undo, and a call setting several indexed values
//! at once forgets each of them, so nothing is judged from a value the context may no longer hold. The pieces
//! judged are those of the state blocks and the pass (capabilities, scissor, viewport, depth, blending, colour
//! masks, faces, offsets, clip control, vertex arrays); the bindings of units, samplers, framebuffers and
//! programs and the stencil functions, operations and masks are set again by the copy and upload routes
//! (1,735 active units, 727 textures, 377 framebuffers, 354 samplers, 196 stencil functions, 102 programs,
//! 23 stencil masks and 18 stencil operations over the suite, run 47), so they are not judged.

use core::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use wcontainers_opengl_es::constants as gles;
use wcontainers_opengl_es::{CompressedPixelUnpack, OpenGlEs, PixelPack, PixelUnpack};

/// A piece of context state: the setting call's family and the arguments that pick the piece.
type Piece = (&'static str, Vec<String>);

/// A context whose calls are looked at.
pub(crate) struct Recorded<O> {
    pub(crate) inner: O,
    /// The value each known piece of state was last set to.
    state: RefCell<BTreeMap<Piece, Vec<String>>>,
    /// The calls that set a piece of state to the value it held.
    pub(crate) redundant: RefCell<Vec<String>>,
    /// While Some, every call made, as `name(arguments)`, in order (for tests counting calls).
    pub(crate) log: RefCell<Option<Vec<String>>>,
    /// GL names whose first integer `get_integerv`, `get_programiv`, `get_queryiv_ext`,
    /// `get_query_objectuiv` and `get_synciv` answer in place of the wrapped context's answer (for tests of what
    /// reads GL's values, standing for a value no call of the trait can set).
    pub(crate) answers: RefCell<BTreeMap<u32, i32>>,
    /// While set, `create_shader` makes nothing and answers 0, as GL does when it cannot make a
    /// shader (for tests of a program GL cannot make).
    pub(crate) no_shaders: core::cell::Cell<bool>,
    /// The kind of object GL has no memory for: asked for names of it, it gives zeros.
    pub(crate) none_of: core::cell::Cell<Option<&'static str>>,
    /// While set, GL makes no sync object, as in a lost context.
    pub(crate) no_syncs: core::cell::Cell<bool>,
    /// While set, no buffer can be read.
    pub(crate) no_reads: core::cell::Cell<bool>,
    /// While set, every shader source GL is given ends in a `#error` line, so its compile fails (for
    /// tests of a program GL cannot build).
    pub(crate) failing_sources: core::cell::Cell<bool>,
    /// How many shader sources GL still compiles where set, as with [`Recorded::failing_sources`] after them.
    pub(crate) sources_left: core::cell::Cell<Option<u32>>,
    /// While set, no program links, and each one's log is [`link_failure`].
    pub(crate) failing_links: core::cell::Cell<bool>,
    /// How many times more GL answers that a query's result is not available yet.
    pub(crate) late_results: core::cell::Cell<u32>,
    /// The query whose result GL never has.
    pub(crate) unanswered: core::cell::Cell<Option<u32>>,
    /// The internal format GL has no storage of several samples for.
    pub(crate) one_sample: core::cell::Cell<Option<u32>>,
    /// While set, GL draws into no framebuffer, as it may not into a mix of formats.
    pub(crate) incomplete: core::cell::Cell<bool>,
    /// While set, GL has no timer queries.
    pub(crate) no_timers: core::cell::Cell<bool>,
    /// Texts replaced in every shader source GL is given, for a device whose draws write something else.
    pub(crate) sources: RefCell<Vec<(&'static str, &'static str)>>,
    /// The storage GL gives `DEPTH_COMPONENT24` where set, as a device may that has no 24-bit depth.
    pub(crate) depth24: core::cell::Cell<Option<u32>>,
    /// While set, a depth bias is rounded to whole units, as GL may; what GL was given it still answers.
    pub(crate) whole_bias: core::cell::Cell<bool>,
    given_bias: core::cell::Cell<f32>,
    /// ANGLE's polygon mode, where `extensions` names it: kept and answered here, the context's draws unchanged.
    polygon_mode: core::cell::Cell<u32>,
    /// ANGLE's provoking vertex, as its polygon mode.
    provoking: core::cell::Cell<u32>,
    /// Extensions GL names after the wrapped context's own.
    pub(crate) extensions: RefCell<Vec<&'static str>>,
    /// Whether each buffer holds indices or other data, as its first binding to a target of either said, and the buffer
    /// each target has: WebGL binds none to a target of the other kind and copies none into one, which GL takes.
    kinds: RefCell<BTreeMap<u32, bool>>,
    bound: RefCell<BTreeMap<u32, u32>>,
    /// The names GL gave of each kind of object and none has deleted: GL ignores a delete of any other, which would leave
    /// the object meant.
    names: RefCell<BTreeSet<(&'static str, u32)>>,
    /// Errors `get_error` answers, first to last, before the wrapped context's own (for tests of
    /// what an error GL records does, which no call of the trait can make on purpose).
    pub(crate) errors: RefCell<Vec<u32>>,
}

/// The log of `program` while [`Recorded::failing_links`] is set.
pub(crate) fn link_failure(program: u32) -> String {
    format!("program {program}: a planted failure")
}

impl<O> Recorded<O> {
    pub(crate) fn new(inner: O) -> Recorded<O> {
        Recorded {
            inner,
            state: RefCell::new(BTreeMap::new()),
            redundant: RefCell::new(Vec::new()),
            log: RefCell::new(None),
            answers: RefCell::new(BTreeMap::new()),
            no_shaders: core::cell::Cell::new(false),
            none_of: core::cell::Cell::new(None),
            no_syncs: core::cell::Cell::new(false),
            no_reads: core::cell::Cell::new(false),
            failing_sources: core::cell::Cell::new(false),
            sources_left: core::cell::Cell::new(None),
            failing_links: core::cell::Cell::new(false),
            late_results: core::cell::Cell::new(0),
            unanswered: core::cell::Cell::new(None),
            one_sample: core::cell::Cell::new(None),
            incomplete: core::cell::Cell::new(false),
            no_timers: core::cell::Cell::new(false),
            sources: RefCell::new(Vec::new()),
            depth24: core::cell::Cell::new(None),
            whole_bias: core::cell::Cell::new(false),
            given_bias: core::cell::Cell::new(0.0),
            polygon_mode: core::cell::Cell::new(gles::FILL_ANGLE),
            provoking: core::cell::Cell::new(gles::LAST_VERTEX_CONVENTION),
            extensions: RefCell::new(Vec::new()),
            kinds: RefCell::new(BTreeMap::new()),
            bound: RefCell::new(BTreeMap::new()),
            names: RefCell::new(BTreeSet::new()),
            errors: RefCell::new(Vec::new()),
        }
    }

    fn has_polygon_mode(&self) -> bool {
        self.extensions.borrow().contains(&"GL_ANGLE_polygon_mode")
    }

    fn has_provoking_vertex(&self) -> bool {
        let extensions = self.extensions.borrow();
        extensions.contains(&"GL_ANGLE_provoking_vertex")
    }

    /// Notes `buffer` bound to `target`, which WebGL refuses where the buffer is of the other kind.
    fn holds(&self, target: u32, buffer: u32) {
        self.bound.borrow_mut().insert(target, buffer);
        if buffer == 0 || matches!(target, gles::COPY_READ_BUFFER | gles::COPY_WRITE_BUFFER) {
            return;
        }
        let indices = target == gles::ELEMENT_ARRAY_BUFFER;
        let first = *self.kinds.borrow_mut().entry(buffer).or_insert(indices);
        assert_eq!(
            first, indices,
            "buffer {buffer} bound to {target:#x}, of indices or not as its first binding was"
        );
    }

    /// Notes the `names` GL gave for objects of `kind`.
    fn given(&self, kind: &'static str, names: &[u32]) {
        let names = names.iter().map(|name| (kind, *name));
        self.names.borrow_mut().extend(names);
    }

    /// Takes `names` of `kind` as deleted, each of which GL must have given.
    fn gone(&self, kind: &'static str, names: &[u32]) {
        for name in names {
            assert!(
                self.names.borrow_mut().remove(&(kind, *name)),
                "{name} is no name of {kind} GL gave"
            );
        }
    }

    /// A depth bias as GL takes it.
    fn biased(&self, units: f32) -> f32 {
        self.given_bias.set(units);
        match self.whole_bias.get() {
            true => units.round(),
            false => units,
        }
    }

    fn note(&self, name: &'static str, args: Vec<String>) {
        if let Some(log) = self.log.borrow_mut().as_mut() {
            log.push(format!("{name}({})", args.join(", ")));
        }
        self.judge(name, &args);
    }

    /// Notes `name(args)` as redundant where it sets a known piece of state to the value it holds,
    /// then keeps the value it sets (or forgets what the call may change).
    fn judge(&self, name: &'static str, args: &[String]) {
        let mut state = self.state.borrow_mut();
        let forget = |state: &mut BTreeMap<Piece, Vec<String>>, families: &[&str]| {
            state.retain(|piece, _| !families.contains(&piece.0));
        };
        let a = |k: usize| args[k].clone();
        let (piece, value): (Piece, Vec<String>) = match name {
            "delete_vertex_arrays" => return forget(&mut state, &["bind_vertex_array"]),
            "enable" | "disable" => {
                state.retain(|piece, _| !(piece.0 == "enablei" && piece.1[0] == args[0]));
                (("enable", vec![a(0)]), vec![name.into()])
            }
            "enablei_oes" | "disablei_oes" => {
                state.remove(&("enable", vec![a(0)]));
                (("enablei", vec![a(0), a(1)]), vec![name.into()])
            }
            "color_mask" | "blend_func_separate" | "blend_equation_separate" => {
                let indexed = match name {
                    "color_mask" => "color_maski_oes",
                    "blend_func_separate" => "blend_func_separatei_oes",
                    _ => "blend_equation_separatei_oes",
                };
                forget(&mut state, &[indexed]);
                ((name, Vec::new()), args.to_vec())
            }
            "color_maski_oes" | "blend_func_separatei_oes" | "blend_equation_separatei_oes" => {
                let whole = match name {
                    "color_maski_oes" => "color_mask",
                    "blend_func_separatei_oes" => "blend_func_separate",
                    _ => "blend_equation_separate",
                };
                forget(&mut state, &[whole]);
                ((name, vec![a(0)]), args[1..].to_vec())
            }
            // `polygonOffset` is the clamped offset with a clamp of zero (EXT_polygon_offset_clamp).
            "polygon_offset" => (
                ("polygon_offset_clamp_ext", Vec::new()),
                vec![a(0), a(1), "0.0".into()],
            ),
            "scissor"
            | "viewport"
            | "depth_func"
            | "depth_mask"
            | "blend_color"
            | "cull_face"
            | "front_face"
            | "depth_rangef"
            | "bind_vertex_array"
            | "clip_control_ext"
            | "polygon_offset_clamp_ext"
            | "provoking_vertex_angle" => ((name, Vec::new()), args.to_vec()),
            "polygon_mode_angle" => ((name, vec![a(0)]), args[1..].to_vec()),
            _ => return,
        };
        if state.get(&piece) == Some(&value) {
            self.redundant
                .borrow_mut()
                .push(format!("{name}({})", args.join(", ")));
        }
        state.insert(piece, value);
    }
}

/// A context dropped after a redundant set fails the test that made it (unless that test already failed).
impl<O> Drop for Recorded<O> {
    fn drop(&mut self) {
        let redundant = self.redundant.get_mut();
        if !std::thread::panicking() {
            assert!(
                redundant.is_empty(),
                "{} calls set GL state to the value it held: {:?}",
                redundant.len(),
                redundant
            );
        }
    }
}

impl<O: OpenGlEs> OpenGlEs for Recorded<O> {
    type Fence = O::Fence;

    fn active_texture(&self, texture: u32) {
        self.note("active_texture", vec![format!("{texture:?}")]);
        self.inner.active_texture(texture)
    }

    fn attach_shader(&self, program: u32, shader: u32) {
        self.note(
            "attach_shader",
            vec![format!("{program:?}"), format!("{shader:?}")],
        );
        self.inner.attach_shader(program, shader)
    }

    fn begin_query(&self, target: u32, id: u32) {
        self.note(
            "begin_query",
            vec![format!("{target:?}"), format!("{id:?}")],
        );
        self.inner.begin_query(target, id)
    }

    fn begin_transform_feedback(&self, primitive_mode: u32) {
        self.note(
            "begin_transform_feedback",
            vec![format!("{primitive_mode:?}")],
        );
        self.inner.begin_transform_feedback(primitive_mode)
    }

    fn bind_buffer(&self, target: u32, buffer: u32) {
        self.note(
            "bind_buffer",
            vec![format!("{target:?}"), format!("{buffer:?}")],
        );
        self.holds(target, buffer);
        self.inner.bind_buffer(target, buffer)
    }

    fn bind_buffer_base(&self, target: u32, index: u32, buffer: u32) {
        self.note(
            "bind_buffer_base",
            vec![
                format!("{target:?}"),
                format!("{index:?}"),
                format!("{buffer:?}"),
            ],
        );
        self.holds(target, buffer);
        self.inner.bind_buffer_base(target, index, buffer)
    }

    fn bind_buffer_range(&self, target: u32, index: u32, buffer: u32, offset: i64, size: i64) {
        self.note(
            "bind_buffer_range",
            vec![
                format!("{target:?}"),
                format!("{index:?}"),
                format!("{buffer:?}"),
                format!("{offset:?}"),
                format!("{size:?}"),
            ],
        );
        self.holds(target, buffer);
        self.inner
            .bind_buffer_range(target, index, buffer, offset, size)
    }

    fn bind_framebuffer(&self, target: u32, framebuffer: u32) {
        self.note(
            "bind_framebuffer",
            vec![format!("{target:?}"), format!("{framebuffer:?}")],
        );
        self.inner.bind_framebuffer(target, framebuffer)
    }

    fn bind_renderbuffer(&self, target: u32, renderbuffer: u32) {
        self.note(
            "bind_renderbuffer",
            vec![format!("{target:?}"), format!("{renderbuffer:?}")],
        );
        self.inner.bind_renderbuffer(target, renderbuffer)
    }

    fn bind_sampler(&self, unit: u32, sampler: u32) {
        self.note(
            "bind_sampler",
            vec![format!("{unit:?}"), format!("{sampler:?}")],
        );
        self.inner.bind_sampler(unit, sampler)
    }

    fn bind_texture(&self, target: u32, texture: u32) {
        self.note(
            "bind_texture",
            vec![format!("{target:?}"), format!("{texture:?}")],
        );
        self.inner.bind_texture(target, texture)
    }

    fn bind_vertex_array(&self, array: u32) {
        self.note("bind_vertex_array", vec![format!("{array:?}")]);
        self.inner.bind_vertex_array(array)
    }

    fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        self.note(
            "blend_color",
            vec![
                format!("{red:?}"),
                format!("{green:?}"),
                format!("{blue:?}"),
                format!("{alpha:?}"),
            ],
        );
        self.inner.blend_color(red, green, blue, alpha)
    }

    fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        self.note(
            "blend_equation_separate",
            vec![format!("{mode_rgb:?}"), format!("{mode_alpha:?}")],
        );
        self.inner.blend_equation_separate(mode_rgb, mode_alpha)
    }

    fn blend_func_separate(
        &self,
        sfactor_rgb: u32,
        dfactor_rgb: u32,
        sfactor_alpha: u32,
        dfactor_alpha: u32,
    ) {
        self.note(
            "blend_func_separate",
            vec![
                format!("{sfactor_rgb:?}"),
                format!("{dfactor_rgb:?}"),
                format!("{sfactor_alpha:?}"),
                format!("{dfactor_alpha:?}"),
            ],
        );
        self.inner
            .blend_func_separate(sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha)
    }

    fn blit_framebuffer(
        &self,
        src_x0: i32,
        src_y0: i32,
        src_x1: i32,
        src_y1: i32,
        dst_x0: i32,
        dst_y0: i32,
        dst_x1: i32,
        dst_y1: i32,
        mask: u32,
        filter: u32,
    ) {
        self.note(
            "blit_framebuffer",
            vec![
                format!("{src_x0:?}"),
                format!("{src_y0:?}"),
                format!("{src_x1:?}"),
                format!("{src_y1:?}"),
                format!("{dst_x0:?}"),
                format!("{dst_y0:?}"),
                format!("{dst_x1:?}"),
                format!("{dst_y1:?}"),
                format!("{mask:?}"),
                format!("{filter:?}"),
            ],
        );
        self.inner.blit_framebuffer(
            src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter,
        )
    }

    fn buffer_data(&self, target: u32, size: i64, data: Option<&[u8]>, usage: u32) {
        self.note(
            "buffer_data",
            vec![
                format!("{target:?}"),
                format!("{size:?}"),
                format!("{usage:?}"),
            ],
        );
        let read = matches!(
            usage,
            gles::STREAM_READ | gles::STATIC_READ | gles::DYNAMIC_READ
        );
        assert!(
            !read || target != gles::ELEMENT_ARRAY_BUFFER,
            "a buffer of indices said to be read, which Chrome fails"
        );
        self.inner.buffer_data(target, size, data, usage)
    }

    fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        self.note(
            "buffer_sub_data",
            vec![format!("{target:?}"), format!("{offset:?}")],
        );
        self.inner.buffer_sub_data(target, offset, data)
    }

    fn check_framebuffer_status(&self, target: u32) -> u32 {
        self.note("check_framebuffer_status", vec![format!("{target:?}")]);
        match self.incomplete.get() {
            true => gles::FRAMEBUFFER_UNSUPPORTED,
            false => self.inner.check_framebuffer_status(target),
        }
    }

    fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
        self.note(
            "clear_bufferfi",
            vec![
                format!("{buffer:?}"),
                format!("{drawbuffer:?}"),
                format!("{depth:?}"),
                format!("{stencil:?}"),
            ],
        );
        self.inner
            .clear_bufferfi(buffer, drawbuffer, depth, stencil)
    }

    fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, value: &[f32]) {
        self.note(
            "clear_bufferfv",
            vec![format!("{buffer:?}"), format!("{drawbuffer:?}")],
        );
        self.inner.clear_bufferfv(buffer, drawbuffer, value)
    }

    fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, value: &[i32]) {
        self.note(
            "clear_bufferiv",
            vec![format!("{buffer:?}"), format!("{drawbuffer:?}")],
        );
        self.inner.clear_bufferiv(buffer, drawbuffer, value)
    }

    fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, value: &[u32]) {
        self.note(
            "clear_bufferuiv",
            vec![format!("{buffer:?}"), format!("{drawbuffer:?}")],
        );
        self.inner.clear_bufferuiv(buffer, drawbuffer, value)
    }

    fn client_wait_sync(&self, sync: &Self::Fence, flags: u32, timeout: u64) -> u32 {
        self.note(
            "client_wait_sync",
            vec![format!("{flags:?}"), format!("{timeout:?}")],
        );
        self.inner.client_wait_sync(sync, flags, timeout)
    }

    fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        self.note(
            "color_mask",
            vec![
                format!("{red:?}"),
                format!("{green:?}"),
                format!("{blue:?}"),
                format!("{alpha:?}"),
            ],
        );
        self.inner.color_mask(red, green, blue, alpha)
    }

    fn compile_shader(&self, shader: u32) {
        self.note("compile_shader", vec![format!("{shader:?}")]);
        self.inner.compile_shader(shader)
    }

    fn compressed_tex_sub_image_2d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        format: u32,
        data: CompressedPixelUnpack<'_>,
    ) {
        self.note(
            "compressed_tex_sub_image_2d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{format:?}"),
            ],
        );
        self.inner.compressed_tex_sub_image_2d(
            target, level, xoffset, yoffset, width, height, format, data,
        )
    }

    fn compressed_tex_sub_image_3d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        zoffset: i32,
        width: i32,
        height: i32,
        depth: i32,
        format: u32,
        data: CompressedPixelUnpack<'_>,
    ) {
        self.note(
            "compressed_tex_sub_image_3d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{zoffset:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{depth:?}"),
                format!("{format:?}"),
            ],
        );
        self.inner.compressed_tex_sub_image_3d(
            target, level, xoffset, yoffset, zoffset, width, height, depth, format, data,
        )
    }

    fn copy_buffer_sub_data(
        &self,
        read_target: u32,
        write_target: u32,
        read_offset: i64,
        write_offset: i64,
        size: i64,
    ) {
        self.note(
            "copy_buffer_sub_data",
            vec![
                format!("{read_target:?}"),
                format!("{write_target:?}"),
                format!("{read_offset:?}"),
                format!("{write_offset:?}"),
                format!("{size:?}"),
            ],
        );
        let kind = |target| {
            let buffer = self.bound.borrow().get(&target).copied();
            buffer.and_then(|buffer| self.kinds.borrow().get(&buffer).copied())
        };
        if let (Some(from), Some(to)) = (kind(read_target), kind(write_target)) {
            assert_eq!(
                from, to,
                "a copy between a buffer of indices and one of other data"
            );
        }
        self.inner
            .copy_buffer_sub_data(read_target, write_target, read_offset, write_offset, size)
    }

    fn copy_tex_sub_image_2d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        self.note(
            "copy_tex_sub_image_2d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{x:?}"),
                format!("{y:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner
            .copy_tex_sub_image_2d(target, level, xoffset, yoffset, x, y, width, height)
    }

    fn copy_tex_sub_image_3d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        zoffset: i32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        self.note(
            "copy_tex_sub_image_3d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{zoffset:?}"),
                format!("{x:?}"),
                format!("{y:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner.copy_tex_sub_image_3d(
            target, level, xoffset, yoffset, zoffset, x, y, width, height,
        )
    }

    fn create_program(&self) -> u32 {
        self.note("create_program", vec![]);
        if self.none_of.get() == Some("programs") {
            return 0;
        }
        let program = self.inner.create_program();
        self.given("programs", &[program]);
        program
    }

    fn create_shader(&self, type_: u32) -> u32 {
        self.note("create_shader", vec![format!("{type_:?}")]);
        if self.no_shaders.get() {
            return 0;
        }
        let shader = self.inner.create_shader(type_);
        self.given("shaders", &[shader]);
        shader
    }

    fn cull_face(&self, mode: u32) {
        self.note("cull_face", vec![format!("{mode:?}")]);
        self.inner.cull_face(mode)
    }

    fn delete_buffers(&self, buffers: &[u32]) {
        self.note("delete_buffers", vec![]);
        for buffer in buffers {
            self.kinds.borrow_mut().remove(buffer);
            self.bound.borrow_mut().retain(|_, held| held != buffer);
        }
        self.gone("buffers", buffers);
        self.inner.delete_buffers(buffers)
    }

    fn delete_framebuffers(&self, framebuffers: &[u32]) {
        self.note("delete_framebuffers", vec![]);
        self.gone("framebuffers", framebuffers);
        self.inner.delete_framebuffers(framebuffers)
    }

    fn delete_program(&self, program: u32) {
        self.note("delete_program", vec![format!("{program:?}")]);
        self.gone("programs", &[program]);
        self.inner.delete_program(program)
    }

    fn delete_queries(&self, ids: &[u32]) {
        self.note("delete_queries", vec![]);
        self.gone("queries", ids);
        self.inner.delete_queries(ids)
    }

    fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
        self.note("delete_renderbuffers", vec![]);
        self.gone("renderbuffers", renderbuffers);
        self.inner.delete_renderbuffers(renderbuffers)
    }

    fn delete_samplers(&self, samplers: &[u32]) {
        self.note("delete_samplers", vec![]);
        self.gone("samplers", samplers);
        self.inner.delete_samplers(samplers)
    }

    fn delete_shader(&self, shader: u32) {
        self.note("delete_shader", vec![format!("{shader:?}")]);
        self.gone("shaders", &[shader]);
        self.inner.delete_shader(shader)
    }

    fn delete_sync(&self, sync: &Self::Fence) {
        self.note("delete_sync", vec![]);
        self.inner.delete_sync(sync)
    }

    fn delete_textures(&self, textures: &[u32]) {
        self.note("delete_textures", vec![]);
        self.gone("textures", textures);
        self.inner.delete_textures(textures)
    }

    fn delete_vertex_arrays(&self, arrays: &[u32]) {
        self.note("delete_vertex_arrays", vec![]);
        self.gone("vertex_arrays", arrays);
        self.inner.delete_vertex_arrays(arrays)
    }

    fn depth_func(&self, func: u32) {
        self.note("depth_func", vec![format!("{func:?}")]);
        self.inner.depth_func(func)
    }

    fn depth_mask(&self, flag: bool) {
        self.note("depth_mask", vec![format!("{flag:?}")]);
        self.inner.depth_mask(flag)
    }

    fn depth_rangef(&self, n: f32, f: f32) {
        self.note("depth_rangef", vec![format!("{n:?}"), format!("{f:?}")]);
        self.inner.depth_rangef(n, f)
    }

    fn detach_shader(&self, program: u32, shader: u32) {
        self.note(
            "detach_shader",
            vec![format!("{program:?}"), format!("{shader:?}")],
        );
        self.inner.detach_shader(program, shader)
    }

    fn disable(&self, cap: u32) {
        self.note("disable", vec![format!("{cap:?}")]);
        self.inner.disable(cap)
    }

    fn disable_vertex_attrib_array(&self, index: u32) {
        self.note("disable_vertex_attrib_array", vec![format!("{index:?}")]);
        self.inner.disable_vertex_attrib_array(index)
    }

    fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        self.note(
            "draw_arrays",
            vec![
                format!("{mode:?}"),
                format!("{first:?}"),
                format!("{count:?}"),
            ],
        );
        self.inner.draw_arrays(mode, first, count)
    }

    fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instancecount: i32) {
        self.note(
            "draw_arrays_instanced",
            vec![
                format!("{mode:?}"),
                format!("{first:?}"),
                format!("{count:?}"),
                format!("{instancecount:?}"),
            ],
        );
        self.inner
            .draw_arrays_instanced(mode, first, count, instancecount)
    }

    fn draw_buffers(&self, bufs: &[u32]) {
        self.note("draw_buffers", vec![]);
        self.inner.draw_buffers(bufs)
    }

    fn draw_elements_instanced(
        &self,
        mode: u32,
        count: i32,
        type_: u32,
        indices: u64,
        instancecount: i32,
    ) {
        self.note(
            "draw_elements_instanced",
            vec![
                format!("{mode:?}"),
                format!("{count:?}"),
                format!("{type_:?}"),
                format!("{indices:?}"),
                format!("{instancecount:?}"),
            ],
        );
        self.inner
            .draw_elements_instanced(mode, count, type_, indices, instancecount)
    }

    fn enable(&self, cap: u32) {
        self.note("enable", vec![format!("{cap:?}")]);
        self.inner.enable(cap)
    }

    fn enable_vertex_attrib_array(&self, index: u32) {
        self.note("enable_vertex_attrib_array", vec![format!("{index:?}")]);
        self.inner.enable_vertex_attrib_array(index)
    }

    fn end_query(&self, target: u32) {
        self.note("end_query", vec![format!("{target:?}")]);
        self.inner.end_query(target)
    }

    fn end_transform_feedback(&self) {
        self.note("end_transform_feedback", vec![]);
        self.inner.end_transform_feedback()
    }

    fn fence_sync(&self, condition: u32, flags: u32) -> Option<Self::Fence> {
        self.note(
            "fence_sync",
            vec![format!("{condition:?}"), format!("{flags:?}")],
        );
        match self.no_syncs.get() {
            true => None,
            false => self.inner.fence_sync(condition, flags),
        }
    }

    fn finish(&self) {
        self.note("finish", vec![]);
        self.inner.finish()
    }

    fn flush(&self) {
        self.note("flush", vec![]);
        self.inner.flush()
    }

    fn framebuffer_renderbuffer(
        &self,
        target: u32,
        attachment: u32,
        renderbuffertarget: u32,
        renderbuffer: u32,
    ) {
        self.note(
            "framebuffer_renderbuffer",
            vec![
                format!("{target:?}"),
                format!("{attachment:?}"),
                format!("{renderbuffertarget:?}"),
                format!("{renderbuffer:?}"),
            ],
        );
        self.inner
            .framebuffer_renderbuffer(target, attachment, renderbuffertarget, renderbuffer)
    }

    fn framebuffer_texture_2d(
        &self,
        target: u32,
        attachment: u32,
        textarget: u32,
        texture: u32,
        level: i32,
    ) {
        self.note(
            "framebuffer_texture_2d",
            vec![
                format!("{target:?}"),
                format!("{attachment:?}"),
                format!("{textarget:?}"),
                format!("{texture:?}"),
                format!("{level:?}"),
            ],
        );
        self.inner
            .framebuffer_texture_2d(target, attachment, textarget, texture, level)
    }

    fn framebuffer_texture_layer(
        &self,
        target: u32,
        attachment: u32,
        texture: u32,
        level: i32,
        layer: i32,
    ) {
        self.note(
            "framebuffer_texture_layer",
            vec![
                format!("{target:?}"),
                format!("{attachment:?}"),
                format!("{texture:?}"),
                format!("{level:?}"),
                format!("{layer:?}"),
            ],
        );
        self.inner
            .framebuffer_texture_layer(target, attachment, texture, level, layer)
    }

    fn front_face(&self, mode: u32) {
        self.note("front_face", vec![format!("{mode:?}")]);
        self.inner.front_face(mode)
    }

    fn gen_buffers(&self, buffers: &mut [u32]) {
        self.note("gen_buffers", vec![]);
        if self.none_of.get() == Some("buffers") {
            return buffers.fill(0);
        }
        self.inner.gen_buffers(buffers);
        self.given("buffers", buffers);
    }

    fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
        self.note("gen_framebuffers", vec![]);
        if self.none_of.get() == Some("framebuffers") {
            return framebuffers.fill(0);
        }
        self.inner.gen_framebuffers(framebuffers);
        self.given("framebuffers", framebuffers);
    }

    fn gen_queries(&self, ids: &mut [u32]) {
        self.note("gen_queries", vec![]);
        if self.none_of.get() == Some("queries") {
            return ids.fill(0);
        }
        self.inner.gen_queries(ids);
        self.given("queries", ids);
    }

    fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
        self.note("gen_renderbuffers", vec![]);
        if self.none_of.get() == Some("renderbuffers") {
            return renderbuffers.fill(0);
        }
        self.inner.gen_renderbuffers(renderbuffers);
        self.given("renderbuffers", renderbuffers);
    }

    fn gen_samplers(&self, samplers: &mut [u32]) {
        self.note("gen_samplers", vec![]);
        if self.none_of.get() == Some("samplers") {
            return samplers.fill(0);
        }
        self.inner.gen_samplers(samplers);
        self.given("samplers", samplers);
    }

    fn gen_textures(&self, textures: &mut [u32]) {
        self.note("gen_textures", vec![]);
        if self.none_of.get() == Some("textures") {
            return textures.fill(0);
        }
        self.inner.gen_textures(textures);
        self.given("textures", textures);
    }

    fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
        self.note("gen_vertex_arrays", vec![]);
        if self.none_of.get() == Some("vertex_arrays") {
            return arrays.fill(0);
        }
        self.inner.gen_vertex_arrays(arrays);
        self.given("vertex_arrays", arrays);
    }

    fn generate_mipmap(&self, target: u32) {
        self.note("generate_mipmap", vec![format!("{target:?}")]);
        self.inner.generate_mipmap(target)
    }

    fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
        self.note("get_booleanv", vec![format!("{pname:?}")]);
        if self.has_polygon_mode() && pname == gles::POLYGON_OFFSET_LINE_ANGLE {
            return data.fill(false);
        }
        self.inner.get_booleanv(pname, data)
    }

    fn get_error(&self) -> u32 {
        self.note("get_error", vec![]);
        let mut errors = self.errors.borrow_mut();
        if !errors.is_empty() {
            return errors.remove(0);
        }
        self.inner.get_error()
    }

    fn get_floatv(&self, pname: u32, data: &mut [f32]) {
        self.note("get_floatv", vec![format!("{pname:?}")]);
        self.inner.get_floatv(pname, data);
        if self.whole_bias.get() && pname == gles::POLYGON_OFFSET_UNITS {
            data[0] = self.given_bias.get();
        }
    }

    fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
        self.note("get_integer64v", vec![format!("{pname:?}")]);
        self.inner.get_integer64v(pname, data)
    }

    fn get_integerv(&self, pname: u32, data: &mut [i32]) {
        self.note("get_integerv", vec![format!("{pname:?}")]);
        if self.has_polygon_mode() && pname == gles::POLYGON_MODE_ANGLE {
            return data.fill(self.polygon_mode.get() as i32);
        }
        if self.has_provoking_vertex() && pname == gles::PROVOKING_VERTEX_ANGLE {
            return data.fill(self.provoking.get() as i32);
        }
        self.inner.get_integerv(pname, data);
        let answers = self.answers.borrow();
        if let (Some(answer), Some(first)) = (answers.get(&pname), data.first_mut()) {
            *first = *answer;
        }
        if let (gles::NUM_EXTENSIONS, Some(count)) = (pname, data.first_mut()) {
            *count += self.extensions.borrow().len() as i32;
        }
    }

    fn get_internalformativ(
        &self,
        target: u32,
        internalformat: u32,
        pname: u32,
        params: &mut [i32],
    ) {
        self.note(
            "get_internalformativ",
            vec![
                format!("{target:?}"),
                format!("{internalformat:?}"),
                format!("{pname:?}"),
            ],
        );
        self.inner
            .get_internalformativ(target, internalformat, pname, params);
        if self.one_sample.get() == Some(internalformat) {
            params.fill(0);
        }
    }

    fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
        self.note("get_program_info_log", vec![format!("{program:?}")]);
        if self.failing_links.get() {
            let log = link_failure(program);
            info_log[..log.len()].copy_from_slice(log.as_bytes());
            return log.len() as i32;
        }
        self.inner.get_program_info_log(program, info_log)
    }

    fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
        self.note(
            "get_programiv",
            vec![format!("{program:?}"), format!("{pname:?}")],
        );
        self.inner.get_programiv(program, pname, params);
        if self.failing_links.get() {
            match pname {
                gles::LINK_STATUS => params[0] = 0,
                gles::INFO_LOG_LENGTH => params[0] = link_failure(program).len() as i32 + 1,
                _ => {}
            }
        }
        let answers = self.answers.borrow();
        if let (Some(answer), Some(first)) = (answers.get(&pname), params.first_mut()) {
            *first = *answer;
        }
    }

    fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
        self.note(
            "get_query_objectuiv",
            vec![format!("{id:?}"), format!("{pname:?}")],
        );
        self.inner.get_query_objectuiv(id, pname, params);
        let late = self.late_results.get();
        if pname == gles::QUERY_RESULT_AVAILABLE && late > 0 {
            self.late_results.set(late - 1);
            params[0] = 0;
        }
        if pname == gles::QUERY_RESULT_AVAILABLE && self.unanswered.get() == Some(id) {
            params[0] = 0;
        }
        let answers = self.answers.borrow();
        if let (Some(answer), Some(first)) = (answers.get(&pname), params.first_mut()) {
            *first = *answer as u32;
        }
    }

    fn get_shader_info_log(&self, shader: u32, info_log: &mut [u8]) -> i32 {
        self.note("get_shader_info_log", vec![format!("{shader:?}")]);
        self.inner.get_shader_info_log(shader, info_log)
    }

    fn get_shaderiv(&self, shader: u32, pname: u32, params: &mut [i32]) {
        self.note(
            "get_shaderiv",
            vec![format!("{shader:?}"), format!("{pname:?}")],
        );
        self.inner.get_shaderiv(shader, pname, params)
    }

    fn get_string(&self, name: u32) -> Option<Vec<u8>> {
        self.note("get_string", vec![format!("{name:?}")]);
        self.inner.get_string(name)
    }

    fn get_stringi(&self, name: u32, index: u32) -> Option<Vec<u8>> {
        self.note(
            "get_stringi",
            vec![format!("{name:?}"), format!("{index:?}")],
        );
        let named = self.extensions.borrow();
        if !named.is_empty() {
            let mut count = [0];
            self.inner.get_integerv(gles::NUM_EXTENSIONS, &mut count);
            if let Some(at) = index.checked_sub(count[0] as u32) {
                return named.get(at as usize).map(|n| n.as_bytes().to_vec());
            }
        }
        self.inner.get_stringi(name, index)
    }

    fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
        self.note("get_synciv", vec![format!("{pname:?}")]);
        let written = self.inner.get_synciv(sync, pname, values);
        let answers = self.answers.borrow();
        if let (Some(answer), Some(first)) = (answers.get(&pname), values.first_mut()) {
            *first = *answer;
        }
        written
    }

    fn get_uniform_block_index(&self, program: u32, uniform_block_name: &core::ffi::CStr) -> u32 {
        self.note("get_uniform_block_index", vec![format!("{program:?}")]);
        self.inner
            .get_uniform_block_index(program, uniform_block_name)
    }

    fn get_uniform_location(&self, program: u32, name: &core::ffi::CStr) -> i32 {
        self.note("get_uniform_location", vec![format!("{program:?}")]);
        self.inner.get_uniform_location(program, name)
    }

    fn get_vertex_attribiv(&self, index: u32, pname: u32, params: &mut [i32]) {
        self.note(
            "get_vertex_attribiv",
            vec![format!("{index:?}"), format!("{pname:?}")],
        );
        self.inner.get_vertex_attribiv(index, pname, params)
    }

    fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) {
        // The attachments too, which tests of a pass's discards read.
        self.note(
            "invalidate_framebuffer",
            vec![format!("{target:?}"), format!("{attachments:?}")],
        );
        self.inner.invalidate_framebuffer(target, attachments)
    }

    fn link_program(&self, program: u32) {
        self.note("link_program", vec![format!("{program:?}")]);
        self.inner.link_program(program)
    }

    fn pixel_storei(&self, pname: u32, param: i32) {
        self.note(
            "pixel_storei",
            vec![format!("{pname:?}"), format!("{param:?}")],
        );
        self.inner.pixel_storei(pname, param)
    }

    fn polygon_offset(&self, factor: f32, units: f32) {
        self.note(
            "polygon_offset",
            vec![format!("{factor:?}"), format!("{units:?}")],
        );
        self.inner.polygon_offset(factor, self.biased(units))
    }

    fn read_pixels(
        &self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        format: u32,
        type_: u32,
        pixels: PixelPack<'_>,
    ) {
        self.note(
            "read_pixels",
            vec![
                format!("{x:?}"),
                format!("{y:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{format:?}"),
                format!("{type_:?}"),
            ],
        );
        self.inner
            .read_pixels(x, y, width, height, format, type_, pixels)
    }

    fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        self.note(
            "renderbuffer_storage",
            vec![
                format!("{target:?}"),
                format!("{internalformat:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner
            .renderbuffer_storage(target, internalformat, width, height)
    }

    fn renderbuffer_storage_multisample(
        &self,
        target: u32,
        samples: i32,
        internalformat: u32,
        width: i32,
        height: i32,
    ) {
        self.note(
            "renderbuffer_storage_multisample",
            vec![
                format!("{target:?}"),
                format!("{samples:?}"),
                format!("{internalformat:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner
            .renderbuffer_storage_multisample(target, samples, internalformat, width, height)
    }

    fn sampler_parameterf(&self, sampler: u32, pname: u32, param: f32) {
        self.note(
            "sampler_parameterf",
            vec![
                format!("{sampler:?}"),
                format!("{pname:?}"),
                format!("{param:?}"),
            ],
        );
        self.inner.sampler_parameterf(sampler, pname, param)
    }

    fn sampler_parameteri(&self, sampler: u32, pname: u32, param: i32) {
        self.note(
            "sampler_parameteri",
            vec![
                format!("{sampler:?}"),
                format!("{pname:?}"),
                format!("{param:?}"),
            ],
        );
        self.inner.sampler_parameteri(sampler, pname, param)
    }

    fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        self.note(
            "scissor",
            vec![
                format!("{x:?}"),
                format!("{y:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner.scissor(x, y, width, height)
    }

    fn shader_source(&self, shader: u32, string: &[&[u8]]) {
        self.note("shader_source", vec![format!("{shader:?}")]);
        let left = self.sources_left.get();
        self.sources_left.set(left.map(|n| n.saturating_sub(1)));
        if self.failing_sources.get() || left == Some(0) {
            let mut failing = string.to_vec();
            failing.push(b"\n#error a planted failure\n");
            return self.inner.shader_source(shader, &failing);
        }
        let replaced = self.sources.borrow();
        if !replaced.is_empty() {
            let mut text = String::from_utf8_lossy(&string.concat()).into_owned();
            for (from, to) in replaced.iter() {
                text = text.replace(from, to);
            }
            return self.inner.shader_source(shader, &[text.as_bytes()]);
        }
        self.inner.shader_source(shader, string)
    }

    fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        self.note(
            "stencil_func",
            vec![
                format!("{func:?}"),
                format!("{ref_:?}"),
                format!("{mask:?}"),
            ],
        );
        self.inner.stencil_func(func, ref_, mask)
    }

    fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        self.note(
            "stencil_func_separate",
            vec![
                format!("{face:?}"),
                format!("{func:?}"),
                format!("{ref_:?}"),
                format!("{mask:?}"),
            ],
        );
        self.inner.stencil_func_separate(face, func, ref_, mask)
    }

    fn stencil_mask(&self, mask: u32) {
        self.note("stencil_mask", vec![format!("{mask:?}")]);
        self.inner.stencil_mask(mask)
    }

    fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        self.note(
            "stencil_op",
            vec![
                format!("{fail:?}"),
                format!("{zfail:?}"),
                format!("{zpass:?}"),
            ],
        );
        self.inner.stencil_op(fail, zfail, zpass)
    }

    fn stencil_op_separate(&self, face: u32, sfail: u32, dpfail: u32, dppass: u32) {
        self.note(
            "stencil_op_separate",
            vec![
                format!("{face:?}"),
                format!("{sfail:?}"),
                format!("{dpfail:?}"),
                format!("{dppass:?}"),
            ],
        );
        self.inner.stencil_op_separate(face, sfail, dpfail, dppass)
    }

    fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        self.note(
            "tex_parameteri",
            vec![
                format!("{target:?}"),
                format!("{pname:?}"),
                format!("{param:?}"),
            ],
        );
        self.inner.tex_parameteri(target, pname, param)
    }

    fn tex_storage_2d(
        &self,
        target: u32,
        levels: i32,
        internalformat: u32,
        width: i32,
        height: i32,
    ) {
        self.note(
            "tex_storage_2d",
            vec![
                format!("{target:?}"),
                format!("{levels:?}"),
                format!("{internalformat:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        let given = match (internalformat, self.depth24.get()) {
            (gles::DEPTH_COMPONENT24, Some(given)) => given,
            _ => internalformat,
        };
        self.inner
            .tex_storage_2d(target, levels, given, width, height)
    }

    fn tex_storage_3d(
        &self,
        target: u32,
        levels: i32,
        internalformat: u32,
        width: i32,
        height: i32,
        depth: i32,
    ) {
        self.note(
            "tex_storage_3d",
            vec![
                format!("{target:?}"),
                format!("{levels:?}"),
                format!("{internalformat:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{depth:?}"),
            ],
        );
        self.inner
            .tex_storage_3d(target, levels, internalformat, width, height, depth)
    }

    fn tex_sub_image_2d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        format: u32,
        type_: u32,
        pixels: PixelUnpack<'_>,
    ) {
        self.note(
            "tex_sub_image_2d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{format:?}"),
                format!("{type_:?}"),
            ],
        );
        self.inner.tex_sub_image_2d(
            target, level, xoffset, yoffset, width, height, format, type_, pixels,
        )
    }

    fn tex_sub_image_3d(
        &self,
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        zoffset: i32,
        width: i32,
        height: i32,
        depth: i32,
        format: u32,
        type_: u32,
        pixels: PixelUnpack<'_>,
    ) {
        self.note(
            "tex_sub_image_3d",
            vec![
                format!("{target:?}"),
                format!("{level:?}"),
                format!("{xoffset:?}"),
                format!("{yoffset:?}"),
                format!("{zoffset:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
                format!("{depth:?}"),
                format!("{format:?}"),
                format!("{type_:?}"),
            ],
        );
        self.inner.tex_sub_image_3d(
            target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, pixels,
        )
    }

    fn transform_feedback_varyings(
        &self,
        program: u32,
        varyings: &[&core::ffi::CStr],
        buffer_mode: u32,
    ) {
        self.note(
            "transform_feedback_varyings",
            vec![format!("{program:?}"), format!("{buffer_mode:?}")],
        );
        self.inner
            .transform_feedback_varyings(program, varyings, buffer_mode)
    }

    fn uniform1f(&self, location: i32, v0: f32) {
        self.note(
            "uniform1f",
            vec![format!("{location:?}"), format!("{v0:?}")],
        );
        self.inner.uniform1f(location, v0)
    }

    fn uniform1fv(&self, location: i32, value: &[f32]) {
        self.note("uniform1fv", vec![format!("{location:?}")]);
        self.inner.uniform1fv(location, value)
    }

    fn uniform1i(&self, location: i32, v0: i32) {
        self.note(
            "uniform1i",
            vec![format!("{location:?}"), format!("{v0:?}")],
        );
        self.inner.uniform1i(location, v0)
    }

    fn uniform1iv(&self, location: i32, value: &[i32]) {
        self.note("uniform1iv", vec![format!("{location:?}")]);
        self.inner.uniform1iv(location, value)
    }

    fn uniform1ui(&self, location: i32, v0: u32) {
        self.note(
            "uniform1ui",
            vec![format!("{location:?}"), format!("{v0:?}")],
        );
        self.inner.uniform1ui(location, v0)
    }

    fn uniform1uiv(&self, location: i32, value: &[u32]) {
        self.note("uniform1uiv", vec![format!("{location:?}")]);
        self.inner.uniform1uiv(location, value)
    }

    fn uniform2f(&self, location: i32, v0: f32, v1: f32) {
        self.note(
            "uniform2f",
            vec![
                format!("{location:?}"),
                format!("{v0:?}"),
                format!("{v1:?}"),
            ],
        );
        self.inner.uniform2f(location, v0, v1)
    }

    fn uniform2fv(&self, location: i32, value: &[f32]) {
        self.note("uniform2fv", vec![format!("{location:?}")]);
        self.inner.uniform2fv(location, value)
    }

    fn uniform2iv(&self, location: i32, value: &[i32]) {
        self.note("uniform2iv", vec![format!("{location:?}")]);
        self.inner.uniform2iv(location, value)
    }

    fn uniform2uiv(&self, location: i32, value: &[u32]) {
        self.note("uniform2uiv", vec![format!("{location:?}")]);
        self.inner.uniform2uiv(location, value)
    }

    fn uniform3fv(&self, location: i32, value: &[f32]) {
        self.note("uniform3fv", vec![format!("{location:?}")]);
        self.inner.uniform3fv(location, value)
    }

    fn uniform3i(&self, location: i32, v0: i32, v1: i32, v2: i32) {
        self.note(
            "uniform3i",
            vec![
                format!("{location:?}"),
                format!("{v0:?}"),
                format!("{v1:?}"),
                format!("{v2:?}"),
            ],
        );
        self.inner.uniform3i(location, v0, v1, v2)
    }

    fn uniform3iv(&self, location: i32, value: &[i32]) {
        self.note("uniform3iv", vec![format!("{location:?}")]);
        self.inner.uniform3iv(location, value)
    }

    fn uniform3uiv(&self, location: i32, value: &[u32]) {
        self.note("uniform3uiv", vec![format!("{location:?}")]);
        self.inner.uniform3uiv(location, value)
    }

    fn uniform4fv(&self, location: i32, value: &[f32]) {
        self.note("uniform4fv", vec![format!("{location:?}")]);
        self.inner.uniform4fv(location, value)
    }

    fn uniform4iv(&self, location: i32, value: &[i32]) {
        self.note("uniform4iv", vec![format!("{location:?}")]);
        self.inner.uniform4iv(location, value)
    }

    fn uniform4uiv(&self, location: i32, value: &[u32]) {
        self.note("uniform4uiv", vec![format!("{location:?}")]);
        self.inner.uniform4uiv(location, value)
    }

    fn uniform_block_binding(
        &self,
        program: u32,
        uniform_block_index: u32,
        uniform_block_binding: u32,
    ) {
        self.note(
            "uniform_block_binding",
            vec![
                format!("{program:?}"),
                format!("{uniform_block_index:?}"),
                format!("{uniform_block_binding:?}"),
            ],
        );
        self.inner
            .uniform_block_binding(program, uniform_block_index, uniform_block_binding)
    }

    fn uniform_matrix2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix2fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix2fv(location, transpose, value)
    }

    fn uniform_matrix2x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix2x3fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix2x3fv(location, transpose, value)
    }

    fn uniform_matrix2x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix2x4fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix2x4fv(location, transpose, value)
    }

    fn uniform_matrix3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix3fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix3fv(location, transpose, value)
    }

    fn uniform_matrix3x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix3x2fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix3x2fv(location, transpose, value)
    }

    fn uniform_matrix3x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix3x4fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix3x4fv(location, transpose, value)
    }

    fn uniform_matrix4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix4fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix4fv(location, transpose, value)
    }

    fn uniform_matrix4x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix4x2fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix4x2fv(location, transpose, value)
    }

    fn uniform_matrix4x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.note(
            "uniform_matrix4x3fv",
            vec![format!("{location:?}"), format!("{transpose:?}")],
        );
        self.inner.uniform_matrix4x3fv(location, transpose, value)
    }

    fn use_program(&self, program: u32) {
        self.note("use_program", vec![format!("{program:?}")]);
        self.inner.use_program(program)
    }

    fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
        self.note(
            "vertex_attrib_divisor",
            vec![format!("{index:?}"), format!("{divisor:?}")],
        );
        self.inner.vertex_attrib_divisor(index, divisor)
    }

    fn vertex_attrib_i_pointer(
        &self,
        index: u32,
        size: i32,
        type_: u32,
        stride: i32,
        pointer: u64,
    ) {
        self.note(
            "vertex_attrib_i_pointer",
            vec![
                format!("{index:?}"),
                format!("{size:?}"),
                format!("{type_:?}"),
                format!("{stride:?}"),
                format!("{pointer:?}"),
            ],
        );
        self.inner
            .vertex_attrib_i_pointer(index, size, type_, stride, pointer)
    }

    fn vertex_attrib_pointer(
        &self,
        index: u32,
        size: i32,
        type_: u32,
        normalized: bool,
        stride: i32,
        pointer: u64,
    ) {
        self.note(
            "vertex_attrib_pointer",
            vec![
                format!("{index:?}"),
                format!("{size:?}"),
                format!("{type_:?}"),
                format!("{normalized:?}"),
                format!("{stride:?}"),
                format!("{pointer:?}"),
            ],
        );
        self.inner
            .vertex_attrib_pointer(index, size, type_, normalized, stride, pointer)
    }

    fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        self.note(
            "viewport",
            vec![
                format!("{x:?}"),
                format!("{y:?}"),
                format!("{width:?}"),
                format!("{height:?}"),
            ],
        );
        self.inner.viewport(x, y, width, height)
    }

    fn blend_equation_separatei_oes(&self, buf: u32, mode_rgb: u32, mode_alpha: u32) -> Option<()> {
        self.note(
            "blend_equation_separatei_oes",
            vec![
                format!("{buf:?}"),
                format!("{mode_rgb:?}"),
                format!("{mode_alpha:?}"),
            ],
        );
        self.inner
            .blend_equation_separatei_oes(buf, mode_rgb, mode_alpha)
    }

    fn blend_func_separatei_oes(
        &self,
        buf: u32,
        src_rgb: u32,
        dst_rgb: u32,
        src_alpha: u32,
        dst_alpha: u32,
    ) -> Option<()> {
        self.note(
            "blend_func_separatei_oes",
            vec![
                format!("{buf:?}"),
                format!("{src_rgb:?}"),
                format!("{dst_rgb:?}"),
                format!("{src_alpha:?}"),
                format!("{dst_alpha:?}"),
            ],
        );
        self.inner
            .blend_func_separatei_oes(buf, src_rgb, dst_rgb, src_alpha, dst_alpha)
    }

    fn clip_control_ext(&self, origin: u32, depth: u32) -> Option<()> {
        self.note(
            "clip_control_ext",
            vec![format!("{origin:?}"), format!("{depth:?}")],
        );
        self.inner.clip_control_ext(origin, depth)
    }

    fn color_maski_oes(&self, index: u32, r: bool, g: bool, b: bool, a: bool) -> Option<()> {
        self.note(
            "color_maski_oes",
            vec![
                format!("{index:?}"),
                format!("{r:?}"),
                format!("{g:?}"),
                format!("{b:?}"),
                format!("{a:?}"),
            ],
        );
        self.inner.color_maski_oes(index, r, g, b, a)
    }

    fn disablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.note(
            "disablei_oes",
            vec![format!("{target:?}"), format!("{index:?}")],
        );
        self.inner.disablei_oes(target, index)
    }

    fn enablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.note(
            "enablei_oes",
            vec![format!("{target:?}"), format!("{index:?}")],
        );
        self.inner.enablei_oes(target, index)
    }

    fn get_query_objectui64v_ext(&self, id: u32, pname: u32, params: &mut [u64]) -> Option<()> {
        self.note(
            "get_query_objectui64v_ext",
            vec![format!("{id:?}"), format!("{pname:?}")],
        );
        self.inner.get_query_objectui64v_ext(id, pname, params)
    }

    fn get_queryiv_ext(&self, target: u32, pname: u32, params: &mut [i32]) -> Option<()> {
        self.note(
            "get_queryiv_ext",
            vec![format!("{target:?}"), format!("{pname:?}")],
        );
        if self.no_timers.get() {
            return None;
        }
        let got = self.inner.get_queryiv_ext(target, pname, params);
        let answers = self.answers.borrow();
        if let (Some(answer), Some(first)) = (answers.get(&pname), params.first_mut()) {
            *first = *answer;
        }
        got
    }

    fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
        self.note(
            "polygon_mode_angle",
            vec![format!("{face:?}"), format!("{mode:?}")],
        );
        if self.has_polygon_mode() {
            self.polygon_mode.set(mode);
            return Some(());
        }
        self.inner.polygon_mode_angle(face, mode)
    }

    fn polygon_offset_clamp_ext(&self, factor: f32, units: f32, clamp: f32) -> Option<()> {
        self.note(
            "polygon_offset_clamp_ext",
            vec![
                format!("{factor:?}"),
                format!("{units:?}"),
                format!("{clamp:?}"),
            ],
        );
        self.inner
            .polygon_offset_clamp_ext(factor, self.biased(units), clamp)
    }

    fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
        self.note("provoking_vertex_angle", vec![format!("{provoke_mode:?}")]);
        if self.has_provoking_vertex() {
            self.provoking.set(provoke_mode);
            return Some(());
        }
        self.inner.provoking_vertex_angle(provoke_mode)
    }

    fn query_counter_ext(&self, id: u32, target: u32) -> Option<()> {
        self.note(
            "query_counter_ext",
            vec![format!("{id:?}"), format!("{target:?}")],
        );
        self.inner.query_counter_ext(id, target)
    }

    fn map_buffer_range_read(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {
        self.note(
            "map_buffer_range_read",
            vec![format!("{target:?}"), format!("{offset:?}")],
        );
        !self.no_reads.get() && self.inner.map_buffer_range_read(target, offset, data)
    }
}

/// Each method of the recording context passes the wrapped context exactly the arguments it was given and notes
/// the call with them: on a context keeping every call's arguments ([`Probe`]), each method is called once, each
/// argument a value no other argument of the call shares (written by a script, one block a method).
pub(crate) mod each_call {
    use super::Recorded;
    use core::cell::RefCell;
    use wcontainers_opengl_es::{CompressedPixelUnpack, OpenGlEs, PixelPack, PixelUnpack};

    /// A context that keeps the name and arguments of each call and answers each with its type's default.
    #[derive(Default)]
    pub(crate) struct Probe {
        seen: RefCell<Vec<String>>,
    }

    impl Probe {
        fn saw(&self, call: String) {
            self.seen.borrow_mut().push(call);
        }
    }

    impl OpenGlEs for Probe {
        type Fence = u32;
        fn active_texture(&self, texture: u32) {
            self.saw(format!("active_texture({:?})", texture));
            Default::default()
        }

        fn attach_shader(&self, program: u32, shader: u32) {
            self.saw(format!("attach_shader({:?}, {:?})", program, shader));
            Default::default()
        }

        fn begin_query(&self, target: u32, id: u32) {
            self.saw(format!("begin_query({:?}, {:?})", target, id));
            Default::default()
        }

        fn begin_transform_feedback(&self, primitive_mode: u32) {
            self.saw(format!("begin_transform_feedback({:?})", primitive_mode));
            Default::default()
        }

        fn bind_buffer(&self, target: u32, buffer: u32) {
            self.saw(format!("bind_buffer({:?}, {:?})", target, buffer));
            Default::default()
        }

        fn bind_buffer_base(&self, target: u32, index: u32, buffer: u32) {
            self.saw(format!(
                "bind_buffer_base({:?}, {:?}, {:?})",
                target, index, buffer
            ));
            Default::default()
        }

        fn bind_buffer_range(&self, target: u32, index: u32, buffer: u32, offset: i64, size: i64) {
            self.saw(format!(
                "bind_buffer_range({:?}, {:?}, {:?}, {:?}, {:?})",
                target, index, buffer, offset, size
            ));
            Default::default()
        }

        fn bind_framebuffer(&self, target: u32, framebuffer: u32) {
            self.saw(format!("bind_framebuffer({:?}, {:?})", target, framebuffer));
            Default::default()
        }

        fn bind_renderbuffer(&self, target: u32, renderbuffer: u32) {
            self.saw(format!(
                "bind_renderbuffer({:?}, {:?})",
                target, renderbuffer
            ));
            Default::default()
        }

        fn bind_sampler(&self, unit: u32, sampler: u32) {
            self.saw(format!("bind_sampler({:?}, {:?})", unit, sampler));
            Default::default()
        }

        fn bind_texture(&self, target: u32, texture: u32) {
            self.saw(format!("bind_texture({:?}, {:?})", target, texture));
            Default::default()
        }

        fn bind_vertex_array(&self, array: u32) {
            self.saw(format!("bind_vertex_array({:?})", array));
            Default::default()
        }

        fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
            self.saw(format!(
                "blend_color({:?}, {:?}, {:?}, {:?})",
                red, green, blue, alpha
            ));
            Default::default()
        }

        fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
            self.saw(format!(
                "blend_equation_separate({:?}, {:?})",
                mode_rgb, mode_alpha
            ));
            Default::default()
        }

        fn blend_func_separate(
            &self,
            sfactor_rgb: u32,
            dfactor_rgb: u32,
            sfactor_alpha: u32,
            dfactor_alpha: u32,
        ) {
            self.saw(format!(
                "blend_func_separate({:?}, {:?}, {:?}, {:?})",
                sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha
            ));
            Default::default()
        }

        fn blit_framebuffer(
            &self,
            src_x0: i32,
            src_y0: i32,
            src_x1: i32,
            src_y1: i32,
            dst_x0: i32,
            dst_y0: i32,
            dst_x1: i32,
            dst_y1: i32,
            mask: u32,
            filter: u32,
        ) {
            self.saw(format!(
                "blit_framebuffer({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter
            ));
            Default::default()
        }

        fn buffer_data(&self, target: u32, size: i64, data: Option<&[u8]>, usage: u32) {
            self.saw(format!(
                "buffer_data({:?}, {:?}, {:?}, {:?})",
                target, size, data, usage
            ));
            Default::default()
        }

        fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
            self.saw(format!(
                "buffer_sub_data({:?}, {:?}, {:?})",
                target, offset, data
            ));
            Default::default()
        }

        fn check_framebuffer_status(&self, target: u32) -> u32 {
            self.saw(format!("check_framebuffer_status({:?})", target));
            Default::default()
        }

        fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
            self.saw(format!(
                "clear_bufferfi({:?}, {:?}, {:?}, {:?})",
                buffer, drawbuffer, depth, stencil
            ));
            Default::default()
        }

        fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, value: &[f32]) {
            self.saw(format!(
                "clear_bufferfv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            ));
            Default::default()
        }

        fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, value: &[i32]) {
            self.saw(format!(
                "clear_bufferiv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            ));
            Default::default()
        }

        fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, value: &[u32]) {
            self.saw(format!(
                "clear_bufferuiv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            ));
            Default::default()
        }

        fn client_wait_sync(&self, sync: &Self::Fence, flags: u32, timeout: u64) -> u32 {
            self.saw(format!(
                "client_wait_sync({:?}, {:?}, {:?})",
                sync, flags, timeout
            ));
            Default::default()
        }

        fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
            self.saw(format!(
                "color_mask({:?}, {:?}, {:?}, {:?})",
                red, green, blue, alpha
            ));
            Default::default()
        }

        fn compile_shader(&self, shader: u32) {
            self.saw(format!("compile_shader({:?})", shader));
            Default::default()
        }

        fn compressed_tex_sub_image_2d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            width: i32,
            height: i32,
            format: u32,
            data: CompressedPixelUnpack<'_>,
        ) {
            self.saw(format!(
                "compressed_tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, width, height, format, data
            ));
            Default::default()
        }

        fn compressed_tex_sub_image_3d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            zoffset: i32,
            width: i32,
            height: i32,
            depth: i32,
            format: u32,
            data: CompressedPixelUnpack<'_>,
        ) {
            self.saw(format!("compressed_tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})", target, level, xoffset, yoffset, zoffset, width, height, depth, format, data));
            Default::default()
        }

        fn copy_buffer_sub_data(
            &self,
            read_target: u32,
            write_target: u32,
            read_offset: i64,
            write_offset: i64,
            size: i64,
        ) {
            self.saw(format!(
                "copy_buffer_sub_data({:?}, {:?}, {:?}, {:?}, {:?})",
                read_target, write_target, read_offset, write_offset, size
            ));
            Default::default()
        }

        fn copy_tex_sub_image_2d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
        ) {
            self.saw(format!(
                "copy_tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, x, y, width, height
            ));
            Default::default()
        }

        fn copy_tex_sub_image_3d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            zoffset: i32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
        ) {
            self.saw(format!(
                "copy_tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, zoffset, x, y, width, height
            ));
            Default::default()
        }

        fn create_program(&self) -> u32 {
            self.saw(String::from("create_program()"));
            Default::default()
        }

        fn create_shader(&self, type_: u32) -> u32 {
            self.saw(format!("create_shader({:?})", type_));
            Default::default()
        }

        fn cull_face(&self, mode: u32) {
            self.saw(format!("cull_face({:?})", mode));
            Default::default()
        }

        fn delete_buffers(&self, buffers: &[u32]) {
            self.saw(format!("delete_buffers({:?})", buffers));
            Default::default()
        }

        fn delete_framebuffers(&self, framebuffers: &[u32]) {
            self.saw(format!("delete_framebuffers({:?})", framebuffers));
            Default::default()
        }

        fn delete_program(&self, program: u32) {
            self.saw(format!("delete_program({:?})", program));
            Default::default()
        }

        fn delete_queries(&self, ids: &[u32]) {
            self.saw(format!("delete_queries({:?})", ids));
            Default::default()
        }

        fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
            self.saw(format!("delete_renderbuffers({:?})", renderbuffers));
            Default::default()
        }

        fn delete_samplers(&self, samplers: &[u32]) {
            self.saw(format!("delete_samplers({:?})", samplers));
            Default::default()
        }

        fn delete_shader(&self, shader: u32) {
            self.saw(format!("delete_shader({:?})", shader));
            Default::default()
        }

        fn delete_sync(&self, sync: &Self::Fence) {
            self.saw(format!("delete_sync({:?})", sync));
            Default::default()
        }

        fn delete_textures(&self, textures: &[u32]) {
            self.saw(format!("delete_textures({:?})", textures));
            Default::default()
        }

        fn delete_vertex_arrays(&self, arrays: &[u32]) {
            self.saw(format!("delete_vertex_arrays({:?})", arrays));
            Default::default()
        }

        fn depth_func(&self, func: u32) {
            self.saw(format!("depth_func({:?})", func));
            Default::default()
        }

        fn depth_mask(&self, flag: bool) {
            self.saw(format!("depth_mask({:?})", flag));
            Default::default()
        }

        fn depth_rangef(&self, n: f32, f: f32) {
            self.saw(format!("depth_rangef({:?}, {:?})", n, f));
            Default::default()
        }

        fn detach_shader(&self, program: u32, shader: u32) {
            self.saw(format!("detach_shader({:?}, {:?})", program, shader));
            Default::default()
        }

        fn disable(&self, cap: u32) {
            self.saw(format!("disable({:?})", cap));
            Default::default()
        }

        fn disable_vertex_attrib_array(&self, index: u32) {
            self.saw(format!("disable_vertex_attrib_array({:?})", index));
            Default::default()
        }

        fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
            self.saw(format!("draw_arrays({:?}, {:?}, {:?})", mode, first, count));
            Default::default()
        }

        fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instancecount: i32) {
            self.saw(format!(
                "draw_arrays_instanced({:?}, {:?}, {:?}, {:?})",
                mode, first, count, instancecount
            ));
            Default::default()
        }

        fn draw_buffers(&self, bufs: &[u32]) {
            self.saw(format!("draw_buffers({:?})", bufs));
            Default::default()
        }

        fn draw_elements_instanced(
            &self,
            mode: u32,
            count: i32,
            type_: u32,
            indices: u64,
            instancecount: i32,
        ) {
            self.saw(format!(
                "draw_elements_instanced({:?}, {:?}, {:?}, {:?}, {:?})",
                mode, count, type_, indices, instancecount
            ));
            Default::default()
        }

        fn enable(&self, cap: u32) {
            self.saw(format!("enable({:?})", cap));
            Default::default()
        }

        fn enable_vertex_attrib_array(&self, index: u32) {
            self.saw(format!("enable_vertex_attrib_array({:?})", index));
            Default::default()
        }

        fn end_query(&self, target: u32) {
            self.saw(format!("end_query({:?})", target));
            Default::default()
        }

        fn end_transform_feedback(&self) {
            self.saw(String::from("end_transform_feedback()"));
            Default::default()
        }

        fn fence_sync(&self, condition: u32, flags: u32) -> Option<Self::Fence> {
            self.saw(format!("fence_sync({:?}, {:?})", condition, flags));
            Default::default()
        }

        fn finish(&self) {
            self.saw(String::from("finish()"));
            Default::default()
        }

        fn flush(&self) {
            self.saw(String::from("flush()"));
            Default::default()
        }

        fn framebuffer_renderbuffer(
            &self,
            target: u32,
            attachment: u32,
            renderbuffertarget: u32,
            renderbuffer: u32,
        ) {
            self.saw(format!(
                "framebuffer_renderbuffer({:?}, {:?}, {:?}, {:?})",
                target, attachment, renderbuffertarget, renderbuffer
            ));
            Default::default()
        }

        fn framebuffer_texture_2d(
            &self,
            target: u32,
            attachment: u32,
            textarget: u32,
            texture: u32,
            level: i32,
        ) {
            self.saw(format!(
                "framebuffer_texture_2d({:?}, {:?}, {:?}, {:?}, {:?})",
                target, attachment, textarget, texture, level
            ));
            Default::default()
        }

        fn framebuffer_texture_layer(
            &self,
            target: u32,
            attachment: u32,
            texture: u32,
            level: i32,
            layer: i32,
        ) {
            self.saw(format!(
                "framebuffer_texture_layer({:?}, {:?}, {:?}, {:?}, {:?})",
                target, attachment, texture, level, layer
            ));
            Default::default()
        }

        fn front_face(&self, mode: u32) {
            self.saw(format!("front_face({:?})", mode));
            Default::default()
        }

        fn gen_buffers(&self, buffers: &mut [u32]) {
            self.saw(format!("gen_buffers({:?})", buffers));
            Default::default()
        }

        fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
            self.saw(format!("gen_framebuffers({:?})", framebuffers));
            Default::default()
        }

        fn gen_queries(&self, ids: &mut [u32]) {
            self.saw(format!("gen_queries({:?})", ids));
            Default::default()
        }

        fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
            self.saw(format!("gen_renderbuffers({:?})", renderbuffers));
            Default::default()
        }

        fn gen_samplers(&self, samplers: &mut [u32]) {
            self.saw(format!("gen_samplers({:?})", samplers));
            Default::default()
        }

        fn gen_textures(&self, textures: &mut [u32]) {
            self.saw(format!("gen_textures({:?})", textures));
            Default::default()
        }

        fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
            self.saw(format!("gen_vertex_arrays({:?})", arrays));
            Default::default()
        }

        fn generate_mipmap(&self, target: u32) {
            self.saw(format!("generate_mipmap({:?})", target));
            Default::default()
        }

        fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
            self.saw(format!("get_booleanv({:?}, {:?})", pname, data));
            Default::default()
        }

        fn get_error(&self) -> u32 {
            self.saw(String::from("get_error()"));
            Default::default()
        }

        fn get_floatv(&self, pname: u32, data: &mut [f32]) {
            self.saw(format!("get_floatv({:?}, {:?})", pname, data));
            Default::default()
        }

        fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
            self.saw(format!("get_integer64v({:?}, {:?})", pname, data));
            Default::default()
        }

        fn get_integerv(&self, pname: u32, data: &mut [i32]) {
            self.saw(format!("get_integerv({:?}, {:?})", pname, data));
            Default::default()
        }

        fn get_internalformativ(
            &self,
            target: u32,
            internalformat: u32,
            pname: u32,
            params: &mut [i32],
        ) {
            self.saw(format!(
                "get_internalformativ({:?}, {:?}, {:?}, {:?})",
                target, internalformat, pname, params
            ));
            Default::default()
        }

        fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
            self.saw(format!(
                "get_program_info_log({:?}, {:?})",
                program, info_log
            ));
            Default::default()
        }

        fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
            self.saw(format!(
                "get_programiv({:?}, {:?}, {:?})",
                program, pname, params
            ));
            Default::default()
        }

        fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
            self.saw(format!(
                "get_query_objectuiv({:?}, {:?}, {:?})",
                id, pname, params
            ));
            Default::default()
        }

        fn get_shader_info_log(&self, shader: u32, info_log: &mut [u8]) -> i32 {
            self.saw(format!("get_shader_info_log({:?}, {:?})", shader, info_log));
            Default::default()
        }

        fn get_shaderiv(&self, shader: u32, pname: u32, params: &mut [i32]) {
            self.saw(format!(
                "get_shaderiv({:?}, {:?}, {:?})",
                shader, pname, params
            ));
            Default::default()
        }

        fn get_string(&self, name: u32) -> Option<Vec<u8>> {
            self.saw(format!("get_string({:?})", name));
            Default::default()
        }

        fn get_stringi(&self, name: u32, index: u32) -> Option<Vec<u8>> {
            self.saw(format!("get_stringi({:?}, {:?})", name, index));
            Default::default()
        }

        fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
            self.saw(format!("get_synciv({:?}, {:?}, {:?})", sync, pname, values));
            Default::default()
        }

        fn get_uniform_block_index(
            &self,
            program: u32,
            uniform_block_name: &core::ffi::CStr,
        ) -> u32 {
            self.saw(format!(
                "get_uniform_block_index({:?}, {:?})",
                program, uniform_block_name
            ));
            Default::default()
        }

        fn get_uniform_location(&self, program: u32, name: &core::ffi::CStr) -> i32 {
            self.saw(format!("get_uniform_location({:?}, {:?})", program, name));
            Default::default()
        }

        fn get_vertex_attribiv(&self, index: u32, pname: u32, params: &mut [i32]) {
            self.saw(format!(
                "get_vertex_attribiv({:?}, {:?}, {:?})",
                index, pname, params
            ));
            Default::default()
        }

        fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) {
            self.saw(format!(
                "invalidate_framebuffer({:?}, {:?})",
                target, attachments
            ));
            Default::default()
        }

        fn link_program(&self, program: u32) {
            self.saw(format!("link_program({:?})", program));
            Default::default()
        }

        fn pixel_storei(&self, pname: u32, param: i32) {
            self.saw(format!("pixel_storei({:?}, {:?})", pname, param));
            Default::default()
        }

        fn polygon_offset(&self, factor: f32, units: f32) {
            self.saw(format!("polygon_offset({:?}, {:?})", factor, units));
            Default::default()
        }

        fn read_pixels(
            &self,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            format: u32,
            type_: u32,
            pixels: PixelPack<'_>,
        ) {
            self.saw(format!(
                "read_pixels({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                x, y, width, height, format, type_, pixels
            ));
            Default::default()
        }

        fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
            self.saw(format!(
                "renderbuffer_storage({:?}, {:?}, {:?}, {:?})",
                target, internalformat, width, height
            ));
            Default::default()
        }

        fn renderbuffer_storage_multisample(
            &self,
            target: u32,
            samples: i32,
            internalformat: u32,
            width: i32,
            height: i32,
        ) {
            self.saw(format!(
                "renderbuffer_storage_multisample({:?}, {:?}, {:?}, {:?}, {:?})",
                target, samples, internalformat, width, height
            ));
            Default::default()
        }

        fn sampler_parameterf(&self, sampler: u32, pname: u32, param: f32) {
            self.saw(format!(
                "sampler_parameterf({:?}, {:?}, {:?})",
                sampler, pname, param
            ));
            Default::default()
        }

        fn sampler_parameteri(&self, sampler: u32, pname: u32, param: i32) {
            self.saw(format!(
                "sampler_parameteri({:?}, {:?}, {:?})",
                sampler, pname, param
            ));
            Default::default()
        }

        fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
            self.saw(format!(
                "scissor({:?}, {:?}, {:?}, {:?})",
                x, y, width, height
            ));
            Default::default()
        }

        fn shader_source(&self, shader: u32, string: &[&[u8]]) {
            self.saw(format!("shader_source({:?}, {:?})", shader, string));
            Default::default()
        }

        fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
            self.saw(format!("stencil_func({:?}, {:?}, {:?})", func, ref_, mask));
            Default::default()
        }

        fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
            self.saw(format!(
                "stencil_func_separate({:?}, {:?}, {:?}, {:?})",
                face, func, ref_, mask
            ));
            Default::default()
        }

        fn stencil_mask(&self, mask: u32) {
            self.saw(format!("stencil_mask({:?})", mask));
            Default::default()
        }

        fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
            self.saw(format!("stencil_op({:?}, {:?}, {:?})", fail, zfail, zpass));
            Default::default()
        }

        fn stencil_op_separate(&self, face: u32, sfail: u32, dpfail: u32, dppass: u32) {
            self.saw(format!(
                "stencil_op_separate({:?}, {:?}, {:?}, {:?})",
                face, sfail, dpfail, dppass
            ));
            Default::default()
        }

        fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
            self.saw(format!(
                "tex_parameteri({:?}, {:?}, {:?})",
                target, pname, param
            ));
            Default::default()
        }

        fn tex_storage_2d(
            &self,
            target: u32,
            levels: i32,
            internalformat: u32,
            width: i32,
            height: i32,
        ) {
            self.saw(format!(
                "tex_storage_2d({:?}, {:?}, {:?}, {:?}, {:?})",
                target, levels, internalformat, width, height
            ));
            Default::default()
        }

        fn tex_storage_3d(
            &self,
            target: u32,
            levels: i32,
            internalformat: u32,
            width: i32,
            height: i32,
            depth: i32,
        ) {
            self.saw(format!(
                "tex_storage_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, levels, internalformat, width, height, depth
            ));
            Default::default()
        }

        fn tex_sub_image_2d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            width: i32,
            height: i32,
            format: u32,
            type_: u32,
            pixels: PixelUnpack<'_>,
        ) {
            self.saw(format!(
                "tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, width, height, format, type_, pixels
            ));
            Default::default()
        }

        fn tex_sub_image_3d(
            &self,
            target: u32,
            level: i32,
            xoffset: i32,
            yoffset: i32,
            zoffset: i32,
            width: i32,
            height: i32,
            depth: i32,
            format: u32,
            type_: u32,
            pixels: PixelUnpack<'_>,
        ) {
            self.saw(format!("tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})", target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, pixels));
            Default::default()
        }

        fn transform_feedback_varyings(
            &self,
            program: u32,
            varyings: &[&core::ffi::CStr],
            buffer_mode: u32,
        ) {
            self.saw(format!(
                "transform_feedback_varyings({:?}, {:?}, {:?})",
                program, varyings, buffer_mode
            ));
            Default::default()
        }

        fn uniform1f(&self, location: i32, v0: f32) {
            self.saw(format!("uniform1f({:?}, {:?})", location, v0));
            Default::default()
        }

        fn uniform1fv(&self, location: i32, value: &[f32]) {
            self.saw(format!("uniform1fv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform1i(&self, location: i32, v0: i32) {
            self.saw(format!("uniform1i({:?}, {:?})", location, v0));
            Default::default()
        }

        fn uniform1iv(&self, location: i32, value: &[i32]) {
            self.saw(format!("uniform1iv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform1ui(&self, location: i32, v0: u32) {
            self.saw(format!("uniform1ui({:?}, {:?})", location, v0));
            Default::default()
        }

        fn uniform1uiv(&self, location: i32, value: &[u32]) {
            self.saw(format!("uniform1uiv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform2f(&self, location: i32, v0: f32, v1: f32) {
            self.saw(format!("uniform2f({:?}, {:?}, {:?})", location, v0, v1));
            Default::default()
        }

        fn uniform2fv(&self, location: i32, value: &[f32]) {
            self.saw(format!("uniform2fv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform2iv(&self, location: i32, value: &[i32]) {
            self.saw(format!("uniform2iv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform2uiv(&self, location: i32, value: &[u32]) {
            self.saw(format!("uniform2uiv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform3fv(&self, location: i32, value: &[f32]) {
            self.saw(format!("uniform3fv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform3i(&self, location: i32, v0: i32, v1: i32, v2: i32) {
            self.saw(format!(
                "uniform3i({:?}, {:?}, {:?}, {:?})",
                location, v0, v1, v2
            ));
            Default::default()
        }

        fn uniform3iv(&self, location: i32, value: &[i32]) {
            self.saw(format!("uniform3iv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform3uiv(&self, location: i32, value: &[u32]) {
            self.saw(format!("uniform3uiv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform4fv(&self, location: i32, value: &[f32]) {
            self.saw(format!("uniform4fv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform4iv(&self, location: i32, value: &[i32]) {
            self.saw(format!("uniform4iv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform4uiv(&self, location: i32, value: &[u32]) {
            self.saw(format!("uniform4uiv({:?}, {:?})", location, value));
            Default::default()
        }

        fn uniform_block_binding(
            &self,
            program: u32,
            uniform_block_index: u32,
            uniform_block_binding: u32,
        ) {
            self.saw(format!(
                "uniform_block_binding({:?}, {:?}, {:?})",
                program, uniform_block_index, uniform_block_binding
            ));
            Default::default()
        }

        fn uniform_matrix2fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix2fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix2x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix2x3fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix2x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix2x4fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix3fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix3fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix3x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix3x2fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix3x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix3x4fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix4fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix4fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix4x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix4x2fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn uniform_matrix4x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
            self.saw(format!(
                "uniform_matrix4x3fv({:?}, {:?}, {:?})",
                location, transpose, value
            ));
            Default::default()
        }

        fn use_program(&self, program: u32) {
            self.saw(format!("use_program({:?})", program));
            Default::default()
        }

        fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
            self.saw(format!("vertex_attrib_divisor({:?}, {:?})", index, divisor));
            Default::default()
        }

        fn vertex_attrib_i_pointer(
            &self,
            index: u32,
            size: i32,
            type_: u32,
            stride: i32,
            pointer: u64,
        ) {
            self.saw(format!(
                "vertex_attrib_i_pointer({:?}, {:?}, {:?}, {:?}, {:?})",
                index, size, type_, stride, pointer
            ));
            Default::default()
        }

        fn vertex_attrib_pointer(
            &self,
            index: u32,
            size: i32,
            type_: u32,
            normalized: bool,
            stride: i32,
            pointer: u64,
        ) {
            self.saw(format!(
                "vertex_attrib_pointer({:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                index, size, type_, normalized, stride, pointer
            ));
            Default::default()
        }

        fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
            self.saw(format!(
                "viewport({:?}, {:?}, {:?}, {:?})",
                x, y, width, height
            ));
            Default::default()
        }

        fn blend_equation_separatei_oes(
            &self,
            buf: u32,
            mode_rgb: u32,
            mode_alpha: u32,
        ) -> Option<()> {
            self.saw(format!(
                "blend_equation_separatei_oes({:?}, {:?}, {:?})",
                buf, mode_rgb, mode_alpha
            ));
            Default::default()
        }

        fn blend_func_separatei_oes(
            &self,
            buf: u32,
            src_rgb: u32,
            dst_rgb: u32,
            src_alpha: u32,
            dst_alpha: u32,
        ) -> Option<()> {
            self.saw(format!(
                "blend_func_separatei_oes({:?}, {:?}, {:?}, {:?}, {:?})",
                buf, src_rgb, dst_rgb, src_alpha, dst_alpha
            ));
            Default::default()
        }

        fn clip_control_ext(&self, origin: u32, depth: u32) -> Option<()> {
            self.saw(format!("clip_control_ext({:?}, {:?})", origin, depth));
            Default::default()
        }

        fn color_maski_oes(&self, index: u32, r: bool, g: bool, b: bool, a: bool) -> Option<()> {
            self.saw(format!(
                "color_maski_oes({:?}, {:?}, {:?}, {:?}, {:?})",
                index, r, g, b, a
            ));
            Default::default()
        }

        fn disablei_oes(&self, target: u32, index: u32) -> Option<()> {
            self.saw(format!("disablei_oes({:?}, {:?})", target, index));
            Default::default()
        }

        fn enablei_oes(&self, target: u32, index: u32) -> Option<()> {
            self.saw(format!("enablei_oes({:?}, {:?})", target, index));
            Default::default()
        }

        fn get_query_objectui64v_ext(&self, id: u32, pname: u32, params: &mut [u64]) -> Option<()> {
            self.saw(format!(
                "get_query_objectui64v_ext({:?}, {:?}, {:?})",
                id, pname, params
            ));
            Default::default()
        }

        fn get_queryiv_ext(&self, target: u32, pname: u32, params: &mut [i32]) -> Option<()> {
            self.saw(format!(
                "get_queryiv_ext({:?}, {:?}, {:?})",
                target, pname, params
            ));
            Default::default()
        }

        fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
            self.saw(format!("polygon_mode_angle({:?}, {:?})", face, mode));
            Default::default()
        }

        fn polygon_offset_clamp_ext(&self, factor: f32, units: f32, clamp: f32) -> Option<()> {
            self.saw(format!(
                "polygon_offset_clamp_ext({:?}, {:?}, {:?})",
                factor, units, clamp
            ));
            Default::default()
        }

        fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
            self.saw(format!("provoking_vertex_angle({:?})", provoke_mode));
            Default::default()
        }

        fn query_counter_ext(&self, id: u32, target: u32) -> Option<()> {
            self.saw(format!("query_counter_ext({:?}, {:?})", id, target));
            Default::default()
        }

        fn map_buffer_range_read(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {
            self.saw(format!(
                "map_buffer_range_read({:?}, {:?}, {:?})",
                target, offset, data
            ));
            Default::default()
        }
    }

    fn recorded() -> Recorded<Probe> {
        let r = Recorded::new(Probe::default());
        *r.log.borrow_mut() = Some(Vec::new());
        r
    }

    #[test]
    fn each_call_passes_and_notes_the_arguments_it_was_given() {
        {
            let recording = recorded();
            let texture = 256u32;
            let passed = format!("active_texture({:?})", texture);
            let noted = format!("active_texture({})", [format!("{texture:?}")].join(", "));
            recording.active_texture(texture);
            assert_eq!(recording.inner.seen.take(), [passed], "active_texture");
            assert_eq!(recording.log.take(), Some(vec![noted]), "active_texture");
        }
        {
            let recording = recorded();
            let program = 256u32;
            let shader = 258u32;
            let passed = format!("attach_shader({:?}, {:?})", program, shader);
            let noted = format!(
                "attach_shader({})",
                [format!("{program:?}"), format!("{shader:?}")].join(", ")
            );
            recording.attach_shader(program, shader);
            assert_eq!(recording.inner.seen.take(), [passed], "attach_shader");
            assert_eq!(recording.log.take(), Some(vec![noted]), "attach_shader");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let id = 258u32;
            let passed = format!("begin_query({:?}, {:?})", target, id);
            let noted = format!(
                "begin_query({})",
                [format!("{target:?}"), format!("{id:?}")].join(", ")
            );
            recording.begin_query(target, id);
            assert_eq!(recording.inner.seen.take(), [passed], "begin_query");
            assert_eq!(recording.log.take(), Some(vec![noted]), "begin_query");
        }
        {
            let recording = recorded();
            let primitive_mode = 256u32;
            let passed = format!("begin_transform_feedback({:?})", primitive_mode);
            let noted = format!(
                "begin_transform_feedback({})",
                [format!("{primitive_mode:?}")].join(", ")
            );
            recording.begin_transform_feedback(primitive_mode);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "begin_transform_feedback"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "begin_transform_feedback"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let buffer = 258u32;
            let passed = format!("bind_buffer({:?}, {:?})", target, buffer);
            let noted = format!(
                "bind_buffer({})",
                [format!("{target:?}"), format!("{buffer:?}")].join(", ")
            );
            recording.bind_buffer(target, buffer);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_buffer");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_buffer");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let index = 258u32;
            let buffer = 260u32;
            let passed = format!("bind_buffer_base({:?}, {:?}, {:?})", target, index, buffer);
            let noted = format!(
                "bind_buffer_base({})",
                [
                    format!("{target:?}"),
                    format!("{index:?}"),
                    format!("{buffer:?}")
                ]
                .join(", ")
            );
            recording.bind_buffer_base(target, index, buffer);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_buffer_base");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_buffer_base");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let index = 258u32;
            let buffer = 260u32;
            let offset = 262i64;
            let size = 264i64;
            let passed = format!(
                "bind_buffer_range({:?}, {:?}, {:?}, {:?}, {:?})",
                target, index, buffer, offset, size
            );
            let noted = format!(
                "bind_buffer_range({})",
                [
                    format!("{target:?}"),
                    format!("{index:?}"),
                    format!("{buffer:?}"),
                    format!("{offset:?}"),
                    format!("{size:?}")
                ]
                .join(", ")
            );
            recording.bind_buffer_range(target, index, buffer, offset, size);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_buffer_range");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_buffer_range");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let framebuffer = 258u32;
            let passed = format!("bind_framebuffer({:?}, {:?})", target, framebuffer);
            let noted = format!(
                "bind_framebuffer({})",
                [format!("{target:?}"), format!("{framebuffer:?}")].join(", ")
            );
            recording.bind_framebuffer(target, framebuffer);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_framebuffer");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_framebuffer");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let renderbuffer = 258u32;
            let passed = format!("bind_renderbuffer({:?}, {:?})", target, renderbuffer);
            let noted = format!(
                "bind_renderbuffer({})",
                [format!("{target:?}"), format!("{renderbuffer:?}")].join(", ")
            );
            recording.bind_renderbuffer(target, renderbuffer);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_renderbuffer");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_renderbuffer");
        }
        {
            let recording = recorded();
            let unit = 256u32;
            let sampler = 258u32;
            let passed = format!("bind_sampler({:?}, {:?})", unit, sampler);
            let noted = format!(
                "bind_sampler({})",
                [format!("{unit:?}"), format!("{sampler:?}")].join(", ")
            );
            recording.bind_sampler(unit, sampler);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_sampler");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_sampler");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let texture = 258u32;
            let passed = format!("bind_texture({:?}, {:?})", target, texture);
            let noted = format!(
                "bind_texture({})",
                [format!("{target:?}"), format!("{texture:?}")].join(", ")
            );
            recording.bind_texture(target, texture);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_texture");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_texture");
        }
        {
            let recording = recorded();
            let array = 256u32;
            let passed = format!("bind_vertex_array({:?})", array);
            let noted = format!("bind_vertex_array({})", [format!("{array:?}")].join(", "));
            recording.bind_vertex_array(array);
            assert_eq!(recording.inner.seen.take(), [passed], "bind_vertex_array");
            assert_eq!(recording.log.take(), Some(vec![noted]), "bind_vertex_array");
        }
        {
            let recording = recorded();
            let red = 0.5f32;
            let green = 1.5f32;
            let blue = 2.5f32;
            let alpha = 3.5f32;
            let passed = format!(
                "blend_color({:?}, {:?}, {:?}, {:?})",
                red, green, blue, alpha
            );
            let noted = format!(
                "blend_color({})",
                [
                    format!("{red:?}"),
                    format!("{green:?}"),
                    format!("{blue:?}"),
                    format!("{alpha:?}")
                ]
                .join(", ")
            );
            recording.blend_color(red, green, blue, alpha);
            assert_eq!(recording.inner.seen.take(), [passed], "blend_color");
            assert_eq!(recording.log.take(), Some(vec![noted]), "blend_color");
        }
        {
            let recording = recorded();
            let mode_rgb = 256u32;
            let mode_alpha = 258u32;
            let passed = format!("blend_equation_separate({:?}, {:?})", mode_rgb, mode_alpha);
            let noted = format!(
                "blend_equation_separate({})",
                [format!("{mode_rgb:?}"), format!("{mode_alpha:?}")].join(", ")
            );
            recording.blend_equation_separate(mode_rgb, mode_alpha);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "blend_equation_separate"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "blend_equation_separate"
            );
        }
        {
            let recording = recorded();
            let sfactor_rgb = 256u32;
            let dfactor_rgb = 258u32;
            let sfactor_alpha = 260u32;
            let dfactor_alpha = 262u32;
            let passed = format!(
                "blend_func_separate({:?}, {:?}, {:?}, {:?})",
                sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha
            );
            let noted = format!(
                "blend_func_separate({})",
                [
                    format!("{sfactor_rgb:?}"),
                    format!("{dfactor_rgb:?}"),
                    format!("{sfactor_alpha:?}"),
                    format!("{dfactor_alpha:?}")
                ]
                .join(", ")
            );
            recording.blend_func_separate(sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha);
            assert_eq!(recording.inner.seen.take(), [passed], "blend_func_separate");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "blend_func_separate"
            );
        }
        {
            let recording = recorded();
            let src_x0 = 256i32;
            let src_y0 = 258i32;
            let src_x1 = 260i32;
            let src_y1 = 262i32;
            let dst_x0 = 264i32;
            let dst_y0 = 266i32;
            let dst_x1 = 268i32;
            let dst_y1 = 270i32;
            let mask = 272u32;
            let filter = 274u32;
            let passed = format!(
                "blit_framebuffer({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter
            );
            let noted = format!(
                "blit_framebuffer({})",
                [
                    format!("{src_x0:?}"),
                    format!("{src_y0:?}"),
                    format!("{src_x1:?}"),
                    format!("{src_y1:?}"),
                    format!("{dst_x0:?}"),
                    format!("{dst_y0:?}"),
                    format!("{dst_x1:?}"),
                    format!("{dst_y1:?}"),
                    format!("{mask:?}"),
                    format!("{filter:?}")
                ]
                .join(", ")
            );
            recording.blit_framebuffer(
                src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter,
            );
            assert_eq!(recording.inner.seen.take(), [passed], "blit_framebuffer");
            assert_eq!(recording.log.take(), Some(vec![noted]), "blit_framebuffer");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let size = 258i64;
            let data = Some(&[4u8, 6][..]);
            let usage = 262u32;
            let passed = format!(
                "buffer_data({:?}, {:?}, {:?}, {:?})",
                target, size, data, usage
            );
            let noted = format!(
                "buffer_data({})",
                [
                    format!("{target:?}"),
                    format!("{size:?}"),
                    format!("{usage:?}")
                ]
                .join(", ")
            );
            recording.buffer_data(target, size, data, usage);
            assert_eq!(recording.inner.seen.take(), [passed], "buffer_data");
            assert_eq!(recording.log.take(), Some(vec![noted]), "buffer_data");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let offset = 258i64;
            let data = &[4u8, 6, 8];
            let passed = format!("buffer_sub_data({:?}, {:?}, {:?})", target, offset, data);
            let noted = format!(
                "buffer_sub_data({})",
                [format!("{target:?}"), format!("{offset:?}")].join(", ")
            );
            recording.buffer_sub_data(target, offset, data);
            assert_eq!(recording.inner.seen.take(), [passed], "buffer_sub_data");
            assert_eq!(recording.log.take(), Some(vec![noted]), "buffer_sub_data");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let passed = format!("check_framebuffer_status({:?})", target);
            let noted = format!(
                "check_framebuffer_status({})",
                [format!("{target:?}")].join(", ")
            );
            let _ = recording.check_framebuffer_status(target);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "check_framebuffer_status"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "check_framebuffer_status"
            );
        }
        {
            let recording = recorded();
            let buffer = 256u32;
            let drawbuffer = 258i32;
            let depth = 2.5f32;
            let stencil = 262i32;
            let passed = format!(
                "clear_bufferfi({:?}, {:?}, {:?}, {:?})",
                buffer, drawbuffer, depth, stencil
            );
            let noted = format!(
                "clear_bufferfi({})",
                [
                    format!("{buffer:?}"),
                    format!("{drawbuffer:?}"),
                    format!("{depth:?}"),
                    format!("{stencil:?}")
                ]
                .join(", ")
            );
            recording.clear_bufferfi(buffer, drawbuffer, depth, stencil);
            assert_eq!(recording.inner.seen.take(), [passed], "clear_bufferfi");
            assert_eq!(recording.log.take(), Some(vec![noted]), "clear_bufferfi");
        }
        {
            let recording = recorded();
            let buffer = 256u32;
            let drawbuffer = 258i32;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "clear_bufferfv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            );
            let noted = format!(
                "clear_bufferfv({})",
                [format!("{buffer:?}"), format!("{drawbuffer:?}")].join(", ")
            );
            recording.clear_bufferfv(buffer, drawbuffer, value);
            assert_eq!(recording.inner.seen.take(), [passed], "clear_bufferfv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "clear_bufferfv");
        }
        {
            let recording = recorded();
            let buffer = 256u32;
            let drawbuffer = 258i32;
            let value = &[260i32, 262];
            let passed = format!(
                "clear_bufferiv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            );
            let noted = format!(
                "clear_bufferiv({})",
                [format!("{buffer:?}"), format!("{drawbuffer:?}")].join(", ")
            );
            recording.clear_bufferiv(buffer, drawbuffer, value);
            assert_eq!(recording.inner.seen.take(), [passed], "clear_bufferiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "clear_bufferiv");
        }
        {
            let recording = recorded();
            let buffer = 256u32;
            let drawbuffer = 258i32;
            let value = &[260u32, 262];
            let passed = format!(
                "clear_bufferuiv({:?}, {:?}, {:?})",
                buffer, drawbuffer, value
            );
            let noted = format!(
                "clear_bufferuiv({})",
                [format!("{buffer:?}"), format!("{drawbuffer:?}")].join(", ")
            );
            recording.clear_bufferuiv(buffer, drawbuffer, value);
            assert_eq!(recording.inner.seen.take(), [passed], "clear_bufferuiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "clear_bufferuiv");
        }
        {
            let recording = recorded();
            let sync = &256u32;
            let flags = 258u32;
            let timeout = 260u64;
            let passed = format!("client_wait_sync({:?}, {:?}, {:?})", sync, flags, timeout);
            let noted = format!(
                "client_wait_sync({})",
                [format!("{flags:?}"), format!("{timeout:?}")].join(", ")
            );
            let _ = recording.client_wait_sync(sync, flags, timeout);
            assert_eq!(recording.inner.seen.take(), [passed], "client_wait_sync");
            assert_eq!(recording.log.take(), Some(vec![noted]), "client_wait_sync");
        }
        {
            let recording = recorded();
            let red = true;
            let green = false;
            let blue = true;
            let alpha = false;
            let passed = format!(
                "color_mask({:?}, {:?}, {:?}, {:?})",
                red, green, blue, alpha
            );
            let noted = format!(
                "color_mask({})",
                [
                    format!("{red:?}"),
                    format!("{green:?}"),
                    format!("{blue:?}"),
                    format!("{alpha:?}")
                ]
                .join(", ")
            );
            recording.color_mask(red, green, blue, alpha);
            assert_eq!(recording.inner.seen.take(), [passed], "color_mask");
            assert_eq!(recording.log.take(), Some(vec![noted]), "color_mask");
        }
        {
            let recording = recorded();
            let shader = 256u32;
            let passed = format!("compile_shader({:?})", shader);
            let noted = format!("compile_shader({})", [format!("{shader:?}")].join(", "));
            recording.compile_shader(shader);
            assert_eq!(recording.inner.seen.take(), [passed], "compile_shader");
            assert_eq!(recording.log.take(), Some(vec![noted]), "compile_shader");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let width = 264i32;
            let height = 266i32;
            let format = 268u32;
            let data = CompressedPixelUnpack::Offset {
                offset: 270,
                size: 272,
            };
            let passed = format!(
                "compressed_tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, width, height, format, data
            );
            let noted = format!(
                "compressed_tex_sub_image_2d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{format:?}")
                ]
                .join(", ")
            );
            recording.compressed_tex_sub_image_2d(
                target, level, xoffset, yoffset, width, height, format, data,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "compressed_tex_sub_image_2d"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "compressed_tex_sub_image_2d"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let zoffset = 264i32;
            let width = 266i32;
            let height = 268i32;
            let depth = 270i32;
            let format = 272u32;
            let data = CompressedPixelUnpack::Offset {
                offset: 274,
                size: 276,
            };
            let passed = format!(
                "compressed_tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, zoffset, width, height, depth, format, data
            );
            let noted = format!(
                "compressed_tex_sub_image_3d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{zoffset:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{depth:?}"),
                    format!("{format:?}")
                ]
                .join(", ")
            );
            recording.compressed_tex_sub_image_3d(
                target, level, xoffset, yoffset, zoffset, width, height, depth, format, data,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "compressed_tex_sub_image_3d"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "compressed_tex_sub_image_3d"
            );
        }
        {
            let recording = recorded();
            let read_target = 256u32;
            let write_target = 258u32;
            let read_offset = 260i64;
            let write_offset = 262i64;
            let size = 264i64;
            let passed = format!(
                "copy_buffer_sub_data({:?}, {:?}, {:?}, {:?}, {:?})",
                read_target, write_target, read_offset, write_offset, size
            );
            let noted = format!(
                "copy_buffer_sub_data({})",
                [
                    format!("{read_target:?}"),
                    format!("{write_target:?}"),
                    format!("{read_offset:?}"),
                    format!("{write_offset:?}"),
                    format!("{size:?}")
                ]
                .join(", ")
            );
            recording.copy_buffer_sub_data(
                read_target,
                write_target,
                read_offset,
                write_offset,
                size,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "copy_buffer_sub_data"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "copy_buffer_sub_data"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let x = 264i32;
            let y = 266i32;
            let width = 268i32;
            let height = 270i32;
            let passed = format!(
                "copy_tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, x, y, width, height
            );
            let noted = format!(
                "copy_tex_sub_image_2d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{x:?}"),
                    format!("{y:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.copy_tex_sub_image_2d(target, level, xoffset, yoffset, x, y, width, height);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "copy_tex_sub_image_2d"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "copy_tex_sub_image_2d"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let zoffset = 264i32;
            let x = 266i32;
            let y = 268i32;
            let width = 270i32;
            let height = 272i32;
            let passed = format!(
                "copy_tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, zoffset, x, y, width, height
            );
            let noted = format!(
                "copy_tex_sub_image_3d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{zoffset:?}"),
                    format!("{x:?}"),
                    format!("{y:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.copy_tex_sub_image_3d(
                target, level, xoffset, yoffset, zoffset, x, y, width, height,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "copy_tex_sub_image_3d"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "copy_tex_sub_image_3d"
            );
        }
        {
            let recording = recorded();
            let passed = String::from("create_program()");
            let noted = format!("create_program({})", Vec::<String>::new().join(", "));
            let _ = recording.create_program();
            assert_eq!(recording.inner.seen.take(), [passed], "create_program");
            assert_eq!(recording.log.take(), Some(vec![noted]), "create_program");
        }
        {
            let recording = recorded();
            let type_ = 256u32;
            let passed = format!("create_shader({:?})", type_);
            let noted = format!("create_shader({})", [format!("{type_:?}")].join(", "));
            let _ = recording.create_shader(type_);
            assert_eq!(recording.inner.seen.take(), [passed], "create_shader");
            assert_eq!(recording.log.take(), Some(vec![noted]), "create_shader");
        }
        {
            let recording = recorded();
            let mode = 256u32;
            let passed = format!("cull_face({:?})", mode);
            let noted = format!("cull_face({})", [format!("{mode:?}")].join(", "));
            recording.cull_face(mode);
            assert_eq!(recording.inner.seen.take(), [passed], "cull_face");
            assert_eq!(recording.log.take(), Some(vec![noted]), "cull_face");
        }
        {
            let recording = recorded();
            let buffers = &[256u32, 258];
            let passed = format!("delete_buffers({:?})", buffers);
            let noted = format!("delete_buffers({})", Vec::<String>::new().join(", "));
            recording.given("buffers", buffers);
            recording.delete_buffers(buffers);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_buffers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_buffers");
        }
        {
            let recording = recorded();
            let framebuffers = &[256u32, 258];
            let passed = format!("delete_framebuffers({:?})", framebuffers);
            let noted = format!("delete_framebuffers({})", Vec::<String>::new().join(", "));
            recording.given("framebuffers", framebuffers);
            recording.delete_framebuffers(framebuffers);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_framebuffers");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "delete_framebuffers"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let passed = format!("delete_program({:?})", program);
            let noted = format!("delete_program({})", [format!("{program:?}")].join(", "));
            recording.given("programs", &[program]);
            recording.delete_program(program);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_program");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_program");
        }
        {
            let recording = recorded();
            let ids = &[256u32, 258];
            let passed = format!("delete_queries({:?})", ids);
            let noted = format!("delete_queries({})", Vec::<String>::new().join(", "));
            recording.given("queries", ids);
            recording.delete_queries(ids);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_queries");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_queries");
        }
        {
            let recording = recorded();
            let renderbuffers = &[256u32, 258];
            let passed = format!("delete_renderbuffers({:?})", renderbuffers);
            let noted = format!("delete_renderbuffers({})", Vec::<String>::new().join(", "));
            recording.given("renderbuffers", renderbuffers);
            recording.delete_renderbuffers(renderbuffers);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "delete_renderbuffers"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "delete_renderbuffers"
            );
        }
        {
            let recording = recorded();
            let samplers = &[256u32, 258];
            let passed = format!("delete_samplers({:?})", samplers);
            let noted = format!("delete_samplers({})", Vec::<String>::new().join(", "));
            recording.given("samplers", samplers);
            recording.delete_samplers(samplers);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_samplers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_samplers");
        }
        {
            let recording = recorded();
            let shader = 256u32;
            let passed = format!("delete_shader({:?})", shader);
            let noted = format!("delete_shader({})", [format!("{shader:?}")].join(", "));
            recording.given("shaders", &[shader]);
            recording.delete_shader(shader);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_shader");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_shader");
        }
        {
            let recording = recorded();
            let sync = &256u32;
            let passed = format!("delete_sync({:?})", sync);
            let noted = format!("delete_sync({})", Vec::<String>::new().join(", "));
            recording.delete_sync(sync);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_sync");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_sync");
        }
        {
            let recording = recorded();
            let textures = &[256u32, 258];
            let passed = format!("delete_textures({:?})", textures);
            let noted = format!("delete_textures({})", Vec::<String>::new().join(", "));
            recording.given("textures", textures);
            recording.delete_textures(textures);
            assert_eq!(recording.inner.seen.take(), [passed], "delete_textures");
            assert_eq!(recording.log.take(), Some(vec![noted]), "delete_textures");
        }
        {
            let recording = recorded();
            let arrays = &[256u32, 258];
            let passed = format!("delete_vertex_arrays({:?})", arrays);
            let noted = format!("delete_vertex_arrays({})", Vec::<String>::new().join(", "));
            recording.given("vertex_arrays", arrays);
            recording.delete_vertex_arrays(arrays);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "delete_vertex_arrays"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "delete_vertex_arrays"
            );
        }
        {
            let recording = recorded();
            let func = 256u32;
            let passed = format!("depth_func({:?})", func);
            let noted = format!("depth_func({})", [format!("{func:?}")].join(", "));
            recording.depth_func(func);
            assert_eq!(recording.inner.seen.take(), [passed], "depth_func");
            assert_eq!(recording.log.take(), Some(vec![noted]), "depth_func");
        }
        {
            let recording = recorded();
            let flag = true;
            let passed = format!("depth_mask({:?})", flag);
            let noted = format!("depth_mask({})", [format!("{flag:?}")].join(", "));
            recording.depth_mask(flag);
            assert_eq!(recording.inner.seen.take(), [passed], "depth_mask");
            assert_eq!(recording.log.take(), Some(vec![noted]), "depth_mask");
        }
        {
            let recording = recorded();
            let n = 0.5f32;
            let f = 1.5f32;
            let passed = format!("depth_rangef({:?}, {:?})", n, f);
            let noted = format!(
                "depth_rangef({})",
                [format!("{n:?}"), format!("{f:?}")].join(", ")
            );
            recording.depth_rangef(n, f);
            assert_eq!(recording.inner.seen.take(), [passed], "depth_rangef");
            assert_eq!(recording.log.take(), Some(vec![noted]), "depth_rangef");
        }
        {
            let recording = recorded();
            let program = 256u32;
            let shader = 258u32;
            let passed = format!("detach_shader({:?}, {:?})", program, shader);
            let noted = format!(
                "detach_shader({})",
                [format!("{program:?}"), format!("{shader:?}")].join(", ")
            );
            recording.detach_shader(program, shader);
            assert_eq!(recording.inner.seen.take(), [passed], "detach_shader");
            assert_eq!(recording.log.take(), Some(vec![noted]), "detach_shader");
        }
        {
            let recording = recorded();
            let cap = 256u32;
            let passed = format!("disable({:?})", cap);
            let noted = format!("disable({})", [format!("{cap:?}")].join(", "));
            recording.disable(cap);
            assert_eq!(recording.inner.seen.take(), [passed], "disable");
            assert_eq!(recording.log.take(), Some(vec![noted]), "disable");
        }
        {
            let recording = recorded();
            let index = 256u32;
            let passed = format!("disable_vertex_attrib_array({:?})", index);
            let noted = format!(
                "disable_vertex_attrib_array({})",
                [format!("{index:?}")].join(", ")
            );
            recording.disable_vertex_attrib_array(index);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "disable_vertex_attrib_array"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "disable_vertex_attrib_array"
            );
        }
        {
            let recording = recorded();
            let mode = 256u32;
            let first = 258i32;
            let count = 260i32;
            let passed = format!("draw_arrays({:?}, {:?}, {:?})", mode, first, count);
            let noted = format!(
                "draw_arrays({})",
                [
                    format!("{mode:?}"),
                    format!("{first:?}"),
                    format!("{count:?}")
                ]
                .join(", ")
            );
            recording.draw_arrays(mode, first, count);
            assert_eq!(recording.inner.seen.take(), [passed], "draw_arrays");
            assert_eq!(recording.log.take(), Some(vec![noted]), "draw_arrays");
        }
        {
            let recording = recorded();
            let mode = 256u32;
            let first = 258i32;
            let count = 260i32;
            let instancecount = 262i32;
            let passed = format!(
                "draw_arrays_instanced({:?}, {:?}, {:?}, {:?})",
                mode, first, count, instancecount
            );
            let noted = format!(
                "draw_arrays_instanced({})",
                [
                    format!("{mode:?}"),
                    format!("{first:?}"),
                    format!("{count:?}"),
                    format!("{instancecount:?}")
                ]
                .join(", ")
            );
            recording.draw_arrays_instanced(mode, first, count, instancecount);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "draw_arrays_instanced"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "draw_arrays_instanced"
            );
        }
        {
            let recording = recorded();
            let bufs = &[256u32, 258];
            let passed = format!("draw_buffers({:?})", bufs);
            let noted = format!("draw_buffers({})", Vec::<String>::new().join(", "));
            recording.draw_buffers(bufs);
            assert_eq!(recording.inner.seen.take(), [passed], "draw_buffers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "draw_buffers");
        }
        {
            let recording = recorded();
            let mode = 256u32;
            let count = 258i32;
            let type_ = 260u32;
            let indices = 262u64;
            let instancecount = 264i32;
            let passed = format!(
                "draw_elements_instanced({:?}, {:?}, {:?}, {:?}, {:?})",
                mode, count, type_, indices, instancecount
            );
            let noted = format!(
                "draw_elements_instanced({})",
                [
                    format!("{mode:?}"),
                    format!("{count:?}"),
                    format!("{type_:?}"),
                    format!("{indices:?}"),
                    format!("{instancecount:?}")
                ]
                .join(", ")
            );
            recording.draw_elements_instanced(mode, count, type_, indices, instancecount);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "draw_elements_instanced"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "draw_elements_instanced"
            );
        }
        {
            let recording = recorded();
            let cap = 256u32;
            let passed = format!("enable({:?})", cap);
            let noted = format!("enable({})", [format!("{cap:?}")].join(", "));
            recording.enable(cap);
            assert_eq!(recording.inner.seen.take(), [passed], "enable");
            assert_eq!(recording.log.take(), Some(vec![noted]), "enable");
        }
        {
            let recording = recorded();
            let index = 256u32;
            let passed = format!("enable_vertex_attrib_array({:?})", index);
            let noted = format!(
                "enable_vertex_attrib_array({})",
                [format!("{index:?}")].join(", ")
            );
            recording.enable_vertex_attrib_array(index);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "enable_vertex_attrib_array"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "enable_vertex_attrib_array"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let passed = format!("end_query({:?})", target);
            let noted = format!("end_query({})", [format!("{target:?}")].join(", "));
            recording.end_query(target);
            assert_eq!(recording.inner.seen.take(), [passed], "end_query");
            assert_eq!(recording.log.take(), Some(vec![noted]), "end_query");
        }
        {
            let recording = recorded();
            let passed = String::from("end_transform_feedback()");
            let noted = format!(
                "end_transform_feedback({})",
                Vec::<String>::new().join(", ")
            );
            recording.end_transform_feedback();
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "end_transform_feedback"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "end_transform_feedback"
            );
        }
        {
            let recording = recorded();
            let condition = 256u32;
            let flags = 258u32;
            let passed = format!("fence_sync({:?}, {:?})", condition, flags);
            let noted = format!(
                "fence_sync({})",
                [format!("{condition:?}"), format!("{flags:?}")].join(", ")
            );
            let _ = recording.fence_sync(condition, flags);
            assert_eq!(recording.inner.seen.take(), [passed], "fence_sync");
            assert_eq!(recording.log.take(), Some(vec![noted]), "fence_sync");
        }
        {
            let recording = recorded();
            let passed = String::from("finish()");
            let noted = format!("finish({})", Vec::<String>::new().join(", "));
            recording.finish();
            assert_eq!(recording.inner.seen.take(), [passed], "finish");
            assert_eq!(recording.log.take(), Some(vec![noted]), "finish");
        }
        {
            let recording = recorded();
            let passed = String::from("flush()");
            let noted = format!("flush({})", Vec::<String>::new().join(", "));
            recording.flush();
            assert_eq!(recording.inner.seen.take(), [passed], "flush");
            assert_eq!(recording.log.take(), Some(vec![noted]), "flush");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let attachment = 258u32;
            let renderbuffertarget = 260u32;
            let renderbuffer = 262u32;
            let passed = format!(
                "framebuffer_renderbuffer({:?}, {:?}, {:?}, {:?})",
                target, attachment, renderbuffertarget, renderbuffer
            );
            let noted = format!(
                "framebuffer_renderbuffer({})",
                [
                    format!("{target:?}"),
                    format!("{attachment:?}"),
                    format!("{renderbuffertarget:?}"),
                    format!("{renderbuffer:?}")
                ]
                .join(", ")
            );
            recording.framebuffer_renderbuffer(
                target,
                attachment,
                renderbuffertarget,
                renderbuffer,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "framebuffer_renderbuffer"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "framebuffer_renderbuffer"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let attachment = 258u32;
            let textarget = 260u32;
            let texture = 262u32;
            let level = 264i32;
            let passed = format!(
                "framebuffer_texture_2d({:?}, {:?}, {:?}, {:?}, {:?})",
                target, attachment, textarget, texture, level
            );
            let noted = format!(
                "framebuffer_texture_2d({})",
                [
                    format!("{target:?}"),
                    format!("{attachment:?}"),
                    format!("{textarget:?}"),
                    format!("{texture:?}"),
                    format!("{level:?}")
                ]
                .join(", ")
            );
            recording.framebuffer_texture_2d(target, attachment, textarget, texture, level);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "framebuffer_texture_2d"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "framebuffer_texture_2d"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let attachment = 258u32;
            let texture = 260u32;
            let level = 262i32;
            let layer = 264i32;
            let passed = format!(
                "framebuffer_texture_layer({:?}, {:?}, {:?}, {:?}, {:?})",
                target, attachment, texture, level, layer
            );
            let noted = format!(
                "framebuffer_texture_layer({})",
                [
                    format!("{target:?}"),
                    format!("{attachment:?}"),
                    format!("{texture:?}"),
                    format!("{level:?}"),
                    format!("{layer:?}")
                ]
                .join(", ")
            );
            recording.framebuffer_texture_layer(target, attachment, texture, level, layer);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "framebuffer_texture_layer"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "framebuffer_texture_layer"
            );
        }
        {
            let recording = recorded();
            let mode = 256u32;
            let passed = format!("front_face({:?})", mode);
            let noted = format!("front_face({})", [format!("{mode:?}")].join(", "));
            recording.front_face(mode);
            assert_eq!(recording.inner.seen.take(), [passed], "front_face");
            assert_eq!(recording.log.take(), Some(vec![noted]), "front_face");
        }
        {
            let recording = recorded();
            let mut buffers_held = [0u32; 4];
            let buffers = &mut buffers_held[..];
            let passed = format!("gen_buffers({:?})", buffers);
            let noted = format!("gen_buffers({})", Vec::<String>::new().join(", "));
            recording.gen_buffers(buffers);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_buffers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_buffers");
        }
        {
            let recording = recorded();
            let mut framebuffers_held = [0u32; 4];
            let framebuffers = &mut framebuffers_held[..];
            let passed = format!("gen_framebuffers({:?})", framebuffers);
            let noted = format!("gen_framebuffers({})", Vec::<String>::new().join(", "));
            recording.gen_framebuffers(framebuffers);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_framebuffers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_framebuffers");
        }
        {
            let recording = recorded();
            let mut ids_held = [0u32; 4];
            let ids = &mut ids_held[..];
            let passed = format!("gen_queries({:?})", ids);
            let noted = format!("gen_queries({})", Vec::<String>::new().join(", "));
            recording.gen_queries(ids);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_queries");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_queries");
        }
        {
            let recording = recorded();
            let mut renderbuffers_held = [0u32; 4];
            let renderbuffers = &mut renderbuffers_held[..];
            let passed = format!("gen_renderbuffers({:?})", renderbuffers);
            let noted = format!("gen_renderbuffers({})", Vec::<String>::new().join(", "));
            recording.gen_renderbuffers(renderbuffers);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_renderbuffers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_renderbuffers");
        }
        {
            let recording = recorded();
            let mut samplers_held = [0u32; 4];
            let samplers = &mut samplers_held[..];
            let passed = format!("gen_samplers({:?})", samplers);
            let noted = format!("gen_samplers({})", Vec::<String>::new().join(", "));
            recording.gen_samplers(samplers);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_samplers");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_samplers");
        }
        {
            let recording = recorded();
            let mut textures_held = [0u32; 4];
            let textures = &mut textures_held[..];
            let passed = format!("gen_textures({:?})", textures);
            let noted = format!("gen_textures({})", Vec::<String>::new().join(", "));
            recording.gen_textures(textures);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_textures");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_textures");
        }
        {
            let recording = recorded();
            let mut arrays_held = [0u32; 4];
            let arrays = &mut arrays_held[..];
            let passed = format!("gen_vertex_arrays({:?})", arrays);
            let noted = format!("gen_vertex_arrays({})", Vec::<String>::new().join(", "));
            recording.gen_vertex_arrays(arrays);
            assert_eq!(recording.inner.seen.take(), [passed], "gen_vertex_arrays");
            assert_eq!(recording.log.take(), Some(vec![noted]), "gen_vertex_arrays");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let passed = format!("generate_mipmap({:?})", target);
            let noted = format!("generate_mipmap({})", [format!("{target:?}")].join(", "));
            recording.generate_mipmap(target);
            assert_eq!(recording.inner.seen.take(), [passed], "generate_mipmap");
            assert_eq!(recording.log.take(), Some(vec![noted]), "generate_mipmap");
        }
        {
            let recording = recorded();
            let pname = 256u32;
            let mut data_held = [false; 4];
            let data = &mut data_held[..];
            let passed = format!("get_booleanv({:?}, {:?})", pname, data);
            let noted = format!("get_booleanv({})", [format!("{pname:?}")].join(", "));
            recording.get_booleanv(pname, data);
            assert_eq!(recording.inner.seen.take(), [passed], "get_booleanv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_booleanv");
        }
        {
            let recording = recorded();
            let passed = String::from("get_error()");
            let noted = format!("get_error({})", Vec::<String>::new().join(", "));
            let _ = recording.get_error();
            assert_eq!(recording.inner.seen.take(), [passed], "get_error");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_error");
        }
        {
            let recording = recorded();
            let pname = 256u32;
            let mut data_held = [0.0f32; 4];
            let data = &mut data_held[..];
            let passed = format!("get_floatv({:?}, {:?})", pname, data);
            let noted = format!("get_floatv({})", [format!("{pname:?}")].join(", "));
            recording.get_floatv(pname, data);
            assert_eq!(recording.inner.seen.take(), [passed], "get_floatv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_floatv");
        }
        {
            let recording = recorded();
            let pname = 256u32;
            let mut data_held = [0i64; 4];
            let data = &mut data_held[..];
            let passed = format!("get_integer64v({:?}, {:?})", pname, data);
            let noted = format!("get_integer64v({})", [format!("{pname:?}")].join(", "));
            recording.get_integer64v(pname, data);
            assert_eq!(recording.inner.seen.take(), [passed], "get_integer64v");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_integer64v");
        }
        {
            let recording = recorded();
            let pname = 256u32;
            let mut data_held = [0i32; 4];
            let data = &mut data_held[..];
            let passed = format!("get_integerv({:?}, {:?})", pname, data);
            let noted = format!("get_integerv({})", [format!("{pname:?}")].join(", "));
            recording.get_integerv(pname, data);
            assert_eq!(recording.inner.seen.take(), [passed], "get_integerv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_integerv");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let internalformat = 258u32;
            let pname = 260u32;
            let mut params_held = [0i32; 4];
            let params = &mut params_held[..];
            let passed = format!(
                "get_internalformativ({:?}, {:?}, {:?}, {:?})",
                target, internalformat, pname, params
            );
            let noted = format!(
                "get_internalformativ({})",
                [
                    format!("{target:?}"),
                    format!("{internalformat:?}"),
                    format!("{pname:?}")
                ]
                .join(", ")
            );
            recording.get_internalformativ(target, internalformat, pname, params);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "get_internalformativ"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_internalformativ"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let mut info_log_held = [0u8; 4];
            let info_log = &mut info_log_held[..];
            let passed = format!("get_program_info_log({:?}, {:?})", program, info_log);
            let noted = format!(
                "get_program_info_log({})",
                [format!("{program:?}")].join(", ")
            );
            let _ = recording.get_program_info_log(program, info_log);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "get_program_info_log"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_program_info_log"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let pname = 258u32;
            let mut params_held = [0i32; 4];
            let params = &mut params_held[..];
            let passed = format!("get_programiv({:?}, {:?}, {:?})", program, pname, params);
            let noted = format!(
                "get_programiv({})",
                [format!("{program:?}"), format!("{pname:?}")].join(", ")
            );
            recording.get_programiv(program, pname, params);
            assert_eq!(recording.inner.seen.take(), [passed], "get_programiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_programiv");
        }
        {
            let recording = recorded();
            let id = 256u32;
            let pname = 258u32;
            let mut params_held = [0u32; 4];
            let params = &mut params_held[..];
            let passed = format!("get_query_objectuiv({:?}, {:?}, {:?})", id, pname, params);
            let noted = format!(
                "get_query_objectuiv({})",
                [format!("{id:?}"), format!("{pname:?}")].join(", ")
            );
            recording.get_query_objectuiv(id, pname, params);
            assert_eq!(recording.inner.seen.take(), [passed], "get_query_objectuiv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_query_objectuiv"
            );
        }
        {
            let recording = recorded();
            let shader = 256u32;
            let mut info_log_held = [0u8; 4];
            let info_log = &mut info_log_held[..];
            let passed = format!("get_shader_info_log({:?}, {:?})", shader, info_log);
            let noted = format!(
                "get_shader_info_log({})",
                [format!("{shader:?}")].join(", ")
            );
            let _ = recording.get_shader_info_log(shader, info_log);
            assert_eq!(recording.inner.seen.take(), [passed], "get_shader_info_log");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_shader_info_log"
            );
        }
        {
            let recording = recorded();
            let shader = 256u32;
            let pname = 258u32;
            let mut params_held = [0i32; 4];
            let params = &mut params_held[..];
            let passed = format!("get_shaderiv({:?}, {:?}, {:?})", shader, pname, params);
            let noted = format!(
                "get_shaderiv({})",
                [format!("{shader:?}"), format!("{pname:?}")].join(", ")
            );
            recording.get_shaderiv(shader, pname, params);
            assert_eq!(recording.inner.seen.take(), [passed], "get_shaderiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_shaderiv");
        }
        {
            let recording = recorded();
            let name = 256u32;
            let passed = format!("get_string({:?})", name);
            let noted = format!("get_string({})", [format!("{name:?}")].join(", "));
            let _ = recording.get_string(name);
            assert_eq!(recording.inner.seen.take(), [passed], "get_string");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_string");
        }
        {
            let recording = recorded();
            let name = 256u32;
            let index = 258u32;
            let passed = format!("get_stringi({:?}, {:?})", name, index);
            let noted = format!(
                "get_stringi({})",
                [format!("{name:?}"), format!("{index:?}")].join(", ")
            );
            let _ = recording.get_stringi(name, index);
            assert_eq!(recording.inner.seen.take(), [passed], "get_stringi");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_stringi");
        }
        {
            let recording = recorded();
            let sync = &256u32;
            let pname = 258u32;
            let mut values_held = [0i32; 4];
            let values = &mut values_held[..];
            let passed = format!("get_synciv({:?}, {:?}, {:?})", sync, pname, values);
            let noted = format!("get_synciv({})", [format!("{pname:?}")].join(", "));
            let _ = recording.get_synciv(sync, pname, values);
            assert_eq!(recording.inner.seen.take(), [passed], "get_synciv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_synciv");
        }
        {
            let recording = recorded();
            let program = 256u32;
            let uniform_block_name = c"name1";
            let passed = format!(
                "get_uniform_block_index({:?}, {:?})",
                program, uniform_block_name
            );
            let noted = format!(
                "get_uniform_block_index({})",
                [format!("{program:?}")].join(", ")
            );
            let _ = recording.get_uniform_block_index(program, uniform_block_name);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "get_uniform_block_index"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_uniform_block_index"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let name = c"name1";
            let passed = format!("get_uniform_location({:?}, {:?})", program, name);
            let noted = format!(
                "get_uniform_location({})",
                [format!("{program:?}")].join(", ")
            );
            let _ = recording.get_uniform_location(program, name);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "get_uniform_location"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_uniform_location"
            );
        }
        {
            let recording = recorded();
            let index = 256u32;
            let pname = 258u32;
            let mut params_held = [0i32; 4];
            let params = &mut params_held[..];
            let passed = format!(
                "get_vertex_attribiv({:?}, {:?}, {:?})",
                index, pname, params
            );
            let noted = format!(
                "get_vertex_attribiv({})",
                [format!("{index:?}"), format!("{pname:?}")].join(", ")
            );
            recording.get_vertex_attribiv(index, pname, params);
            assert_eq!(recording.inner.seen.take(), [passed], "get_vertex_attribiv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_vertex_attribiv"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let attachments = &[258u32, 260];
            let passed = format!("invalidate_framebuffer({:?}, {:?})", target, attachments);
            let noted = format!(
                "invalidate_framebuffer({})",
                [format!("{target:?}"), format!("{attachments:?}")].join(", ")
            );
            recording.invalidate_framebuffer(target, attachments);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "invalidate_framebuffer"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "invalidate_framebuffer"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let passed = format!("link_program({:?})", program);
            let noted = format!("link_program({})", [format!("{program:?}")].join(", "));
            recording.link_program(program);
            assert_eq!(recording.inner.seen.take(), [passed], "link_program");
            assert_eq!(recording.log.take(), Some(vec![noted]), "link_program");
        }
        {
            let recording = recorded();
            let pname = 256u32;
            let param = 258i32;
            let passed = format!("pixel_storei({:?}, {:?})", pname, param);
            let noted = format!(
                "pixel_storei({})",
                [format!("{pname:?}"), format!("{param:?}")].join(", ")
            );
            recording.pixel_storei(pname, param);
            assert_eq!(recording.inner.seen.take(), [passed], "pixel_storei");
            assert_eq!(recording.log.take(), Some(vec![noted]), "pixel_storei");
        }
        {
            let recording = recorded();
            let factor = 0.5f32;
            let units = 1.5f32;
            let passed = format!("polygon_offset({:?}, {:?})", factor, units);
            let noted = format!(
                "polygon_offset({})",
                [format!("{factor:?}"), format!("{units:?}")].join(", ")
            );
            recording.polygon_offset(factor, units);
            assert_eq!(recording.inner.seen.take(), [passed], "polygon_offset");
            assert_eq!(recording.log.take(), Some(vec![noted]), "polygon_offset");
        }
        {
            let recording = recorded();
            let x = 256i32;
            let y = 258i32;
            let width = 260i32;
            let height = 262i32;
            let format = 264u32;
            let type_ = 266u32;
            let mut pixels_held = [8u8; 4];
            let pixels = PixelPack::Bytes(&mut pixels_held[..]);
            let passed = format!(
                "read_pixels({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                x, y, width, height, format, type_, pixels
            );
            let noted = format!(
                "read_pixels({})",
                [
                    format!("{x:?}"),
                    format!("{y:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{format:?}"),
                    format!("{type_:?}")
                ]
                .join(", ")
            );
            recording.read_pixels(x, y, width, height, format, type_, pixels);
            assert_eq!(recording.inner.seen.take(), [passed], "read_pixels");
            assert_eq!(recording.log.take(), Some(vec![noted]), "read_pixels");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let internalformat = 258u32;
            let width = 260i32;
            let height = 262i32;
            let passed = format!(
                "renderbuffer_storage({:?}, {:?}, {:?}, {:?})",
                target, internalformat, width, height
            );
            let noted = format!(
                "renderbuffer_storage({})",
                [
                    format!("{target:?}"),
                    format!("{internalformat:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.renderbuffer_storage(target, internalformat, width, height);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "renderbuffer_storage"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "renderbuffer_storage"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let samples = 258i32;
            let internalformat = 260u32;
            let width = 262i32;
            let height = 264i32;
            let passed = format!(
                "renderbuffer_storage_multisample({:?}, {:?}, {:?}, {:?}, {:?})",
                target, samples, internalformat, width, height
            );
            let noted = format!(
                "renderbuffer_storage_multisample({})",
                [
                    format!("{target:?}"),
                    format!("{samples:?}"),
                    format!("{internalformat:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.renderbuffer_storage_multisample(
                target,
                samples,
                internalformat,
                width,
                height,
            );
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "renderbuffer_storage_multisample"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "renderbuffer_storage_multisample"
            );
        }
        {
            let recording = recorded();
            let sampler = 256u32;
            let pname = 258u32;
            let param = 2.5f32;
            let passed = format!(
                "sampler_parameterf({:?}, {:?}, {:?})",
                sampler, pname, param
            );
            let noted = format!(
                "sampler_parameterf({})",
                [
                    format!("{sampler:?}"),
                    format!("{pname:?}"),
                    format!("{param:?}")
                ]
                .join(", ")
            );
            recording.sampler_parameterf(sampler, pname, param);
            assert_eq!(recording.inner.seen.take(), [passed], "sampler_parameterf");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "sampler_parameterf"
            );
        }
        {
            let recording = recorded();
            let sampler = 256u32;
            let pname = 258u32;
            let param = 260i32;
            let passed = format!(
                "sampler_parameteri({:?}, {:?}, {:?})",
                sampler, pname, param
            );
            let noted = format!(
                "sampler_parameteri({})",
                [
                    format!("{sampler:?}"),
                    format!("{pname:?}"),
                    format!("{param:?}")
                ]
                .join(", ")
            );
            recording.sampler_parameteri(sampler, pname, param);
            assert_eq!(recording.inner.seen.take(), [passed], "sampler_parameteri");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "sampler_parameteri"
            );
        }
        {
            let recording = recorded();
            let x = 256i32;
            let y = 258i32;
            let width = 260i32;
            let height = 262i32;
            let passed = format!("scissor({:?}, {:?}, {:?}, {:?})", x, y, width, height);
            let noted = format!(
                "scissor({})",
                [
                    format!("{x:?}"),
                    format!("{y:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.scissor(x, y, width, height);
            assert_eq!(recording.inner.seen.take(), [passed], "scissor");
            assert_eq!(recording.log.take(), Some(vec![noted]), "scissor");
        }
        {
            let recording = recorded();
            let shader = 256u32;
            let string = &[&[3u8, 4][..], &[6u8][..]];
            let passed = format!("shader_source({:?}, {:?})", shader, string);
            let noted = format!("shader_source({})", [format!("{shader:?}")].join(", "));
            recording.shader_source(shader, string);
            assert_eq!(recording.inner.seen.take(), [passed], "shader_source");
            assert_eq!(recording.log.take(), Some(vec![noted]), "shader_source");
        }
        {
            let recording = recorded();
            let func = 256u32;
            let ref_ = 258i32;
            let mask = 260u32;
            let passed = format!("stencil_func({:?}, {:?}, {:?})", func, ref_, mask);
            let noted = format!(
                "stencil_func({})",
                [
                    format!("{func:?}"),
                    format!("{ref_:?}"),
                    format!("{mask:?}")
                ]
                .join(", ")
            );
            recording.stencil_func(func, ref_, mask);
            assert_eq!(recording.inner.seen.take(), [passed], "stencil_func");
            assert_eq!(recording.log.take(), Some(vec![noted]), "stencil_func");
        }
        {
            let recording = recorded();
            let face = 256u32;
            let func = 258u32;
            let ref_ = 260i32;
            let mask = 262u32;
            let passed = format!(
                "stencil_func_separate({:?}, {:?}, {:?}, {:?})",
                face, func, ref_, mask
            );
            let noted = format!(
                "stencil_func_separate({})",
                [
                    format!("{face:?}"),
                    format!("{func:?}"),
                    format!("{ref_:?}"),
                    format!("{mask:?}")
                ]
                .join(", ")
            );
            recording.stencil_func_separate(face, func, ref_, mask);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "stencil_func_separate"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "stencil_func_separate"
            );
        }
        {
            let recording = recorded();
            let mask = 256u32;
            let passed = format!("stencil_mask({:?})", mask);
            let noted = format!("stencil_mask({})", [format!("{mask:?}")].join(", "));
            recording.stencil_mask(mask);
            assert_eq!(recording.inner.seen.take(), [passed], "stencil_mask");
            assert_eq!(recording.log.take(), Some(vec![noted]), "stencil_mask");
        }
        {
            let recording = recorded();
            let fail = 256u32;
            let zfail = 258u32;
            let zpass = 260u32;
            let passed = format!("stencil_op({:?}, {:?}, {:?})", fail, zfail, zpass);
            let noted = format!(
                "stencil_op({})",
                [
                    format!("{fail:?}"),
                    format!("{zfail:?}"),
                    format!("{zpass:?}")
                ]
                .join(", ")
            );
            recording.stencil_op(fail, zfail, zpass);
            assert_eq!(recording.inner.seen.take(), [passed], "stencil_op");
            assert_eq!(recording.log.take(), Some(vec![noted]), "stencil_op");
        }
        {
            let recording = recorded();
            let face = 256u32;
            let sfail = 258u32;
            let dpfail = 260u32;
            let dppass = 262u32;
            let passed = format!(
                "stencil_op_separate({:?}, {:?}, {:?}, {:?})",
                face, sfail, dpfail, dppass
            );
            let noted = format!(
                "stencil_op_separate({})",
                [
                    format!("{face:?}"),
                    format!("{sfail:?}"),
                    format!("{dpfail:?}"),
                    format!("{dppass:?}")
                ]
                .join(", ")
            );
            recording.stencil_op_separate(face, sfail, dpfail, dppass);
            assert_eq!(recording.inner.seen.take(), [passed], "stencil_op_separate");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "stencil_op_separate"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let pname = 258u32;
            let param = 260i32;
            let passed = format!("tex_parameteri({:?}, {:?}, {:?})", target, pname, param);
            let noted = format!(
                "tex_parameteri({})",
                [
                    format!("{target:?}"),
                    format!("{pname:?}"),
                    format!("{param:?}")
                ]
                .join(", ")
            );
            recording.tex_parameteri(target, pname, param);
            assert_eq!(recording.inner.seen.take(), [passed], "tex_parameteri");
            assert_eq!(recording.log.take(), Some(vec![noted]), "tex_parameteri");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let levels = 258i32;
            let internalformat = 260u32;
            let width = 262i32;
            let height = 264i32;
            let passed = format!(
                "tex_storage_2d({:?}, {:?}, {:?}, {:?}, {:?})",
                target, levels, internalformat, width, height
            );
            let noted = format!(
                "tex_storage_2d({})",
                [
                    format!("{target:?}"),
                    format!("{levels:?}"),
                    format!("{internalformat:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.tex_storage_2d(target, levels, internalformat, width, height);
            assert_eq!(recording.inner.seen.take(), [passed], "tex_storage_2d");
            assert_eq!(recording.log.take(), Some(vec![noted]), "tex_storage_2d");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let levels = 258i32;
            let internalformat = 260u32;
            let width = 262i32;
            let height = 264i32;
            let depth = 266i32;
            let passed = format!(
                "tex_storage_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, levels, internalformat, width, height, depth
            );
            let noted = format!(
                "tex_storage_3d({})",
                [
                    format!("{target:?}"),
                    format!("{levels:?}"),
                    format!("{internalformat:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{depth:?}")
                ]
                .join(", ")
            );
            recording.tex_storage_3d(target, levels, internalformat, width, height, depth);
            assert_eq!(recording.inner.seen.take(), [passed], "tex_storage_3d");
            assert_eq!(recording.log.take(), Some(vec![noted]), "tex_storage_3d");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let width = 264i32;
            let height = 266i32;
            let format = 268u32;
            let type_ = 270u32;
            let pixels = PixelUnpack::Bytes(&[10u8, 12]);
            let passed = format!(
                "tex_sub_image_2d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target, level, xoffset, yoffset, width, height, format, type_, pixels
            );
            let noted = format!(
                "tex_sub_image_2d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{format:?}"),
                    format!("{type_:?}")
                ]
                .join(", ")
            );
            recording.tex_sub_image_2d(
                target, level, xoffset, yoffset, width, height, format, type_, pixels,
            );
            assert_eq!(recording.inner.seen.take(), [passed], "tex_sub_image_2d");
            assert_eq!(recording.log.take(), Some(vec![noted]), "tex_sub_image_2d");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let level = 258i32;
            let xoffset = 260i32;
            let yoffset = 262i32;
            let zoffset = 264i32;
            let width = 266i32;
            let height = 268i32;
            let depth = 270i32;
            let format = 272u32;
            let type_ = 274u32;
            let pixels = PixelUnpack::Bytes(&[12u8, 14]);
            let passed = format!(
                "tex_sub_image_3d({:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                target,
                level,
                xoffset,
                yoffset,
                zoffset,
                width,
                height,
                depth,
                format,
                type_,
                pixels
            );
            let noted = format!(
                "tex_sub_image_3d({})",
                [
                    format!("{target:?}"),
                    format!("{level:?}"),
                    format!("{xoffset:?}"),
                    format!("{yoffset:?}"),
                    format!("{zoffset:?}"),
                    format!("{width:?}"),
                    format!("{height:?}"),
                    format!("{depth:?}"),
                    format!("{format:?}"),
                    format!("{type_:?}")
                ]
                .join(", ")
            );
            recording.tex_sub_image_3d(
                target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_,
                pixels,
            );
            assert_eq!(recording.inner.seen.take(), [passed], "tex_sub_image_3d");
            assert_eq!(recording.log.take(), Some(vec![noted]), "tex_sub_image_3d");
        }
        {
            let recording = recorded();
            let program = 256u32;
            let varyings = &[c"first1", c"second1"];
            let buffer_mode = 260u32;
            let passed = format!(
                "transform_feedback_varyings({:?}, {:?}, {:?})",
                program, varyings, buffer_mode
            );
            let noted = format!(
                "transform_feedback_varyings({})",
                [format!("{program:?}"), format!("{buffer_mode:?}")].join(", ")
            );
            recording.transform_feedback_varyings(program, varyings, buffer_mode);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "transform_feedback_varyings"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "transform_feedback_varyings"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let v0 = 1.5f32;
            let passed = format!("uniform1f({:?}, {:?})", location, v0);
            let noted = format!(
                "uniform1f({})",
                [format!("{location:?}"), format!("{v0:?}")].join(", ")
            );
            recording.uniform1f(location, v0);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1f");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1f");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[1.25f32, 1.75];
            let passed = format!("uniform1fv({:?}, {:?})", location, value);
            let noted = format!("uniform1fv({})", [format!("{location:?}")].join(", "));
            recording.uniform1fv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let v0 = 258i32;
            let passed = format!("uniform1i({:?}, {:?})", location, v0);
            let noted = format!(
                "uniform1i({})",
                [format!("{location:?}"), format!("{v0:?}")].join(", ")
            );
            recording.uniform1i(location, v0);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1i");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1i");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258i32, 260];
            let passed = format!("uniform1iv({:?}, {:?})", location, value);
            let noted = format!("uniform1iv({})", [format!("{location:?}")].join(", "));
            recording.uniform1iv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1iv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1iv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let v0 = 258u32;
            let passed = format!("uniform1ui({:?}, {:?})", location, v0);
            let noted = format!(
                "uniform1ui({})",
                [format!("{location:?}"), format!("{v0:?}")].join(", ")
            );
            recording.uniform1ui(location, v0);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1ui");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1ui");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258u32, 260];
            let passed = format!("uniform1uiv({:?}, {:?})", location, value);
            let noted = format!("uniform1uiv({})", [format!("{location:?}")].join(", "));
            recording.uniform1uiv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform1uiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform1uiv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let v0 = 1.5f32;
            let v1 = 2.5f32;
            let passed = format!("uniform2f({:?}, {:?}, {:?})", location, v0, v1);
            let noted = format!(
                "uniform2f({})",
                [
                    format!("{location:?}"),
                    format!("{v0:?}"),
                    format!("{v1:?}")
                ]
                .join(", ")
            );
            recording.uniform2f(location, v0, v1);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform2f");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform2f");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[1.25f32, 1.75];
            let passed = format!("uniform2fv({:?}, {:?})", location, value);
            let noted = format!("uniform2fv({})", [format!("{location:?}")].join(", "));
            recording.uniform2fv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform2fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform2fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258i32, 260];
            let passed = format!("uniform2iv({:?}, {:?})", location, value);
            let noted = format!("uniform2iv({})", [format!("{location:?}")].join(", "));
            recording.uniform2iv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform2iv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform2iv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258u32, 260];
            let passed = format!("uniform2uiv({:?}, {:?})", location, value);
            let noted = format!("uniform2uiv({})", [format!("{location:?}")].join(", "));
            recording.uniform2uiv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform2uiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform2uiv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[1.25f32, 1.75];
            let passed = format!("uniform3fv({:?}, {:?})", location, value);
            let noted = format!("uniform3fv({})", [format!("{location:?}")].join(", "));
            recording.uniform3fv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform3fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform3fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let v0 = 258i32;
            let v1 = 260i32;
            let v2 = 262i32;
            let passed = format!("uniform3i({:?}, {:?}, {:?}, {:?})", location, v0, v1, v2);
            let noted = format!(
                "uniform3i({})",
                [
                    format!("{location:?}"),
                    format!("{v0:?}"),
                    format!("{v1:?}"),
                    format!("{v2:?}")
                ]
                .join(", ")
            );
            recording.uniform3i(location, v0, v1, v2);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform3i");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform3i");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258i32, 260];
            let passed = format!("uniform3iv({:?}, {:?})", location, value);
            let noted = format!("uniform3iv({})", [format!("{location:?}")].join(", "));
            recording.uniform3iv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform3iv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform3iv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258u32, 260];
            let passed = format!("uniform3uiv({:?}, {:?})", location, value);
            let noted = format!("uniform3uiv({})", [format!("{location:?}")].join(", "));
            recording.uniform3uiv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform3uiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform3uiv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[1.25f32, 1.75];
            let passed = format!("uniform4fv({:?}, {:?})", location, value);
            let noted = format!("uniform4fv({})", [format!("{location:?}")].join(", "));
            recording.uniform4fv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform4fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform4fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258i32, 260];
            let passed = format!("uniform4iv({:?}, {:?})", location, value);
            let noted = format!("uniform4iv({})", [format!("{location:?}")].join(", "));
            recording.uniform4iv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform4iv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform4iv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let value = &[258u32, 260];
            let passed = format!("uniform4uiv({:?}, {:?})", location, value);
            let noted = format!("uniform4uiv({})", [format!("{location:?}")].join(", "));
            recording.uniform4uiv(location, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform4uiv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform4uiv");
        }
        {
            let recording = recorded();
            let program = 256u32;
            let uniform_block_index = 258u32;
            let uniform_block_binding = 260u32;
            let passed = format!(
                "uniform_block_binding({:?}, {:?}, {:?})",
                program, uniform_block_index, uniform_block_binding
            );
            let noted = format!(
                "uniform_block_binding({})",
                [
                    format!("{program:?}"),
                    format!("{uniform_block_index:?}"),
                    format!("{uniform_block_binding:?}")
                ]
                .join(", ")
            );
            recording.uniform_block_binding(program, uniform_block_index, uniform_block_binding);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "uniform_block_binding"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_block_binding"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix2fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix2fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix2fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix2fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform_matrix2fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix2x3fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix2x3fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix2x3fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix2x3fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix2x3fv"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix2x4fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix2x4fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix2x4fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix2x4fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix2x4fv"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix3fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix3fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix3fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix3fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform_matrix3fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix3x2fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix3x2fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix3x2fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix3x2fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix3x2fv"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix3x4fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix3x4fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix3x4fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix3x4fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix3x4fv"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix4fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix4fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix4fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix4fv");
            assert_eq!(recording.log.take(), Some(vec![noted]), "uniform_matrix4fv");
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix4x2fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix4x2fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix4x2fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix4x2fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix4x2fv"
            );
        }
        {
            let recording = recorded();
            let location = 256i32;
            let transpose = false;
            let value = &[2.25f32, 2.75];
            let passed = format!(
                "uniform_matrix4x3fv({:?}, {:?}, {:?})",
                location, transpose, value
            );
            let noted = format!(
                "uniform_matrix4x3fv({})",
                [format!("{location:?}"), format!("{transpose:?}")].join(", ")
            );
            recording.uniform_matrix4x3fv(location, transpose, value);
            assert_eq!(recording.inner.seen.take(), [passed], "uniform_matrix4x3fv");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "uniform_matrix4x3fv"
            );
        }
        {
            let recording = recorded();
            let program = 256u32;
            let passed = format!("use_program({:?})", program);
            let noted = format!("use_program({})", [format!("{program:?}")].join(", "));
            recording.use_program(program);
            assert_eq!(recording.inner.seen.take(), [passed], "use_program");
            assert_eq!(recording.log.take(), Some(vec![noted]), "use_program");
        }
        {
            let recording = recorded();
            let index = 256u32;
            let divisor = 258u32;
            let passed = format!("vertex_attrib_divisor({:?}, {:?})", index, divisor);
            let noted = format!(
                "vertex_attrib_divisor({})",
                [format!("{index:?}"), format!("{divisor:?}")].join(", ")
            );
            recording.vertex_attrib_divisor(index, divisor);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "vertex_attrib_divisor"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "vertex_attrib_divisor"
            );
        }
        {
            let recording = recorded();
            let index = 256u32;
            let size = 258i32;
            let type_ = 260u32;
            let stride = 262i32;
            let pointer = 264u64;
            let passed = format!(
                "vertex_attrib_i_pointer({:?}, {:?}, {:?}, {:?}, {:?})",
                index, size, type_, stride, pointer
            );
            let noted = format!(
                "vertex_attrib_i_pointer({})",
                [
                    format!("{index:?}"),
                    format!("{size:?}"),
                    format!("{type_:?}"),
                    format!("{stride:?}"),
                    format!("{pointer:?}")
                ]
                .join(", ")
            );
            recording.vertex_attrib_i_pointer(index, size, type_, stride, pointer);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "vertex_attrib_i_pointer"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "vertex_attrib_i_pointer"
            );
        }
        {
            let recording = recorded();
            let index = 256u32;
            let size = 258i32;
            let type_ = 260u32;
            let normalized = false;
            let stride = 264i32;
            let pointer = 266u64;
            let passed = format!(
                "vertex_attrib_pointer({:?}, {:?}, {:?}, {:?}, {:?}, {:?})",
                index, size, type_, normalized, stride, pointer
            );
            let noted = format!(
                "vertex_attrib_pointer({})",
                [
                    format!("{index:?}"),
                    format!("{size:?}"),
                    format!("{type_:?}"),
                    format!("{normalized:?}"),
                    format!("{stride:?}"),
                    format!("{pointer:?}")
                ]
                .join(", ")
            );
            recording.vertex_attrib_pointer(index, size, type_, normalized, stride, pointer);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "vertex_attrib_pointer"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "vertex_attrib_pointer"
            );
        }
        {
            let recording = recorded();
            let x = 256i32;
            let y = 258i32;
            let width = 260i32;
            let height = 262i32;
            let passed = format!("viewport({:?}, {:?}, {:?}, {:?})", x, y, width, height);
            let noted = format!(
                "viewport({})",
                [
                    format!("{x:?}"),
                    format!("{y:?}"),
                    format!("{width:?}"),
                    format!("{height:?}")
                ]
                .join(", ")
            );
            recording.viewport(x, y, width, height);
            assert_eq!(recording.inner.seen.take(), [passed], "viewport");
            assert_eq!(recording.log.take(), Some(vec![noted]), "viewport");
        }
        {
            let recording = recorded();
            let buf = 256u32;
            let mode_rgb = 258u32;
            let mode_alpha = 260u32;
            let passed = format!(
                "blend_equation_separatei_oes({:?}, {:?}, {:?})",
                buf, mode_rgb, mode_alpha
            );
            let noted = format!(
                "blend_equation_separatei_oes({})",
                [
                    format!("{buf:?}"),
                    format!("{mode_rgb:?}"),
                    format!("{mode_alpha:?}")
                ]
                .join(", ")
            );
            let _ = recording.blend_equation_separatei_oes(buf, mode_rgb, mode_alpha);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "blend_equation_separatei_oes"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "blend_equation_separatei_oes"
            );
        }
        {
            let recording = recorded();
            let buf = 256u32;
            let src_rgb = 258u32;
            let dst_rgb = 260u32;
            let src_alpha = 262u32;
            let dst_alpha = 264u32;
            let passed = format!(
                "blend_func_separatei_oes({:?}, {:?}, {:?}, {:?}, {:?})",
                buf, src_rgb, dst_rgb, src_alpha, dst_alpha
            );
            let noted = format!(
                "blend_func_separatei_oes({})",
                [
                    format!("{buf:?}"),
                    format!("{src_rgb:?}"),
                    format!("{dst_rgb:?}"),
                    format!("{src_alpha:?}"),
                    format!("{dst_alpha:?}")
                ]
                .join(", ")
            );
            let _ = recording.blend_func_separatei_oes(buf, src_rgb, dst_rgb, src_alpha, dst_alpha);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "blend_func_separatei_oes"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "blend_func_separatei_oes"
            );
        }
        {
            let recording = recorded();
            let origin = 256u32;
            let depth = 258u32;
            let passed = format!("clip_control_ext({:?}, {:?})", origin, depth);
            let noted = format!(
                "clip_control_ext({})",
                [format!("{origin:?}"), format!("{depth:?}")].join(", ")
            );
            let _ = recording.clip_control_ext(origin, depth);
            assert_eq!(recording.inner.seen.take(), [passed], "clip_control_ext");
            assert_eq!(recording.log.take(), Some(vec![noted]), "clip_control_ext");
        }
        {
            let recording = recorded();
            let index = 256u32;
            let r = false;
            let g = true;
            let b = false;
            let a = true;
            let passed = format!(
                "color_maski_oes({:?}, {:?}, {:?}, {:?}, {:?})",
                index, r, g, b, a
            );
            let noted = format!(
                "color_maski_oes({})",
                [
                    format!("{index:?}"),
                    format!("{r:?}"),
                    format!("{g:?}"),
                    format!("{b:?}"),
                    format!("{a:?}")
                ]
                .join(", ")
            );
            let _ = recording.color_maski_oes(index, r, g, b, a);
            assert_eq!(recording.inner.seen.take(), [passed], "color_maski_oes");
            assert_eq!(recording.log.take(), Some(vec![noted]), "color_maski_oes");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let index = 258u32;
            let passed = format!("disablei_oes({:?}, {:?})", target, index);
            let noted = format!(
                "disablei_oes({})",
                [format!("{target:?}"), format!("{index:?}")].join(", ")
            );
            let _ = recording.disablei_oes(target, index);
            assert_eq!(recording.inner.seen.take(), [passed], "disablei_oes");
            assert_eq!(recording.log.take(), Some(vec![noted]), "disablei_oes");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let index = 258u32;
            let passed = format!("enablei_oes({:?}, {:?})", target, index);
            let noted = format!(
                "enablei_oes({})",
                [format!("{target:?}"), format!("{index:?}")].join(", ")
            );
            let _ = recording.enablei_oes(target, index);
            assert_eq!(recording.inner.seen.take(), [passed], "enablei_oes");
            assert_eq!(recording.log.take(), Some(vec![noted]), "enablei_oes");
        }
        {
            let recording = recorded();
            let id = 256u32;
            let pname = 258u32;
            let mut params_held = [0u64; 4];
            let params = &mut params_held[..];
            let passed = format!(
                "get_query_objectui64v_ext({:?}, {:?}, {:?})",
                id, pname, params
            );
            let noted = format!(
                "get_query_objectui64v_ext({})",
                [format!("{id:?}"), format!("{pname:?}")].join(", ")
            );
            let _ = recording.get_query_objectui64v_ext(id, pname, params);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "get_query_objectui64v_ext"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "get_query_objectui64v_ext"
            );
        }
        {
            let recording = recorded();
            let target = 256u32;
            let pname = 258u32;
            let mut params_held = [0i32; 4];
            let params = &mut params_held[..];
            let passed = format!("get_queryiv_ext({:?}, {:?}, {:?})", target, pname, params);
            let noted = format!(
                "get_queryiv_ext({})",
                [format!("{target:?}"), format!("{pname:?}")].join(", ")
            );
            let _ = recording.get_queryiv_ext(target, pname, params);
            assert_eq!(recording.inner.seen.take(), [passed], "get_queryiv_ext");
            assert_eq!(recording.log.take(), Some(vec![noted]), "get_queryiv_ext");
        }
        {
            let recording = recorded();
            let face = 256u32;
            let mode = 258u32;
            let passed = format!("polygon_mode_angle({:?}, {:?})", face, mode);
            let noted = format!(
                "polygon_mode_angle({})",
                [format!("{face:?}"), format!("{mode:?}")].join(", ")
            );
            let _ = recording.polygon_mode_angle(face, mode);
            assert_eq!(recording.inner.seen.take(), [passed], "polygon_mode_angle");
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "polygon_mode_angle"
            );
        }
        {
            let recording = recorded();
            let factor = 0.5f32;
            let units = 1.5f32;
            let clamp = 2.5f32;
            let passed = format!(
                "polygon_offset_clamp_ext({:?}, {:?}, {:?})",
                factor, units, clamp
            );
            let noted = format!(
                "polygon_offset_clamp_ext({})",
                [
                    format!("{factor:?}"),
                    format!("{units:?}"),
                    format!("{clamp:?}")
                ]
                .join(", ")
            );
            let _ = recording.polygon_offset_clamp_ext(factor, units, clamp);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "polygon_offset_clamp_ext"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "polygon_offset_clamp_ext"
            );
        }
        {
            let recording = recorded();
            let provoke_mode = 256u32;
            let passed = format!("provoking_vertex_angle({:?})", provoke_mode);
            let noted = format!(
                "provoking_vertex_angle({})",
                [format!("{provoke_mode:?}")].join(", ")
            );
            let _ = recording.provoking_vertex_angle(provoke_mode);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "provoking_vertex_angle"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "provoking_vertex_angle"
            );
        }
        {
            let recording = recorded();
            let id = 256u32;
            let target = 258u32;
            let passed = format!("query_counter_ext({:?}, {:?})", id, target);
            let noted = format!(
                "query_counter_ext({})",
                [format!("{id:?}"), format!("{target:?}")].join(", ")
            );
            let _ = recording.query_counter_ext(id, target);
            assert_eq!(recording.inner.seen.take(), [passed], "query_counter_ext");
            assert_eq!(recording.log.take(), Some(vec![noted]), "query_counter_ext");
        }
        {
            let recording = recorded();
            let target = 256u32;
            let offset = 258i64;
            let mut data_held = [0u8; 4];
            let data = &mut data_held[..];
            let passed = format!(
                "map_buffer_range_read({:?}, {:?}, {:?})",
                target, offset, data
            );
            let noted = format!(
                "map_buffer_range_read({})",
                [format!("{target:?}"), format!("{offset:?}")].join(", ")
            );
            let _ = recording.map_buffer_range_read(target, offset, data);
            assert_eq!(
                recording.inner.seen.take(),
                [passed],
                "map_buffer_range_read"
            );
            assert_eq!(
                recording.log.take(),
                Some(vec![noted]),
                "map_buffer_range_read"
            );
        }
    }
}

#[cfg(test)]
#[path = "calls_tests.rs"]
mod tests;
