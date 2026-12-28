//! How a C name becomes a Rust name.

/// Rust's separator of a path's parts (`ID3D11Device::GetDevice`).
pub(crate) const PATH_SEPARATOR: &str = "::";
/// The character between two words, and after a name that is a Rust keyword.
pub(crate) const WORD_SEPARATOR: char = '_';
/// The end of a line of the text written, and what joins its lines.
pub(crate) const LINE_END: char = '\n';
pub(crate) const LINE_BREAK: &str = "\n";
/// The mark between two items of a list.
pub(crate) const NAME_LIST_SEPARATOR: &str = ", ";
/// The end of the name of a reference of several kinds.
pub(crate) const REFERENCE_SUFFIX: &str = "Ref";
/// The end of the path of a reference of every kind of an API.
pub(crate) const REFERENCE_OF_EVERY_KIND: &str = "::UnknownRef";
/// The letter that stays with the number before it (`2D`).
const DIMENSION: char = 'D';
/// The Hungarian prefixes of a pointer's name (`pDesc`, `ppBuffer`).
const HUNGARIAN_PREFIXES: &[&str] = &["pp", "p"];
/// The start of an interface identifier's name (`IID_ID3D11Device`).
const INTERFACE_ID_PREFIX: &str = "IID_";
/// The end of a kind's constant's name (`TEXTURE_2D_KIND`).
const KIND_SUFFIX: &str = "_KIND";

/// Rust's keywords that a C name may turn into.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "box", "break", "const", "continue", "crate", "do", "dyn", "else", crate::cheader::ENUM, "extern",
    "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut",
    "override", "priv", "pub", "ref", crate::cheader::RETURN, "self", "static", crate::cheader::STRUCT, "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Returns the name with a trailing underscore when it is a Rust keyword (`Type` to `type_`).
///
/// Never a raw identifier, which the linter's view of an interface does not read.
pub fn escaped(name: String) -> String {
    if KEYWORDS.contains(&name.as_str()) { format!("{name}{WORD_SEPARATOR}") } else { name }
}

/// Writes a name in snake case: `IASetVertexBuffers` to `ia_set_vertex_buffers`.
///
/// A word starts at a capital after a small letter or a digit, at the last capital of a run of capitals followed by a
/// small letter, and at a digit after a letter; a `D` right after a digit (2D) stays with it.
pub fn snake_case(name: &str) -> String {
    let characters: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (position, &character) in characters.iter().enumerate() {
        let previous = position.checked_sub(1).map(|before| characters[before]);
        let next = characters.get(position + 1).copied();
        // Only a capital or digit after a letter or digit starts a word: never two separators.
        let starts_word = previous.is_some_and(|before| {
            if character.is_ascii_uppercase() {
                if before.is_ascii_digit() {
                    // 2D, 3D: the D belongs to its number; 2DArray: "Array" starts a word.
                    !(character == DIMENSION && next.is_none_or(|after| !after.is_ascii_lowercase()))
                } else {
                    before.is_ascii_lowercase()
                        || (before.is_ascii_uppercase() && next.is_some_and(|after| after.is_ascii_lowercase()))
                }
            } else if character.is_ascii_digit() {
                before.is_ascii_alphabetic() && next.is_some_and(|after| after == DIMENSION)
            } else {
                false
            }
        });
        if starts_word {
            out.push(WORD_SEPARATOR);
        }
        out.push(character.to_ascii_lowercase());
    }
    out
}

/// Writes an upper snake case name in Pascal case: `TEXTURE2D_DESC` to `Texture2DDesc`.
///
/// A leading, trailing or doubled separator adds nothing (`_BUFFER__DESC` to `BufferDesc`).
pub fn pascal_case_of_upper_snake(name: &str) -> String {
    let mut out = String::new();
    // An empty word writes no character.
    for word in name.split(WORD_SEPARATOR) {
        let mut previous_digit = false;
        for (position, character) in word.chars().enumerate() {
            if position == 0 {
                out.push(character.to_ascii_uppercase());
            } else if previous_digit && character == DIMENSION {
                out.push(DIMENSION);
            } else {
                out.push(character.to_ascii_lowercase());
            }
            previous_digit = character.is_ascii_digit();
        }
    }
    out
}

/// Returns a field or parameter name less its Hungarian prefix (`pDesc` to `desc`).
pub fn value_name(name: &str) -> String {
    let stripped = HUNGARIAN_PREFIXES
        .iter()
        .find_map(|prefix| {
            name.strip_prefix(prefix).filter(|rest| rest.chars().next().is_some_and(|first| first.is_ascii_uppercase()))
        })
        .unwrap_or(name);
    escaped(snake_case(stripped))
}

/// Returns the header's name of the constant for `member` in the enumeration `enumeration`: the enumeration's, then the member's.
pub fn enumerator(enumeration: &str, member: &str) -> String {
    format!("{enumeration}_{}", snake_case(member).to_ascii_uppercase())
}

/// Returns an interface identifier's name, its prefix as the header writes it (`IID_ID3D11_DEVICE`).
pub fn interface_id_name(prefix: &str, rest: &str) -> String {
    format!("{INTERFACE_ID_PREFIX}{}{WORD_SEPARATOR}{}", prefix.to_ascii_uppercase(), snake_case(rest).to_ascii_uppercase())
}

/// Returns the name of the constant that holds a method's text (`Interface::Method`) or an export's.
///
/// Each part is in capitals, words apart, a leading run of capitals and digits kept whole (`D3D11CreateDevice` to
/// `D3D11_CREATE_DEVICE`).
pub fn text_name(text: &str) -> String {
    text.split(PATH_SEPARATOR).map(upper_part).collect::<Vec<_>>().join(WORD_SEPARATOR.to_string().as_str())
}

/// Returns one part of a text in capitals, words apart.
///
/// A leading run of capitals and digits before a word, less the capital that starts the word, is one word (`ID3D11` of
/// `ID3D11Device`, `DXGI` of `DXGIGetDebugInterface1`, `I` of `IUnknown`).
fn upper_part(part: &str) -> String {
    let run = part.chars().take_while(|character| character.is_ascii_uppercase() || character.is_ascii_digit()).count();
    let before_word = part.chars().nth(run).is_some_and(|character| character.is_ascii_lowercase());
    let (whole, rest) = part.split_at(if before_word { run.saturating_sub(1) } else { usize::MIN });
    let rest = snake_case(rest).to_ascii_uppercase();
    if whole.is_empty() { rest } else { format!("{whole}{WORD_SEPARATOR}{rest}") }
}

/// Returns the name of the constant that holds a kind's text (`TEXTURE_2D_KIND`).
pub fn kind_name(kind: &str) -> String {
    format!("{}{KIND_SUFFIX}", snake_case(kind).to_ascii_uppercase())
}

pub fn strip_first<'a>(name: &'a str, prefixes: &[&str]) -> &'a str {
    prefixes.iter().find_map(|prefix| name.strip_prefix(prefix)).unwrap_or(name)
}

/// Returns the name Rust code gives the crate of the package or folder `package`.
pub(crate) fn crate_name(package: &str) -> String {
    package.replace('-', "_")
}

/// Returns whether `character` may stand in a name.
pub(crate) fn in_a_word(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == WORD_SEPARATOR
}

/// Returns the path of `name` in `owner`: a method's place, a kind of an API.
pub(crate) fn path(owner: &str, name: &str) -> String {
    [owner, name].join(PATH_SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_is_named_as_its_package_with_underscores() {
        assert_eq!([crate_name("direct3d-11"), crate_name("wcontainers-component-object-model"), crate_name("egl")], ["direct3d_11", "wcontainers_component_object_model", "egl"]);
    }

    #[test]
    fn a_name_is_of_letters_digits_and_underscores() {
        assert_eq!(['a', 'Z', '0', '_', '-', ':', '.', ' ', 'é'].map(in_a_word), [true, true, true, true, false, false, false, false, false]);
    }

    #[test]
    fn a_path_joins_its_owner_and_its_name() {
        assert_eq!(path("ID3D11Device", "GetDesc"), "ID3D11Device::GetDesc");
    }

    #[test]
    fn names_as_the_spike_wrote_them() {
        assert_eq!(snake_case("IASetVertexBuffers"), "ia_set_vertex_buffers");
        assert_eq!(snake_case("CreateTexture2D"), "create_texture_2d");
        assert_eq!(snake_case("OMSetRenderTargetsAndUnorderedAccessViews"), "om_set_render_targets_and_unordered_access_views");
        assert_eq!(snake_case("GetDesc1"), "get_desc1");
        assert_eq!(snake_case("ByteWidth"), "byte_width");
        assert_eq!(snake_case("Texture2DArray"), "texture_2d_array");
        // After a digit only a `D` that no small letter follows belongs to the number.
        assert_eq!(snake_case("Get1AB"), "get1_ab");
        // A separator already there gets no second one.
        assert_eq!(snake_case("Max_Anisotropy"), "max_anisotropy");
        assert_eq!(snake_case("TEXTURE_2D"), "texture_2d");
        assert_eq!(value_name("pInitialData"), "initial_data");
        assert_eq!(value_name("ppBuffer"), "buffer");
        assert_eq!(value_name("pSysMem"), "sys_mem");
        assert_eq!(pascal_case_of_upper_snake("TEXTURE2D_DESC"), "Texture2DDesc");
        assert_eq!(pascal_case_of_upper_snake("BUFFER_DESC"), "BufferDesc");
        // A struct tag's leading separator, a doubled one and a trailing one each add nothing.
        assert_eq!(pascal_case_of_upper_snake("_BUFFER__DESC_"), "BufferDesc");
        assert_eq!(interface_id_name("ID3D11", "Device"), "IID_ID3D11_DEVICE");
        assert_eq!(["Transition", "UAV"].map(|member| enumerator("D3D12_RESOURCE_BARRIER_TYPE", member)), ["D3D12_RESOURCE_BARRIER_TYPE_TRANSITION", "D3D12_RESOURCE_BARRIER_TYPE_UAV"]);
    }

    /// Checks that a keyword gets a trailing underscore.
    ///
    /// Never a raw identifier's `r#`, so a name joined from it (a served function's `direct3d11_type_`) is a plain
    /// identifier; any other name is kept.
    #[test]
    fn a_keyword_gets_a_trailing_underscore() {
        assert_eq!(escaped("type".to_string()), "type_");
        assert_eq!(escaped("final".to_string()), "final_");
        assert_eq!(escaped("draw".to_string()), "draw");
        assert_eq!(value_name("pType"), "type_");
        assert!(KEYWORDS.iter().all(|keyword| escaped(keyword.to_string()) == format!("{keyword}_")));
    }

    /// Checks the texts' constants as the header writes their parts: a leading run of capitals kept whole, words apart.
    #[test]
    fn texts_named_by_their_parts() {
        assert_eq!(text_name("ID3D11DeviceChild::GetDevice"), "ID3D11_DEVICE_CHILD_GET_DEVICE");
        assert_eq!(text_name("ID3DBlob::GetBufferSize"), "ID3D_BLOB_GET_BUFFER_SIZE");
        assert_eq!(text_name("IDXGIFactory6::EnumAdapterByGpuPreference"), "IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE");
        assert_eq!(text_name("ID3D11Device::CreateTexture2D"), "ID3D11_DEVICE_CREATE_TEXTURE_2D");
        assert_eq!(text_name("ID3D11Device::IASetVertexBuffers"), "ID3D11_DEVICE_IA_SET_VERTEX_BUFFERS");
        assert_eq!(text_name("IUnknown::AddRef"), "I_UNKNOWN_ADD_REF");
        assert_eq!(text_name("D3D11CreateDevice"), "D3D11_CREATE_DEVICE");
        assert_eq!(text_name("DXGIGetDebugInterface1"), "DXGI_GET_DEBUG_INTERFACE1");
        assert_eq!(text_name("CreateDXGIFactory2"), "CREATE_DXGI_FACTORY2");
        // A part with no word after its capitals is written as snake_case writes it.
        assert_eq!(text_name("D3D11"), "D_3D11");
        // A part of capitals only is one word.
        assert_eq!(text_name("DXGI"), "DXGI");
        assert_eq!(kind_name("Texture2D"), "TEXTURE_2D_KIND");
        assert_eq!(kind_name("VideoProcessorOutputView"), "VIDEO_PROCESSOR_OUTPUT_VIEW_KIND");
    }
}
