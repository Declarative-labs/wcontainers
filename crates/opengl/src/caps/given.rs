//! Caps as Mesa hands them to a screen, every one of them given: where the driver sets none, what was there stays.

use wcontainers_gallium::{Caps, ComputeCaps, MeshCaps, ShaderCaps, values};

/// A structure whose fields each hold `flag` or `number` as its kind.
macro_rules! all {
    ($of:ident, flags $flag:ident: $($yes:ident)*; numbers $number:ident: $($n:ident)*; $($rest:tt)*) => {
        $of { $($yes: $flag,)* $($n: $number.into(),)* $($rest)* }
    };
}

/// Every cap a flag `flag` or a number `number`.
pub fn caps(flag: bool, number: u8) -> Caps {
    all! {
        Caps,
        flags flag:
        graphics npot_textures anisotropic_filter occlusion_query query_time_elapsed
        texture_shadow_map texture_swizzle texture_mirror_clamp blend_equation_separate
        primitive_restart primitive_restart_fixed_index indep_blend_enable indep_blend_func
        fs_coord_origin_upper_left fs_coord_origin_lower_left fs_coord_pixel_center_half_integer
        fs_coord_pixel_center_integer depth_clip_disable depth_clip_disable_separate
        depth_clamp_enable shader_stencil_export vs_instanceid vertex_element_instance_divisor
        fragment_color_clamped mixed_colorbuffer_formats seamless_cube_map
        seamless_cube_map_per_texture conditional_render texture_barrier
        stream_output_pause_resume tgsi_can_compact_constants vertex_color_unclamped
        vertex_color_clamped quads_follow_provoking_vertex_convention user_vertex_buffers
        compute start_instance query_timestamp texture_multisample cube_map_array
        texture_buffer_objects buffer_sampler_view_rgba_only tgsi_texcoord
        query_pipeline_statistics mixed_framebuffer_sizes vs_layer_viewport texture_gather_sm5
        buffer_map_persistent_coherent fake_sw_msaa texture_query_lod sample_shading
        texture_gather_offsets vs_window_space_position draw_indirect fs_fine_derivative uma
        conditional_render_inverted sampler_view_target clip_halfz polygon_offset_clamp
        multisample_z_resolve resource_from_user_memory resource_from_user_memory_compute_only
        device_reset_status_query texture_float_linear texture_half_float_linear
        depth_bounds_test native_fp32_depth texture_query_samples force_persample_interp
        shareable_shaders copy_between_compressed_and_plain_formats clear_scissored clear_masked
        draw_parameters shader_pack_half_float multi_draw_indirect multi_draw_indirect_params
        multi_draw_indirect_partial_stride fs_position_is_sysval fs_point_is_sysval
        fs_face_is_integer_sysval invalidate_buffer generate_mipmap string_marker
        surface_no_compress surface_reinterpret_blocks
        compressed_surface_reinterpret_blocks_layered query_buffer_object query_memory_info
        framebuffer_no_attachment robust_buffer_access_behavior cull_distance shader_group_vote
        shader_array_components stream_output_interleave_buffers native_fence_fd
        glsl_tess_levels_as_inputs legacy_math_rules fp16 doubles int64 shader_clock
        shader_realtime_clock polygon_mode_fill_rectangle shader_ballot tes_layer_viewport
        can_bind_const_buffer_as_vertex allow_mapped_buffers_during_execution
        post_depth_coverage bindless_texture nir_samplers_as_deref query_so_overflow memobj
        load_constbuf tile_raster_order signed_vertex_buffer_offset fence_signal packed_uniforms
        conservative_raster_post_snap_triangles conservative_raster_post_snap_points_lines
        conservative_raster_pre_snap_triangles conservative_raster_pre_snap_points_lines
        conservative_raster_post_depth_coverage conservative_raster_inner_coverage
        programmable_sample_locations texture_mirror_clamp_to_edge surface_sample_count
        image_atomic_float_add query_pipeline_statistics_single dest_surface_srgb_control
        compute_grid_info_last_block compute_shader_derivatives image_load_formatted
        image_store_formatted throttle cl_gl_sharing prefer_compute_for_multimedia
        fragment_shader_interlock fbfetch_coherent atomic_float_minmax
        fragment_shader_texture_lod fragment_shader_derivatives fragment_shader_depth
        texture_shadow_lod shader_samples_identical image_atomic_inc_wrap
        prefer_imm_arrays_as_constbuf gl_spirv gl_spirv_variable_pointers
        demote_to_helper_invocation tgsi_tg4_component_in_swizzle flatshade alpha_test
        two_sided_color opencl_integer_functions integer_multiply_32x16 frontend_noop
        nir_images_as_deref packed_stream_output viewport_transform_lowered psiz_clamped
        viewport_swizzle system_svm viewport_mask alpha_to_coverage_dither_control
        map_unsynchronized_thread_safe nir_atomics_as_deref no_clip_on_copy_tex
        shader_atomic_int64 device_protected_surface prefer_real_buffer_in_constbuf0 gl_clamp
        texrect sampler_reduction_minmax sampler_reduction_minmax_arb allow_dynamic_vao_fastpath
        emulate_nonfixed_primitive_restart prefer_back_buffer_reuse draw_vertex_state
        prefer_pot_aligned_varyings sparse_texture_full_array_cube_mipmaps
        query_sparse_texture_residency clamp_sparse_texture_lod allow_draw_out_of_order
        hardware_gl_select dithering fbfetch_zs timeline_semaphore_import
        device_protected_context allow_glthread_buffer_subdata_opt null_textures
        astc_void_extents_need_denorm_flush validate_all_dirty_states has_const_bw
        performance_monitor texture_sampler_independent astc_decode_mode
        shader_subgroup_quad_all_stages call_finalize_nir_in_linker mesh_shader
        representative_fragment_test prefer_persp blit_3d glsl_bindless_handles_are_32bit
        polygon_stipple disable_custom_border_color_caching needs_split_planar_samplers;
        numbers number:
        accelerated min_texel_offset max_texel_offset min_texture_gather_offset
        max_texture_gather_offset max_dual_source_render_targets max_render_targets
        max_texture_2d_size max_texture_3d_levels max_texture_cube_levels
        max_stream_output_buffers max_texture_array_layers max_stream_output_separate_components
        max_stream_output_interleaved_components glsl_feature_level
        glsl_feature_level_compatibility essl_feature_level constant_buffer_offset_alignment
        timer_resolution min_map_buffer_alignment texture_buffer_offset_alignment
        linear_image_pitch_alignment linear_image_base_address_alignment texture_transfer_modes
        texture_border_color_quirk max_texel_buffer_elements max_viewports
        max_geometry_output_vertices max_geometry_total_output_components
        max_texture_gather_components max_vertex_streams vendor_id device_id video_memory
        max_vertex_attrib_stride max_shader_patch_varyings shader_buffer_offset_alignment
        pci_group pci_bus pci_device pci_function max_window_rectangles viewport_subpixel_bits
        rasterizer_subpixel_bits mixed_color_depth_bits fbfetch blend_equation_advanced
        sparse_buffer_page_size max_combined_shader_output_resources
        framebuffer_msaa_constraints context_priority_mask constbuf0_flags
        max_conservative_raster_subpixel_precision_bias max_gs_invocations
        max_shader_buffer_size max_combined_shader_buffers max_combined_image_uniforms
        max_combined_hw_atomic_counters max_combined_hw_atomic_counter_buffers
        max_texture_upload_memory_budget max_vertex_element_src_offset max_varyings dmabuf
        clip_planes max_vertex_buffers gl_begin_end_buffer_size glsl_zero_init max_texture_mb
        supported_prim_modes supported_prim_modes_with_restart max_sparse_texture_size
        max_sparse_3d_texture_size max_sparse_array_texture_layers max_constant_buffer_size
        query_timestamp_bits shader_subgroup_size shader_subgroup_supported_stages
        shader_subgroup_supported_features shader_pixel_local_storage_size
        shader_pixel_local_storage_fast_size multiview max_label_length
        max_timeline_semaphore_difference map_client_pointer min_vma max_vma
        hw_clear_buffer_sizes min_line_width min_line_width_aa max_line_width max_line_width_aa
        line_width_granularity min_point_size min_point_size_aa max_point_size max_point_size_aa
        point_size_granularity max_texture_anisotropy max_texture_lod_bias
        min_conservative_raster_dilate max_conservative_raster_dilate
        conservative_raster_dilate_granularity;
        endianness: values::Endian::PIPE_ENDIAN_LITTLE,
        vertex_input_alignment: values::VertexInputAlignment(number.into()),
        point_size_fixed: values::PointSizeLowerMode(number.into()),
        device_type: values::DeviceType(number.into()),
        ignored_output_varyings: [number.into(); 8],
        mesh: mesh(flag, number)
    }
}

fn mesh(flag: bool, number: u8) -> MeshCaps {
    all! {
        MeshCaps,
        flags flag:
        mesh_prefers_local_invocation_vertex_output
        mesh_prefers_local_invocation_primitive_output mesh_prefers_compact_vertex_output
        mesh_prefers_compact_primitive_output pipeline_statistic_queries;
        numbers number:
        max_task_work_group_total_count max_mesh_work_group_total_count
        max_mesh_work_group_invocations max_task_work_group_invocations max_task_payload_size
        max_task_shared_memory_size max_mesh_shared_memory_size
        max_task_payload_and_shared_memory_size max_mesh_payload_and_shared_memory_size
        max_mesh_output_memory_size max_mesh_payload_and_output_memory_size
        max_mesh_output_vertices max_mesh_output_primitives max_mesh_output_components
        max_mesh_output_layers max_mesh_multiview_view_count mesh_output_per_vertex_granularity
        mesh_output_per_primitive_granularity max_preferred_task_work_group_invocations
        max_preferred_mesh_work_group_invocations;
        max_task_work_group_count: [number.into(); 3],
        max_task_work_group_size: [number.into(); 3],
        max_mesh_work_group_count: [number.into(); 3],
        max_mesh_work_group_size: [number.into(); 3]
    }
}

/// The same of a stage's.
pub fn shader(flag: bool, number: u8) -> ShaderCaps {
    all! {
        ShaderCaps,
        flags flag:
        cont_supported indirect_temp_addr indirect_const_addr subroutines integers int64_atomics
        fp16 fp16_derivatives fp16_const_buffers fp16_no_denorms int16 glsl_16bit_consts
        glsl_16bit_load_dst tgsi_sqrt_supported tgsi_any_inout_decl_range;
        numbers number:
        max_instructions max_alu_instructions max_tex_instructions max_tex_indirections
        max_control_flow_depth max_inputs max_outputs max_const_buffer0_size max_const_buffers
        max_temps max_texture_samplers max_sampler_views max_shader_buffers max_shader_images
        max_hw_atomic_counters max_hw_atomic_counter_buffers supported_irs;

    }
}

/// The same of compute work's.
pub fn compute(number: u8) -> ComputeCaps {
    all! {
            ComputeCaps,
            flags flag:
    ;
            numbers number:
            address_bits grid_dimension max_threads_per_block max_local_size max_clock_frequency
            max_compute_units max_subgroups subgroup_sizes max_variable_threads_per_block
            max_mem_alloc_size max_global_size;
            max_grid_size: [number.into(); 3],
            max_block_size: [number.into(); 3]
        }
}
