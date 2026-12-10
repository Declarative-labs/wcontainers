#!/bin/sh
# Compiles the entry points of dxil.hlsl to DXIL beside this file, with dxc 1.10.2605.37 as nixpkgs
# builds it (`nix build nixpkgs#directx-shader-compiler`, which made the committed files on Linux ARM64),
# and those of dxbc.hlsl to DXBC with vkd3d-compiler 2.1 (nixpkgs' vkd3d built from its release
# tarball, which made the committed files on Linux ARM64; run as a tool, never linked).
set -e
cd "$(dirname "$0")"
DXC=${DXC:-dxc}
VKD3D=${VKD3D:-vkd3d-compiler}
for e in ps_sample_position ps_sparse_load ps_component_of_second ps_pairs ps_shapes ps_float_and_uint \
    ps_colour_and_depth ps_front_then_centroid ps_centroid_uv; do
  "$DXC" -T ps_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
"$DXC" -T ps_6_2 -enable-16bit-types -D SIXTEEN -E ps_half_to_int -Gis -Fo ps_half_to_int.dxil dxil.hlsl
for e in vs_clip_two vs_cull_two vs_clip_one vs_cull_one vs_viewport; do
  "$DXC" -T vs_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
for e in gs_clip_two gs_cull_two gs_two_streams; do
  "$DXC" -T gs_6_0 -E $e -Gis -Fo $e.dxil dxil.hlsl
done
"$DXC" -T cs_6_0 -E cs_signed_texel_max -Gis -Fo cs_signed_texel_max.dxil dxil.hlsl
"$VKD3D" -x hlsl -b dxbc-tpf -p ps_4_1 -e ps_lone_texture -o ps_lone_texture.dxbc dxbc.hlsl
for e in ps_position_and_clip ps_front_then_centroid; do
  "$VKD3D" -x hlsl -b dxbc-tpf -p ps_5_0 -e $e -o $e.dxbc dxbc.hlsl
done
"$VKD3D" -x hlsl -b dxbc-tpf -p gs_5_0 -e gs_two_streams -o gs_two_streams.dxbc dxbc.hlsl
"$VKD3D" -x hlsl -b dxbc-tpf -p cs_5_0 -e cs_flow -o cs_flow.dxbc dxbc.hlsl
