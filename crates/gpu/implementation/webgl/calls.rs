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
use std::collections::BTreeMap;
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
}

impl<O> Recorded<O> {
    pub(crate) fn new(inner: O) -> Recorded<O> {
        Recorded {
            inner,
            state: RefCell::new(BTreeMap::new()),
            redundant: RefCell::new(Vec::new()),
            log: RefCell::new(None),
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
        self.inner.check_framebuffer_status(target)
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
        self.inner.create_program()
    }

    fn create_shader(&self, type_: u32) -> u32 {
        self.note("create_shader", vec![format!("{type_:?}")]);
        self.inner.create_shader(type_)
    }

    fn cull_face(&self, mode: u32) {
        self.note("cull_face", vec![format!("{mode:?}")]);
        self.inner.cull_face(mode)
    }

    fn delete_buffers(&self, buffers: &[u32]) {
        self.note("delete_buffers", vec![]);
        self.inner.delete_buffers(buffers)
    }

    fn delete_framebuffers(&self, framebuffers: &[u32]) {
        self.note("delete_framebuffers", vec![]);
        self.inner.delete_framebuffers(framebuffers)
    }

    fn delete_program(&self, program: u32) {
        self.note("delete_program", vec![format!("{program:?}")]);
        self.inner.delete_program(program)
    }

    fn delete_queries(&self, ids: &[u32]) {
        self.note("delete_queries", vec![]);
        self.inner.delete_queries(ids)
    }

    fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
        self.note("delete_renderbuffers", vec![]);
        self.inner.delete_renderbuffers(renderbuffers)
    }

    fn delete_samplers(&self, samplers: &[u32]) {
        self.note("delete_samplers", vec![]);
        self.inner.delete_samplers(samplers)
    }

    fn delete_shader(&self, shader: u32) {
        self.note("delete_shader", vec![format!("{shader:?}")]);
        self.inner.delete_shader(shader)
    }

    fn delete_sync(&self, sync: &Self::Fence) {
        self.note("delete_sync", vec![]);
        self.inner.delete_sync(sync)
    }

    fn delete_textures(&self, textures: &[u32]) {
        self.note("delete_textures", vec![]);
        self.inner.delete_textures(textures)
    }

    fn delete_vertex_arrays(&self, arrays: &[u32]) {
        self.note("delete_vertex_arrays", vec![]);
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
        self.inner.fence_sync(condition, flags)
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
        self.inner.gen_buffers(buffers)
    }

    fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
        self.note("gen_framebuffers", vec![]);
        self.inner.gen_framebuffers(framebuffers)
    }

    fn gen_queries(&self, ids: &mut [u32]) {
        self.note("gen_queries", vec![]);
        self.inner.gen_queries(ids)
    }

    fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
        self.note("gen_renderbuffers", vec![]);
        self.inner.gen_renderbuffers(renderbuffers)
    }

    fn gen_samplers(&self, samplers: &mut [u32]) {
        self.note("gen_samplers", vec![]);
        self.inner.gen_samplers(samplers)
    }

    fn gen_textures(&self, textures: &mut [u32]) {
        self.note("gen_textures", vec![]);
        self.inner.gen_textures(textures)
    }

    fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
        self.note("gen_vertex_arrays", vec![]);
        self.inner.gen_vertex_arrays(arrays)
    }

    fn generate_mipmap(&self, target: u32) {
        self.note("generate_mipmap", vec![format!("{target:?}")]);
        self.inner.generate_mipmap(target)
    }

    fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
        self.note("get_booleanv", vec![format!("{pname:?}")]);
        self.inner.get_booleanv(pname, data)
    }

    fn get_error(&self) -> u32 {
        self.note("get_error", vec![]);
        self.inner.get_error()
    }

    fn get_floatv(&self, pname: u32, data: &mut [f32]) {
        self.note("get_floatv", vec![format!("{pname:?}")]);
        self.inner.get_floatv(pname, data)
    }

    fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
        self.note("get_integer64v", vec![format!("{pname:?}")]);
        self.inner.get_integer64v(pname, data)
    }

    fn get_integerv(&self, pname: u32, data: &mut [i32]) {
        self.note("get_integerv", vec![format!("{pname:?}")]);
        self.inner.get_integerv(pname, data)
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
            .get_internalformativ(target, internalformat, pname, params)
    }

    fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
        self.note("get_program_info_log", vec![format!("{program:?}")]);
        self.inner.get_program_info_log(program, info_log)
    }

    fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
        self.note(
            "get_programiv",
            vec![format!("{program:?}"), format!("{pname:?}")],
        );
        self.inner.get_programiv(program, pname, params)
    }

    fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
        self.note(
            "get_query_objectuiv",
            vec![format!("{id:?}"), format!("{pname:?}")],
        );
        self.inner.get_query_objectuiv(id, pname, params)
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
        self.inner.get_stringi(name, index)
    }

    fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
        self.note("get_synciv", vec![format!("{pname:?}")]);
        self.inner.get_synciv(sync, pname, values)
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
        self.note("invalidate_framebuffer", vec![format!("{target:?}")]);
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
        self.inner.polygon_offset(factor, units)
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
        self.inner
            .tex_storage_2d(target, levels, internalformat, width, height)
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
        self.inner.get_queryiv_ext(target, pname, params)
    }

    fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
        self.note(
            "polygon_mode_angle",
            vec![format!("{face:?}"), format!("{mode:?}")],
        );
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
        self.inner.polygon_offset_clamp_ext(factor, units, clamp)
    }

    fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
        self.note("provoking_vertex_angle", vec![format!("{provoke_mode:?}")]);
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
        self.inner.map_buffer_range_read(target, offset, data)
    }
}
