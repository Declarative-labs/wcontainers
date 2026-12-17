//! The C layout of every record, as the glue will lay it out, written as compile-time assertions against the
//! headers a C compiler has (MinGW's, through zig), so that a wrong size or offset fails to compile.

use std::fmt::Write as _;
use std::path::Path;

use windows_metadata::Type;
use windows_metadata::reader::TypeIndex;

use crate::api::Api;
use crate::metadata::{self, Namespaces, Record, RecordKind};

/// Pointers, handles and interface pointers on the 64-bit Windows targets the glue is built for.
const POINTER: (u64, u64) = (8, 8);
const GUID: (u64, u64) = (16, 4);
/// The metadata's namespace and name of guiddef.h's `GUID`.
const GUID_NAME: (&str, &str) = ("System", "Guid");

/// The headers the assertions are compiled against, each only where the compiler has it.
const HEADERS: &[&str] = &[
    "windows.h",
    "d3dcommon.h",
    "dxgi1_6.h",
    "dxgidebug.h",
    "d3d11_4.h",
    "d3d11sdklayers.h",
    "d3d11shader.h",
    "d3d11shadertracing.h",
    "d3d12.h",
    "d3d12sdklayers.h",
];

fn primitive(ty: &Type) -> Option<(u64, u64)> {
    Some(match ty {
        Type::Bool | Type::I8 | Type::U8 => (1, 1),
        Type::Char | Type::I16 | Type::U16 => (2, 2),
        Type::I32 | Type::U32 | Type::F32 => (4, 4),
        Type::I64 | Type::U64 | Type::F64 => (8, 8),
        Type::ISize | Type::USize => POINTER,
        _ => return None,
    })
}

fn round_up(value: u64, align: u64) -> u64 {
    value.div_ceil(align) * align
}

pub(crate) struct Layouts<'a> {
    pub(crate) read: &'a Namespaces,
}

impl Layouts<'_> {
    pub(crate) fn of_type(&self, ty: &Type, outer: &Record) -> Option<(u64, u64)> {
        if let Some(layout) = primitive(ty) {
            return Some(layout);
        }
        match ty {
            Type::PtrConst(..) | Type::PtrMut(..) => Some(POINTER),
            Type::ArrayFixed(inner, length) => {
                let (size, align) = self.of_type(inner, outer)?;
                Some((size * u64::try_from(*length).ok()?, align))
            }
            Type::Name(name) if name.namespace.is_empty() => {
                let nested = outer.nested.iter().find(|nested| nested.name == name.name)?;
                self.of_record(nested)
            }
            Type::Name(name) if (name.namespace.as_str(), name.name.as_str()) == GUID_NAME => Some(GUID),
            Type::Name(name) => {
                let key = (name.namespace.clone(), name.name.clone());
                if self.read.interfaces.contains_key(&key) || name.name == "IUnknown" {
                    return Some(POINTER);
                }
                let record = self.read.records.get(&key)?;
                match record.kind {
                    RecordKind::Enum => primitive(record.underlying.as_ref()?),
                    RecordKind::Delegate => Some(POINTER),
                    _ => self.of_record(record),
                }
            }
            _ => None,
        }
    }

    /// Size and alignment, by C's rules: each field at its alignment (no more than the packing), the whole padded
    /// to the largest; a union is as large as its largest member.
    pub(crate) fn of_record(&self, record: &Record) -> Option<(u64, u64)> {
        let pack = record.packing.map(u64::from);
        let mut size = 0;
        let mut align = 1;
        for field in &record.fields {
            let (field_size, field_align) = self.of_type(&field.ty, record)?;
            let field_align = pack.map_or(field_align, |pack| field_align.min(pack));
            align = align.max(field_align);
            if record.kind == RecordKind::Union {
                size = size.max(field_size);
            } else {
                size = round_up(size, field_align) + field_size;
            }
        }
        Some((round_up(size, align), align))
    }

    /// Every field's offset and size, anonymous members included; none when a field's layout is unknown.
    pub(crate) fn field_places(&self, record: &Record) -> Option<Vec<(u64, u64)>> {
        let pack = record.packing.map(u64::from);
        let mut offset = 0;
        let mut places = Vec::new();
        for field in &record.fields {
            let (field_size, field_align) = self.of_type(&field.ty, record)?;
            let field_align = pack.map_or(field_align, |pack| field_align.min(pack));
            if record.kind == RecordKind::Union {
                places.push((0, field_size));
            } else {
                offset = round_up(offset, field_align);
                places.push((offset, field_size));
                offset += field_size;
            }
        }
        Some(places)
    }

    fn offsets(&self, record: &Record) -> Vec<(String, u64)> {
        let pack = record.packing.map(u64::from);
        let mut offset = 0;
        let mut offsets = Vec::new();
        for field in &record.fields {
            let Some((field_size, field_align)) = self.of_type(&field.ty, record) else { break };
            let field_align = pack.map_or(field_align, |pack| field_align.min(pack));
            offset = round_up(offset, field_align);
            // An anonymous member has no name C code can write.
            let anonymous = matches!(&field.ty, Type::Name(name) if name.namespace.is_empty());
            if !anonymous && !field.name.starts_with('_') {
                offsets.push((field.name.clone(), offset));
            }
            offset += field_size;
        }
        offsets
    }
}

pub fn write_check(index: &TypeIndex, apis: &[&Api], out: &Path, left_out: &[String]) -> Result<usize, String> {
    let namespaces: Vec<&str> = apis
        .iter()
        .flat_map(|api| api.namespaces.iter().chain(api.referenced_namespaces))
        .copied()
        .chain(["Windows.Win32.System.Com"])
        .collect();
    let read = metadata::read(index, &namespaces);
    let layouts = Layouts { read: &read };
    let mut text = String::new();
    let _ = writeln!(text, "// {}\n#define COBJMACROS\n#define WIN32_LEAN_AND_MEAN", crate::emit::HEADER);
    for header in HEADERS {
        let _ = writeln!(text, "#if __has_include(<{header}>)\n#include <{header}>\n#endif");
    }
    text.push_str("#include <stddef.h>\n\n");
    let mut count = 0;
    for ((namespace, name), record) in &read.records {
        let owned = apis.iter().any(|api| api.namespaces.contains(&namespace.as_str()));
        if !owned || left_out.iter().any(|left| left == name) {
            continue;
        }
        if !matches!(record.kind, RecordKind::Struct | RecordKind::Union) {
            continue;
        }
        let Some((size, _)) = layouts.of_record(record) else {
            let _ = writeln!(text, "// {name}: a field of a type whose layout the generator does not know");
            continue;
        };
        let _ = writeln!(text, "_Static_assert(sizeof({name}) == {size}, \"SIZE {name} {size}\");");
        count += 1;
        if record.kind == RecordKind::Struct {
            for (field, offset) in layouts.offsets(record) {
                let _ = writeln!(text, "_Static_assert(offsetof({name}, {field}) == {offset}, \"OFFSET {name}.{field} {offset}\");");
                count += 1;
            }
        }
    }
    std::fs::write(out, text).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(count)
}

/// Sizes and offsets checked against Microsoft's C headers.
///
/// The headers are d3d11.h, d3d12.h and wingdi.h for 64-bit Windows, not the generator's own rules.
#[cfg(test)]
mod against_the_headers {
    use super::Layouts;
    use crate::metadata::{self, Namespaces, Record};

    /// Reads Direct3D 11's and 12's records from the pinned metadata.
    fn read() -> Namespaces {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        metadata::read(&index, &["Windows.Win32.Graphics.Direct3D11", "Windows.Win32.Graphics.Direct3D12", "Windows.Win32.Graphics.Dxgi.Common", "Windows.Win32.Graphics.Direct3D"])
    }

    /// Returns the record of that name in that namespace.
    fn record<'a>(read: &'a Namespaces, namespace: &str, name: &str) -> &'a Record {
        read.records.get(&(namespace.to_string(), name.to_string())).expect("a record of the pinned metadata")
    }

    /// Checks the offsets the layout check asserts, and two sizes.
    ///
    /// Every named field has one (d3d11.h's `D3D11_BUFFER_DESC`, six `UINT`s). A bit-field has none
    /// (`D3D12_RAYTRACING_INSTANCE_DESC`'s four, in two words after the 48 bytes of `Transform`), nor has an anonymous
    /// union (`D3D12_RESOURCE_BARRIER`'s, after `Type` and `Flags`). The last two are 64 and 32 bytes, each aligned to 8.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn offsets_and_sizes_are_those_of_the_headers() {
        let read = read();
        let layouts = Layouts { read: &read };
        let eleven = "Windows.Win32.Graphics.Direct3D11";
        let twelve = "Windows.Win32.Graphics.Direct3D12";
        let named = |record: &Record| layouts.offsets(record);
        let expected = |pairs: &[(&str, u64)]| pairs.iter().map(|(name, offset)| ((*name).to_string(), *offset)).collect::<Vec<(String, u64)>>();
        let buffer = record(&read, eleven, "D3D11_BUFFER_DESC");
        assert_eq!(named(buffer), expected(&[("ByteWidth", 0), ("Usage", 4), ("BindFlags", 8), ("CPUAccessFlags", 12), ("MiscFlags", 16), ("StructureByteStride", 20)]));
        let instance = record(&read, twelve, "D3D12_RAYTRACING_INSTANCE_DESC");
        assert_eq!(named(instance), expected(&[("Transform", 0), ("AccelerationStructure", 56)]));
        let barrier = record(&read, twelve, "D3D12_RESOURCE_BARRIER");
        assert_eq!(named(barrier), expected(&[("Type", 0), ("Flags", 4)]));
        assert_eq!([layouts.of_record(instance), layouts.of_record(barrier)], [Some((64, 8)), Some((32, 8))]);
    }

    /// Checks that a record's packing is kept.
    ///
    /// wingdi.h's `BITMAPFILEHEADER`, packed to 2 (`WORD`, `DWORD`, two `WORD`s, `DWORD`), is 14 bytes aligned to 2, not
    /// the 16 aligned to 4 its fields alone would make; its `DWORD`s sit at 2 and 10, not at 4 and 12.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_packed_record_keeps_its_packing() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let read = metadata::read(&index, &["Windows.Win32.Graphics.Gdi"]);
        let layouts = Layouts { read: &read };
        let header = record(&read, "Windows.Win32.Graphics.Gdi", "BITMAPFILEHEADER");
        assert_eq!(layouts.of_record(header), Some((14, 2)));
        let names = ["bfType", "bfSize", "bfReserved1", "bfReserved2", "bfOffBits"].map(str::to_string);
        assert_eq!(layouts.offsets(header), names.into_iter().zip([0, 2, 6, 8, 10]).collect::<Vec<(String, u64)>>());
        assert_eq!(layouts.field_places(header), Some(vec![(0, 2), (2, 4), (6, 2), (8, 2), (10, 4)]));
    }

    /// Checks that a function pointer is a pointer.
    ///
    /// winuser.h's `WNDCLASSW` holds `WNDPROC lpfnWndProc` after one `UINT`, then two `int`s, five handles and two
    /// strings: 72 bytes aligned to 8, the function pointer at 8.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_function_pointer_is_a_pointer() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let read = metadata::read(&index, &["Windows.Win32.UI.WindowsAndMessaging", crate::emit::FOUNDATION, "Windows.Win32.Graphics.Gdi"]);
        let layouts = Layouts { read: &read };
        let class = record(&read, "Windows.Win32.UI.WindowsAndMessaging", "WNDCLASSW");
        assert_eq!(layouts.of_record(class), Some((72, 8)));
        let names = ["style", "lpfnWndProc", "cbClsExtra", "cbWndExtra", "hInstance", "hIcon", "hCursor", "hbrBackground", "lpszMenuName", "lpszClassName"].map(str::to_string);
        assert_eq!(layouts.offsets(class), names.into_iter().zip([0, 8, 16, 20, 24, 32, 40, 48, 56, 64]).collect::<Vec<(String, u64)>>());
    }

    /// Checks that only `System.Guid` is a GUID and that an `IUnknown` is a pointer.
    ///
    /// guiddef.h makes a GUID 16 bytes aligned to 4; an `IUnknown` is a pointer though its namespace is not read. The
    /// type of d3d11.h's `D3D11_VIDEO_DECODER_DESC::Guid` is a GUID; the same type renamed `Made.Guid` or `System.Made`
    /// names nothing the metadata holds, so it has no layout.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn only_the_system_guid_is_a_guid() {
        let read = read();
        let layouts = Layouts { read: &read };
        let decoder = record(&read, "Windows.Win32.Graphics.Direct3D11", "D3D11_VIDEO_DECODER_DESC");
        let guid = &decoder.fields.iter().find(|field| field.name == "Guid").expect("the field Guid").ty;
        let renamed = |namespace: &str, name: &str| {
            let mut ty = guid.clone();
            if let windows_metadata::Type::Name(type_name) = &mut ty {
                type_name.namespace = namespace.to_string();
                type_name.name = name.to_string();
            }
            ty
        };
        assert_eq!(layouts.of_type(guid, decoder), Some((16, 4)));
        assert_eq!(layouts.of_type(&renamed("Made", "Guid"), decoder), None);
        assert_eq!(layouts.of_type(&renamed("System", "Made"), decoder), None);
        // unknwn.h: an `IUnknown` is met only through a pointer, from whatever namespace the metadata reads.
        assert_eq!(layouts.of_type(&renamed("Windows.Win32.System.Com", "IUnknown"), decoder), Some((8, 8)));
    }
}
