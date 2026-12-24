#!/bin/sh
# Compiles the entry points of dxil.hlsl and kinds.hlsl to DXIL beside this file, with dxc 1.10.2605.37 as nixpkgs
# builds it (`nix build nixpkgs#directx-shader-compiler`, which made the committed files on Linux ARM64),
# and those of dxbc.hlsl to DXBC with vkd3d-compiler 2.1 (nixpkgs' vkd3d built from its release
# tarball, which made the committed files on Linux ARM64; run as a tool, never linked).
set -e
cd "$(dirname "$0")"
DXC=${DXC:-dxc}
VKD3D=${VKD3D:-vkd3d-compiler}
for e in ps_sample_position ps_sparse_load ps_component_of_second ps_pairs ps_shapes ps_float_and_uint \
    ps_colour_and_depth ps_front_then_centroid ps_centroid_uv ps_plain ps_store_in_branch ps_discard_in_loop \
    ps_image_in_switch ps_atomic ps_infinity ps_texel_atomic ps_sample_index ps_sample_input \
    ps_modes ps_clip_read ps_sixteen_samplers ps_seventeen_samplers; do
  "$DXC" -T ps_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
for e in ps_depth_bias ps_depth_gradient ps_depth_half_level ps_depth_whole_level ps_depth_zero_level \
    ps_depth_negative_level ps_line_lod ps_lod_second_slot ps_depth_lod ps_depth_clamp ps_volume_lod ps_cube_lod \
    ps_clamp_plain ps_cube_clamp ps_clamp_bias ps_clamp_gradients ps_depth_compare_clamp \
    ps_depth_bias_clamp ps_depth_gradient_clamp; do
  "$DXC" -T ps_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
"$DXC" -T ps_6_2 -enable-16bit-types -D SIXTEEN -E ps_half_to_int -Gis -Fo ps_half_to_int.dxil dxil.hlsl
for e in vs_clip_two vs_cull_two vs_clip_one vs_cull_one vs_viewport vs_modes vs_clip_two_cull_one; do
  "$DXC" -T vs_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
for e in gs_clip_two gs_cull_two gs_two_streams gs_streams_apart gs_both_streams gs_clip_cull_apart \
    gs_viewport_only gs_line_moved gs_line_measured; do
  "$DXC" -T gs_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
for e in cs_signed_texel_max cs_buffer_atomics cs_branch_stores cs_texels_and_images cs_texture_atomics \
    cs_line_arrays cs_vector_views cs_gather_offsets cs_gather_offsets_of_element cs_constant_component \
    cs_float_to_int cs_constants_beside_views cs_constants_past_storage cs_placed_views \
    cs_placed_texels cs_through_layers cs_line_store cs_partly_read_range; do
  "$DXC" -T cs_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
for e in ds_factors_none ds_cull_one ds_line_moved ds_line_measured; do
  "$DXC" -T ds_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
"$DXC" -T cs_6_0 -E cs_texture_kinds -Gis -Fo cs_texture_kinds.dxil kinds.hlsl
"$DXC" -T ps_6_0 -E ps_no_resources -Gis -Fo ps_no_resources.dxil kinds.hlsl
"$VKD3D" -x hlsl -b dxbc-tpf -p ps_4_1 -e ps_lone_texture -o ps_lone_texture.dxbc dxbc.hlsl
for e in ps_position_and_clip ps_front_then_centroid ps_texel_read ps_texel_image ps_depth_bias ps_depth_gradient \
    ps_depth_half_level ps_depth_whole_level ps_depth_zero_level ps_depth_negative_level; do
  "$VKD3D" -x hlsl -b dxbc-tpf -p ps_5_0 -e $e -o $e.dxbc dxbc.hlsl
done
for e in gs_two_streams gs_layer_first; do
  "$VKD3D" -x hlsl -b dxbc-tpf -p gs_5_0 -e $e -o $e.dxbc dxbc.hlsl
done
for e in cs_flow cs_udiv cs_gather_offsets cs_arithmetic cs_atomic_ops cs_components cs_shared_atomics cs_extremes_apart cs_through_2d cs_through_float cs_through_atomic cs_through_signed cs_infinite_vector cs_many_branches cs_struct_atomic cs_thread_ids cs_is_nan cs_not_equal cs_barriers cs_atomic_forms cs_typed_signed_min \
    cs_through_forms cs_through_signed_extremes cs_through_unsigned_extremes cs_buffer_access \
    cs_through_old_values cs_through_read_elsewhere cs_image_access cs_narrow_stores cs_through_layers \
    cs_through_volume cs_struct_vector cs_read_narrow cs_overlapping_loads cs_chosen_rows; do
  "$VKD3D" -x hlsl -b dxbc-tpf -p cs_5_0 -e $e -o $e.dxbc dxbc.hlsl
done
