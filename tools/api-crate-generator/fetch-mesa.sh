#!/bin/bash
# Fetches the Gallium front end's inputs from Mesa 26.3.1 (MIT; the commit crates/nir/mesa/pin.toml pins) and checks
# each checksum, then makes the build's u_format_gen.h with Mesa's own script (needs python3 with PyYAML) and checks its
# checksum too; prints the folder, which holds source/ (as Mesa's tree) and build/src/util/format/u_format_gen.h.
#   fetch-mesa.sh <folder>
set -euo pipefail
folder=$1
commit=fec8830e9c94b1d67f3d8469467d5529fb2978cd
mkdir -p "$folder"
check() { echo "$1  $2" | sha256sum -c --status 2>/dev/null; }
fetch() {
    local path=$1 sha256=$2
    if ! check "$sha256" "$folder/source/$path"; then
        mkdir -p "$(dirname "$folder/source/$path")"
        curl -sSfL -o "$folder/source/$path" "https://gitlab.freedesktop.org/mesa/mesa/-/raw/$commit/$path"
        check "$sha256" "$folder/source/$path" || { echo "fetch-mesa.sh: $path is not the pinned file" >&2; exit 1; }
    fi
}
fetch src/compiler/shader_enums.h 6912964721b5ce26fb295b8d0fba20e5378b1f126755eafca63d4651fb8e59ca
fetch src/util/format/u_formats.h c1e04fd9d1c1e5d53786387339024436dbadab5ce172176366bf443c34278b81
fetch src/util/blend.h fc56099c446c4cadb3c4bb7e0a312d7f94dd93d2ec1c024b58126046c7ff07a3
fetch src/util/box.h 9a55269f5cbea3fd736a8571a059fa5739160f5927b5c643d708f4cf05c267e6
fetch src/gallium/include/pipe/p_defines.h 8f6bb7eff75484cfaaec1e78456106c7c95021aed512262f6924c047f9e53eee
fetch src/gallium/include/pipe/p_state.h 2f6ab188060894949bfc5e9439f67525dca41d460be917e8a16ff2a1b01be492
fetch src/gallium/include/pipe/p_screen.h 9fb2db2e553f0a62661b9cbefabaffa0cb292865c2321d94aaa095c8fd706d91
fetch src/gallium/include/pipe/p_context.h 08302f0d176d5ba0695fdf2ae84b74e133516f3d50eb55df3486fe7eb9719c86
fetch src/gallium/auxiliary/util/u_transfer_helper.h 3b533fc3a12857602a95eb1fee22dfbfab36163c013333838fe25fe91ee00d2d
fetch src/util/format/u_format.yaml 1d8589638f13c2cb02f07e023ec9b03009053c96a460e2762fb6db5d60a83bad
fetch src/util/format/u_format_table.py ee6801653cad249cbc1980c70c8fc0aed5124349d4de78eb6bd80d8932aff3ff
fetch src/util/format/u_format_pack.py a4a2510d443c84059d25f2346c521d28d503c1744b76b2aa3079198ecc33f2bc
fetch src/util/format/u_format_parse.py d523a751f6a3334f7cbe2e5bdede1065c3629390cdbbe98e5d41109e3cf63ebb
# What Mesa's src/util/format/meson.build runs for u_format_gen.h.
made=$folder/build/src/util/format/u_format_gen.h
mkdir -p "$(dirname "$made")"
python3 "$folder/source/src/util/format/u_format_table.py" "$folder/source/src/util/format/u_format.yaml" --enums > "$made"
check 3d659e5135249d5a0a116aa209015949912e22045bf4b13ea0ab41fd743c7dc4 "$made" || { echo "fetch-mesa.sh: u_format_gen.h is not the pinned output ($(sha256sum "$made" | cut -d' ' -f1))" >&2; exit 1; }
echo "$folder"
