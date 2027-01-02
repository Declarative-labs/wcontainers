//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the reader of the headers' text by declarations made up here, whose meaning C11 gives (section 6.7), and of what it says is left out.

use super::*;

/// One declaration of each form the headers have.
const TEXT: &str = r#"
#define SAID_ITSELF(name) name
#define SAID_ALONE
#define EMPTY  
#define ITSELF ITSELF
#define LIMIT ( 4 )
#define GONE ( 5 )
#undef GONE
#define OLDER INNER
#undef OLDER
#define INNER_TOO INNER
#define ID_TOO IID_IThing
typedef unsigned int UINT, *PUINT;
typedef signed int INT;
typedef signed char TINY;
typedef const char *LPCSTR;
typedef void (__attribute__((ms_abi)) *CALLBACK)(void *data);
typedef struct WINDOW__ { int unused; } *WINDOW;
typedef enum _KIND { KIND_NONE, KIND_ONE = 1, KIND_BOTH = (KIND_ONE | OF(2, 3)), KIND_LAST } KIND;
typedef struct _INNER { UINT a, *b; } INNER;
typedef struct INNER_LATER INNER_LATER;
typedef struct { float x; } WITHOUT_TAG;
struct __attribute__((packed)) OUTER {
    const UINT *volatile *first;
    INNER second[2][3U];
    UINT bits : 3, more_bits : 4;
    union { INNER of_one; struct { UINT x; }; };
    struct { LPCSTR text; WINDOW window; UINT flag : 1; } named;
    CALLBACK call;
    unsigned long long wide;
    unsigned char bytes[(4)];
};
static const GUID IID_IThing __attribute__((unused)) = {1, 2, {3, 4}}, IID_IMore = {5, 6, {7, 8}};
extern const int other;
static inline UINT twice(UINT x) { if (x) { return x; } return x * 2; }
INT made(INNER*, const float color[4], KIND kind);
INT made_of_nothing(void);
typedef struct IThing IThing;
typedef struct IThingVtbl {
    INT (*QueryInterface)(IThing *This, const GUID *id, void **object);
    UINT ( *AddRef)(IThing *This);
    UINT (*Release)(IThing *This);
    void * (*GetText)(IThing *This, LPCSTR);
    void (*Reset)(IThing *This);
} IThingVtbl;
struct IThing { const IThingVtbl *lpVtbl; };
typedef struct IThing1Vtbl { IThingVtbl thing; KIND (*GetKind)(IThing1 *This); } IThing1Vtbl;
typedef struct IThing1Vtbl INewVtbl;
"#;

/// Returns a member as its name, its type, its dimensions, and whether it is some bits.
fn shown(members: &[Member]) -> Vec<(&str, &str, usize, bool)> {
    members
        .iter()
        .map(|member| {
            (
                member.name.as_str(),
                member.ty.as_str(),
                member.dimensions,
                member.is_bits,
            )
        })
        .collect()
}

/// Returns each member's name and type.
fn typed_of(members: &[Member]) -> Vec<(&str, &str)> {
    members
        .iter()
        .map(|member| (member.name.as_str(), member.ty.as_str()))
        .collect()
}

#[test]
fn each_declaration_is_read_as_c_means_it() {
    let declared = Declared::read(TEXT);
    assert_eq!(
        shown(&declared.structures["_INNER"]),
        [("a", "UINT", 0, false), ("b", "UINT *", 0, false)]
    );
    let outer = [
        ("first", "UINT **", 0, false),
        ("second", "INNER [6]", 2, false),
        ("bits", "UINT", 0, true),
        ("more_bits", "UINT", 0, true),
        ("of_one", "INNER", 0, false),
        ("x", "UINT", 0, false),
        ("named", "unnamed 4", 0, false),
        ("call", "CALLBACK", 0, false),
        ("wide", "unsigned long long", 0, false),
        ("bytes", "unsigned char [4]", 1, false),
    ];
    assert_eq!(shown(&declared.structures["OUTER"]), outer);
    assert_eq!(
        declared
            .enumerations
            .iter()
            .map(|(tag, values)| (tag.as_str(), values.join(" ")))
            .collect::<Vec<_>>(),
        [(
            "_KIND",
            "KIND_NONE KIND_ONE KIND_BOTH KIND_LAST".to_string()
        )]
    );
    let functions: Vec<(&str, Vec<(&str, &str)>)> = declared
        .functions
        .iter()
        .map(|(name, function)| (name.as_str(), typed_of(function)))
        .collect();
    let this = ("This", "IThing *");
    let expected = [
        (
            "IThing1Vtbl::GetKind",
            vec![("", "KIND"), ("This", "IThing1 *")],
        ),
        ("IThingVtbl::AddRef", vec![("", "UINT"), this]),
        (
            "IThingVtbl::GetText",
            vec![("", "void *"), this, ("", "LPCSTR")],
        ),
        (
            "IThingVtbl::QueryInterface",
            vec![("", "INT"), this, ("id", "GUID *"), ("object", "void **")],
        ),
        ("IThingVtbl::Release", vec![("", "UINT"), this]),
        ("IThingVtbl::Reset", vec![("", "void"), this]),
        (
            "made",
            vec![
                ("", "INT"),
                ("", "INNER *"),
                ("color", "float *"),
                ("kind", "KIND"),
            ],
        ),
        ("made_of_nothing", vec![("", "INT")]),
        ("twice", vec![("", "UINT"), ("x", "UINT")]),
    ];
    assert_eq!(functions, expected);
    assert_eq!(declared.constants.iter().collect::<Vec<_>>(), ["LIMIT"]);
    assert_eq!(
        declared.ids.iter().collect::<Vec<_>>(),
        ["IID_IMore", "IID_IThing"]
    );
    // A name of itself, one taken back and one of a pointer to a function are no other's.
    assert_eq!(
        declared.names.keys().collect::<Vec<_>>(),
        [
            "ID_TOO",
            "INNER",
            "INNER_TOO",
            "INT",
            "INewVtbl",
            "KIND",
            "LPCSTR",
            "PUINT",
            "TINY",
            "UINT",
            "WINDOW",
            "WITHOUT_TAG"
        ]
    );
}

#[test]
fn a_type_is_one_by_each_of_its_names() {
    let declared = Declared::read(TEXT);
    let types = [
        ("PUINT", "unsigned int *"),
        ("PUINT * [3]", "unsigned int **[3]"),
        ("INT", "int"),
        ("TINY", "signed char"),
        ("WINDOW", "WINDOW__ *"),
        ("INNER_TOO*", "_INNER *"),
        ("WITHOUT_TAG", "unnamed 1"),
        ("CALLBACK", "CALLBACK"),
        ("KIND", "_KIND"),
        ("void *", "void *"),
    ];
    assert_eq!(
        types.map(|(ty, _)| declared.resolved(ty)),
        types.map(|(_, resolved)| resolved)
    );
}

#[test]
fn a_member_is_found_by_its_path() {
    let declared = Declared::read(TEXT);
    let paths = [
        ("first", "UINT **"),
        ("second", "INNER [6]"),
        ("of_one", "INNER"),
        ("x", "UINT"),
        ("named.text", "LPCSTR"),
        ("named.window", "WINDOW"),
        ("call", "CALLBACK"),
        ("wide", "unsigned long long"),
        ("bytes", "unsigned char [4]"),
    ];
    assert_eq!(typed_of(&declared.members_of("OUTER")), paths);
    assert_eq!(
        typed_of(&declared.members_of("INNER_TOO")),
        [("a", "UINT"), ("b", "UINT *")]
    );
    assert_eq!(declared.members_of("MORE"), Vec::new());
}

#[test]
fn an_interfaces_entries_are_those_after_coms() {
    let declared = Declared::read(TEXT);
    let of = |name: &str| {
        declared
            .entries_of(name)
            .into_iter()
            .map(|(entry, function)| format!("{entry} {}", function[0].ty))
            .collect::<Vec<_>>()
    };
    assert_eq!(of("IThing"), ["GetText void *", "Reset void"]);
    assert_eq!(
        [of("IThing1"), of("INew")],
        [
            ["GetText void *", "Reset void", "GetKind KIND"],
            ["GetText void *", "Reset void", "GetKind KIND"]
        ]
    );
    assert_eq!(of("IMore"), Vec::<String>::new());
}

#[test]
fn a_name_is_of_the_api_its_start_says() {
    let names = [
        "D3D11_BOX",
        "ID3D11Device",
        "IID_ID3D12Fence",
        "D3D_NAME",
        "_D3D_NAME",
        "WKPDID_D3DDebugObjectName",
        "CLSID_D3D12Debug",
        "DXGI_FORMAT",
        "IDXGraphicsAnalysis",
        "CreateDXGIFactory",
        "D3D10_NAME",
        "ID3D10Blob",
        "FACILITY_DXGI",
        "UINT",
    ];
    let (common, graphics, eleven, twelve) = (
        Some("direct3d_common"),
        Some("directx_graphics_infrastructure"),
        Some("direct3d_11"),
        Some("direct3d_12"),
    );
    assert_eq!(
        names.map(api_of),
        [
            eleven, eleven, twelve, common, common, common, twelve, graphics, graphics, graphics,
            None, None, None, None
        ]
    );
}

/// What the headers declare here of the part Direct3D's versions share: one thing in each list that its crate has, and one it has not.
const OF_COMMON: &str = r#"
#define D3D_FL9_1_REQ_TEXTURE1D_U_DIMENSION ( 2048 )
#define D3D_MORE ( 1 )
typedef enum D3D_FEATURE_LEVEL { D3D_FEATURE_LEVEL_9_1 = 0x9100, D3D_FEATURE_LEVEL_MORE } D3D_FEATURE_LEVEL;
typedef enum D3D11_NAME { D3D_OF_ANOTHER } D3D11_NAME;
typedef struct D3D_SHADER_MACRO { int Name; int Definition : 2; int More; } D3D_SHADER_MACRO;
typedef struct D3DVECTOR { float x[3]; } D3DVECTOR;
typedef struct D3DMORE { D3DVECTOR one; struct { D3D_SHADER_MACRO *two; } in; } D3DMORE;
typedef struct D3DHANDLE__ { int unused; } *D3DHANDLE;
typedef struct ID3DBlob { const struct ID3DBlobVtbl *lpVtbl; } ID3DBlob;
struct ID3DBlobVtbl {
    int (*QueryInterface)(ID3DBlob *This);
    void *(*GetBufferPointer)(ID3DBlob *This, D3DMORE *more, D3DHANDLE handle);
    int (*More)(ID3DBlob *This);
};
struct ID3DMoreVtbl { int (*More)(ID3DMore *This); };
struct ID3D12MoreVtbl { int (*More)(ID3D12More *This); };
static const GUID IID_ID3DBlob = {1}, IID_ID3DMore = {2}, WKPDID_D3DDebugObjectName = {3}, WKPDID_D3DMore = {4}, IID_ID3DAlone = {5};
int D3DMade(void);
int D3D12Made(void);
"#;

/// Returns what is told of `text` where the crate's one table has the entries `entries` of ID3DBlob, and it lays out `layouts`.
fn left_out(text: &str, entries: &[&str], layouts: &[Layout<'_>]) -> Vec<String> {
    let rows: Vec<Entry<'_>> = entries
        .iter()
        .map(|entry| ("ID3DBlob", *entry, 0))
        .collect();
    let here = Here {
        aliases: &["component_object_model", "direct3d_common"],
        entries: &[&rows],
        layouts: &[layouts],
    };
    Declared::read(text)
        .left_out(&here)
        .0
        .iter()
        .map(|finding| format!("{} {}", finding.part, finding.place))
        .collect()
}

#[test]
fn what_no_list_has_is_told_by_its_list() {
    let sizes = [0, 0];
    let layouts = [
        ("D3DMORE", sizes, &[("one", 0), ("in", 0)][..]),
        ("D3DVECTOR", sizes, &[("x", 0)]),
    ];
    let mut told = left_out(OF_COMMON, &["ID3DBlob::GetBufferPointer"], &layouts);
    told.sort();
    let expected = [
        "constant D3D_FEATURE_LEVEL_MORE",
        "constant D3D_MORE",
        "entry ID3DBlob::More",
        "export D3DMade",
        "id IID_ID3DAlone",
        "id WKPDID_D3DMore",
        "interface ID3DMore",
        "layout D3D_SHADER_MACRO",
        "length D3DVECTOR::x",
        "structure D3DMORE",
    ];
    assert_eq!(told, expected);
    let layouts = [
        ("D3DMORE", sizes, &[("one", 0)][..]),
        ("D3DVECTOR", sizes, &[]),
        ("D3D_SHADER_MACRO", sizes, &[("Name", 0)]),
    ];
    let mut fields = left_out(
        OF_COMMON,
        &["ID3DBlob::GetBufferPointer", "ID3DBlob::More"],
        &layouts,
    );
    fields.retain(|told| {
        told.starts_with("field") || told.starts_with("layout") || told.starts_with("entry")
    });
    assert_eq!(
        fields,
        [
            "field D3DMORE.in",
            "field D3DVECTOR.x",
            "field D3D_SHADER_MACRO.More"
        ]
    );
}

#[test]
fn an_address_said_to_be_a_number_is_told() {
    let text = |ty: &str| {
        format!(
            "struct ID3D12GraphicsCommandListVtbl {{ void (*SetGraphicsRootConstantBufferView)(ID3D12GraphicsCommandList *This, UINT index, {ty} address); void (*More)({ty} address); }}; struct D3D12_STREAM_OUTPUT_BUFFER_VIEW {{ {ty} BufferLocation; UINT64 SizeInBytes; UINT64 BufferFilledSizeLocation; }};"
        )
    };
    let told = |ty: &str| {
        let entries = [(
            "ID3D12GraphicsCommandList",
            "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView",
            0,
        )];
        let here = Here {
            aliases: &["direct3d_12"],
            entries: &[&entries],
            layouts: &[&[("D3D12_STREAM_OUTPUT_BUFFER_VIEW", [24, 8], &[])]],
        };
        Declared::read(&text(ty))
            .addresses_differing(&here)
            .0
            .iter()
            .map(|finding| format!("{} {}", finding.place, finding.part))
            .collect::<Vec<_>>()
    };
    let filled = "D3D12_STREAM_OUTPUT_BUFFER_VIEW.BufferFilledSizeLocation 1 and 0";
    assert_eq!(told("D3D12_GPU_VIRTUAL_ADDRESS"), [filled]);
    assert_eq!(
        told("UINT64"),
        [
            filled,
            "D3D12_STREAM_OUTPUT_BUFFER_VIEW.BufferLocation 1 and 0",
            "id3d12graphicscommandlist::setgraphicsrootconstantbufferview 1 and 0"
        ]
    );
}

/// Returns what is told of the types `given` for what `text` declares.
fn types(text: &str, entries: &[&str], given: &[(&str, &str)]) -> Vec<String> {
    let rows: Vec<Entry<'_>> = entries
        .iter()
        .map(|entry| ("ID3DBlob", *entry, 0))
        .collect();
    let here = Here {
        aliases: &["direct3d_common", "direct3d_12"],
        entries: &[&rows],
        layouts: &[],
    };
    let given = given
        .iter()
        .map(|(place, ty)| ((*place).to_string(), (*ty).to_string()))
        .collect();
    Declared::read(text)
        .types_differing(&here, &given)
        .0
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_type_that_is_not_the_headers_is_told() {
    let blob = |takes: &str| {
        format!(
            "typedef unsigned int UINT; typedef enum _D3D_NAME {{ A }} D3D_NAME; struct ID3DBlobVtbl {{ UINT (*Get)(ID3DBlob *This, {takes}); }}; int D3D12CreateDevice(D3D_NAME*, UINT level);"
        )
    };
    let told = |takes: &str, get: &str, create: &str| {
        types(
            &blob(takes),
            &["ID3DBlob::Get"],
            &[("ID3DBlob::Get", get), ("D3D12CreateDevice", create)],
        )
    };
    let right = "int,D3D_NAME *, unsigned int";
    assert_eq!(
        told(
            "D3D_NAME name, void **out",
            "UINT,D3D_NAME, void * *",
            right
        ),
        Vec::<String>::new()
    );
    let otherwise = |place: &str, both: &str| {
        format!("{place} {both} are the types it has here and in the header")
    };
    // An enumeration, and a number of as many bits, are two types to the headers.
    assert_eq!(
        told("D3D_NAME name", "UINT,uint32_t", right),
        [otherwise("ID3DBlob::Get.name", "uint32_t and D3D_NAME")]
    );
    assert_eq!(
        told("UINT name", "UINT,D3D_NAME", right),
        [
            otherwise("D3D_NAME", "i32 is not the integer the enumeration is of")
                .replace(" are the types it has here and in the header", ""),
            otherwise("ID3DBlob::Get.name", "D3D_NAME and UINT")
        ]
    );
    assert_eq!(
        told("D3D_NAME name", "D3D_NAME,D3D_NAME", right),
        [
            otherwise("D3D_NAME", "i32 is not the integer the enumeration is of")
                .replace(" are the types it has here and in the header", ""),
            otherwise("ID3DBlob::Get.return", "D3D_NAME and UINT")
        ]
    );
    // Two names of one number are no difference, but an enumeration here that the headers have as a number is one.
    let of_the_export = |told: Vec<String>| {
        told.into_iter()
            .filter(|line| line.starts_with("D3D12"))
            .collect::<Vec<_>>()
    };
    let of_numbers = |ty: &str| {
        of_the_export(types(
            "typedef unsigned int UINT; typedef UINT DWORD; typedef UINT D3D_NAME; int D3D12CreateDevice(UINT level);",
            &[],
            &[("D3D12CreateDevice", ty)],
        ))
    };
    assert_eq!(
        [of_numbers("int,DWORD"), of_numbers("int,D3D_NAME")],
        [
            vec![],
            vec![otherwise("D3D12CreateDevice.level", "D3D_NAME and UINT")]
        ]
    );
    let by_a_tag = |ty: &str| {
        types(
            "typedef enum _D3D_NAME { A } D3D_NAME; int D3D12CreateDevice(enum _D3D_NAME name);",
            &[],
            &[("D3D12CreateDevice", ty)],
        )
    };
    assert_eq!(
        by_a_tag("int,D3D_NAME"),
        Vec::<String>::new(),
        "a tag and its name are one type"
    );
    // What an export takes has no object before it, and is told by its place where it has no name.
    assert_eq!(
        told("D3D_NAME name", "UINT,D3D_NAME", "int,D3D_NAME **,UINT *"),
        [
            otherwise("D3D12CreateDevice.1", "D3D_NAME ** and D3D_NAME *"),
            otherwise("D3D12CreateDevice.level", "UINT * and UINT")
        ]
    );
    // A field, by its path; and one no type is given for.
    let field = |ty: &str| {
        types(
            "typedef float FLOAT; struct D3DVECTOR { FLOAT x; };",
            &[],
            &[("D3DVECTOR.x", ty)],
        )
    };
    assert_eq!(
        [field("float"), field("double")],
        [vec![], vec![otherwise("D3DVECTOR.x", "double and FLOAT")]]
    );
    assert_eq!(
        types("struct D3DVECTOR { float x; };", &[], &[]),
        [otherwise("D3DVECTOR.x", " and float")]
    );
}

/// Returns what is told of the order of the fields of the structures of Direct3D's common crate, with the header `text`.
fn orders(text: &str) -> Vec<String> {
    let here = Here {
        aliases: &["direct3d_common"],
        entries: &[],
        layouts: &[],
    };
    Declared::read(text)
        .orders_differing(&here)
        .0
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn fields_in_another_order_than_the_headers_are_told() {
    // D3D_SHADER_MACRO is Name, then Definition (https://learn.microsoft.com/windows/win32/api/d3dcommon/ns-d3dcommon-d3d_shader_macro).
    let macro_of = |fields: &str| orders(&format!("struct D3D_SHADER_MACRO {{ {fields} }};"));
    assert_eq!(
        macro_of("char *Name; char *Definition;"),
        Vec::<String>::new()
    );
    assert_eq!(
        macro_of("char *Definition; char *Name;"),
        ["D3D_SHADER_MACRO are its fields in the order they stand here and in the header"]
    );
    // A field one side alone has is no order: which there are is held by the lists.
    assert_eq!(
        [
            macro_of("int Before; char *Name; int Between; char *Definition;"),
            macro_of("char *Name;")
        ],
        [Vec::<String>::new(), Vec::new()]
    );
}

#[test]
fn what_is_declared_otherwise_is_said_of_the_suites_it_names() {
    // A structure only refused methods take is left out of the layouts of DXGI's suite, and a set of flags the headers pass as a number
    // is of another type there; a suite exceptions.rs names nothing of is told of neither.
    let of = |alias: &str| super::super::exceptions::declared_otherwise(alias);
    let said = [
        ("SECURITY_ATTRIBUTES", "layout", Said::LeftOut),
        (
            "CreateDXGIFactory2.flags",
            "DXGI_CREATE_FACTORY_FLAGS and UINT",
            Said::TypeOtherwise,
        ),
    ];
    assert_eq!(
        said.map(|one| of("directx_graphics_infrastructure").contains(&one)),
        [true, true]
    );
    assert_eq!(of("of_no_api"), Vec::new());
    let is_of_another_type = super::super::exceptions::is_of_another_type;
    assert_eq!(
        ["IDXGISurface::Map.flags", "RECT.left"].map(is_of_another_type),
        [true, false]
    );
}
