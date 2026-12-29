//! The API's own description, read from Microsoft's Win32 metadata into owned values the generator walks.

use std::collections::BTreeMap;

use windows_metadata::reader::{HasAttributes, TypeCategory, TypeDef, TypeIndex};
use windows_metadata::{FieldAttributes, ParamAttributes, Type, TypeAttributes, Value};

/// The attributes of a parameter or a field, without their `Attribute` suffix.
///
/// It is a list, it is bytes of a stated size, or it is written one reference to an object.
/// (https://github.com/microsoft/win32metadata/blob/main/docs/projections.md)
pub(crate) const ARRAY: &str = "NativeArrayInfo";
pub(crate) const MEMORY_SIZE: &str = "MemorySize";
pub(crate) const COM_OUT_POINTER: &str = "ComOutPtr";
/// The arguments of `ARRAY` and `MEMORY_SIZE`: the parameter, the field or the number that says how long the memory is.
pub(crate) const COUNT_PARAMETER: &str = "CountParamIndex";
pub(crate) const COUNT_FIELD: &str = "CountFieldName";
pub(crate) const COUNT_CONSTANT: &str = "CountConst";
pub(crate) const BYTES_PARAMETER: &str = "BytesParamIndex";
/// The type of a COM method's status.
pub(crate) const STATUS_TYPE: &str = "HRESULT";

/// A value written in the metadata: a constant, or an argument of an attribute.
#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Integer(i128),
    Float(f64),
    Text(String),
    Bool(bool),
}

pub fn literal_of(value: Value) -> Literal {
    match value {
        Value::Bool(value) => Literal::Bool(value),
        Value::U8(value) => Literal::Integer(value.into()),
        Value::I8(value) => Literal::Integer(value.into()),
        Value::U16(value) => Literal::Integer(value.into()),
        Value::I16(value) => Literal::Integer(value.into()),
        Value::U32(value) => Literal::Integer(value.into()),
        Value::I32(value) => Literal::Integer(value.into()),
        Value::U64(value) => Literal::Integer(value.into()),
        Value::I64(value) => Literal::Integer(value.into()),
        Value::F32(value) => Literal::Float(value.into()),
        Value::F64(value) => Literal::Float(value),
        Value::Utf8(value) | Value::Utf16(value) => Literal::Text(value),
        Value::AttributeEnum(_, value) => Literal::Integer(value.into()),
    }
}

/// One custom attribute: its name without the `Attribute` suffix, and its arguments in order.
#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub arguments: Vec<(String, Literal)>,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub is_in: bool,
    pub is_out: bool,
    pub is_optional: bool,
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Debug)]
pub struct Method {
    pub name: String,
    pub return_type: Type,
    pub params: Vec<Param>,
    /// The library a function is exported from; none for an interface's method.
    pub library: Option<String>,
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Debug)]
pub struct Interface {
    pub namespace: String,
    pub name: String,
    pub guid: Option<Guid>,
    pub base: Option<(String, String)>,
    pub methods: Vec<Method>,
    pub attributes: Vec<Attribute>,
}

/// The bytes of a GUID's last part, `Data4`, [as Microsoft documents it](https://learn.microsoft.com/windows/win32/api/guiddef/ns-guiddef-guid).
pub const GUID_TAIL_LENGTH: usize = 8;
/// What the name of every attribute class of the metadata ends with, which an attribute's name here leaves out.
const ATTRIBUTE_SUFFIX: &str = "Attribute";
/// The attribute class marking a structure as a C typedef.
const NATIVE_TYPEDEF_ATTRIBUTE: &str = "NativeTypedefAttribute";
/// The attribute giving an interface's or a constant's GUID, its name without the suffix.
pub(crate) const GUID_ATTRIBUTE: &str = "Guid";
/// The class holding a namespace's constants and functions.
const APIS_CLASS: &str = "Apis";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; GUID_TAIL_LENGTH],
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub constant: Option<Literal>,
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {
    Struct,
    Union,
    Enum,
    /// A C typedef of one value (`HRESULT`, `HWND`), which the metadata writes as a struct of one field.
    Typedef,
    Delegate,
}

#[derive(Clone, Debug)]
pub struct Record {
    pub namespace: String,
    pub name: String,
    pub kind: RecordKind,
    pub fields: Vec<Field>,
    pub nested: Vec<Record>,
    pub attributes: Vec<Attribute>,
    /// An enum's integer type (its `value__` field).
    pub underlying: Option<Type>,
    /// The C packing, where the header sets one (`#pragma pack`).
    pub packing: Option<u16>,
}

/// Every interface, record, constant and function of the namespaces asked for.
#[derive(Debug, Default)]
pub struct Namespaces {
    pub interfaces: BTreeMap<(String, String), Interface>,
    pub records: BTreeMap<(String, String), Record>,
    pub constants: BTreeMap<(String, String), Field>,
    pub functions: BTreeMap<(String, String), Method>,
}

pub fn attribute_named<'a>(attributes: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    attributes.iter().find(|attribute| attribute.name == name)
}

fn attributes_of<'a>(row: &impl HasAttributes<'a>) -> Vec<Attribute> {
    row.attributes()
        .map(|attribute| {
            let full = attribute.ctor().parent().name().to_string();
            let name = full.strip_suffix(ATTRIBUTE_SUFFIX).unwrap_or(&full).to_string();
            Attribute { name, arguments: attribute.value().into_iter().map(|(name, value)| (name, literal_of(value))).collect() }
        })
        .collect()
}

/// Returns the GUID an attribute list gives: its eleven numbers, as Microsoft's GUID structure orders them.
pub fn guid_of(attributes: &[Attribute]) -> Option<Guid> {
    let guid = attribute_named(attributes, GUID_ATTRIBUTE)?;
    let mut words = guid.arguments.iter().map(|(_, value)| value);
    let mut next = || match words.next() {
        Some(Literal::Integer(value)) => Some(*value),
        _ => None,
    };
    let data1 = u32::try_from(next()?).ok()?;
    let data2 = u16::try_from(next()?).ok()?;
    let data3 = u16::try_from(next()?).ok()?;
    let mut data4 = [u8::MIN; GUID_TAIL_LENGTH];
    for byte in &mut data4 {
        *byte = u8::try_from(next()?).ok()?;
    }
    Some(Guid { data1, data2, data3, data4 })
}

fn method_of(def: windows_metadata::reader::MethodDef<'_>) -> Method {
    let signature = def.signature(&[]);
    let mut params: Vec<Param> = Vec::new();
    for param in def.params() {
        let Some(position) = usize::from(param.sequence()).checked_sub(1) else { continue };
        let flags = param.flags();
        params.push(Param {
            name: param.name().to_string(),
            ty: signature.types[position].clone(),
            is_in: flags.contains(ParamAttributes::In),
            is_out: flags.contains(ParamAttributes::Out),
            is_optional: flags.contains(ParamAttributes::Optional),
            attributes: attributes_of(&param),
        });
    }
    Method {
        name: def.name().to_string(),
        return_type: signature.return_type,
        params,
        library: def.impl_map().map(|map| map.import_scope().name().to_string()),
        attributes: attributes_of(&def),
    }
}

fn record_of(index: &TypeIndex, def: TypeDef<'_>, kind: RecordKind) -> Record {
    let underlying = def.fields().find(|field| field.flags().contains(FieldAttributes::SpecialName)).map(|field| field.ty());
    let fields = def
        .fields()
        .filter(|field| !field.flags().contains(FieldAttributes::SpecialName))
        .map(|field| Field {
            name: field.name().to_string(),
            ty: field.ty(),
            constant: field.constant().map(|constant| literal_of(constant.value())),
            attributes: attributes_of(&field),
        })
        .collect();
    let nested = index.nested(def).map(|inner| record_of(index, inner, kind_of(inner).unwrap_or(RecordKind::Struct))).collect();
    Record {
        namespace: def.namespace().to_string(),
        name: def.name().to_string(),
        kind,
        fields,
        nested,
        attributes: attributes_of(&def),
        underlying,
        packing: def.class_layout().map(|layout| layout.packing_size()).filter(|packing| *packing != 0),
    }
}

fn kind_of(def: TypeDef<'_>) -> Option<RecordKind> {
    match def.category() {
        TypeCategory::Enum => Some(RecordKind::Enum),
        TypeCategory::Delegate => Some(RecordKind::Delegate),
        TypeCategory::Struct if def.has_attribute(NATIVE_TYPEDEF_ATTRIBUTE) => Some(RecordKind::Typedef),
        TypeCategory::Struct if def.flags().contains(TypeAttributes::ExplicitLayout) => Some(RecordKind::Union),
        TypeCategory::Struct => Some(RecordKind::Struct),
        _ => None,
    }
}

pub fn read(index: &TypeIndex, namespaces: &[&str]) -> Namespaces {
    let mut read = Namespaces::default();
    for def in index.types() {
        let namespace = def.namespace();
        if !namespaces.contains(&namespace) {
            continue;
        }
        let key = (namespace.to_string(), def.name().to_string());
        if def.name() == APIS_CLASS {
            for field in def.fields() {
                read.constants.insert(
                    (namespace.to_string(), field.name().to_string()),
                    Field {
                        name: field.name().to_string(),
                        ty: field.ty(),
                        constant: field.constant().map(|constant| literal_of(constant.value())),
                        attributes: attributes_of(&field),
                    },
                );
            }
            for method in def.methods() {
                read.functions.insert((namespace.to_string(), method.name().to_string()), method_of(method));
            }
            continue;
        }
        if def.category() == TypeCategory::Interface {
            let attributes = attributes_of(&def);
            let base = def.interface_impls().next().and_then(|base| match base.interface(&[]) {
                Type::Name(name) => Some((name.namespace, name.name)),
                _ => None,
            });
            read.interfaces.insert(
                key,
                Interface {
                    namespace: namespace.to_string(),
                    name: def.name().to_string(),
                    guid: guid_of(&attributes),
                    base,
                    methods: def.methods().map(method_of).collect(),
                    attributes,
                },
            );
            continue;
        }
        if let Some(kind) = kind_of(def) {
            read.records.insert(key, record_of(index, def, kind));
        }
    }
    read
}

/// The parameters of the methods and exports the Direct3D crates carry, held to what Microsoft states of each.
#[cfg(test)]
mod documented_tests {
    use super::{ARRAY, BYTES_PARAMETER, COUNT_CONSTANT, COUNT_PARAMETER, Literal, MEMORY_SIZE, Method, Param, attribute_named, read};
    use windows_metadata::Type;

    /// What Microsoft states of each, one line for each method (the file says from where).
    const STATED: &str = include_str!("../tests/documented-parameters.txt");
    /// What the metadata has otherwise, each with what it has: how the SDK's own header annotates the parameter, which the page leaves out.
    const OTHERWISE: [(&str, &str); 11] = [
        ("ID3D11Device5::CreateFence ppFence", "out optional"),
        ("ID3D11VideoContext::DecryptionBlt pIV", "in out optional"),
        ("ID3D11VideoContext::EncryptionBlt pIV", "in out optional"),
        ("ID3D11VideoContext::VideoProcessorSetOutputTargetRect pRect", "in optional"),
        ("ID3D11VideoContext::VideoProcessorSetStreamDestRect pRect", "in optional"),
        ("ID3D11VideoContext::VideoProcessorSetStreamPalette pEntries", "in optional"),
        ("ID3D11VideoContext::VideoProcessorSetStreamSourceRect pRect", "in optional"),
        ("ID3D11VideoDevice::SetPrivateData pData", "in optional"),
        ("ID3D11VideoDevice::SetPrivateDataInterface pData", "in optional"),
        ("IDXGIFactory7::RegisterAdaptersChangedEvent pdwCookie", "out"),
        ("IDXGIObject::SetPrivateDataInterface pUnknown", "in optional"),
    ];
    /// The memory whose size the metadata leaves out: a line of src/api.rs says it, or the glues refuse the method.
    const OF_NO_SIZE: [&str; 2] = ["ID3D11VideoContext::VideoProcessorSetOutputExtension pData", "ID3D11VideoContext::VideoProcessorSetStreamExtension pData"];

    /// Returns the words that say how `param` is passed, as the file has them.
    fn passed(param: &Param) -> String {
        [(param.is_in, "in"), (param.is_out, "out"), (param.is_optional, "optional")].into_iter().filter(|(is_so, _)| *is_so).map(|(_, word)| word).collect::<Vec<_>>().join(" ")
    }

    /// Returns how many elements, or bytes, the metadata says the memory `param` points at is, as the file has it.
    fn counted(method: &Method, param: &Param) -> Option<String> {
        let of = |attribute: &str, argument: &str| attribute_named(&param.attributes, attribute)?.arguments.iter().find(|(name, _)| name == argument).map(|(_, value)| value.clone());
        let named = |value: Literal| if let Literal::Integer(at) = value { usize::try_from(at).ok().and_then(|at| method.params.get(at)).map(|param| param.name.clone()) } else { None };
        let number = |value: Literal| if let Literal::Integer(number) = value { Some(number.to_string()) } else { None };
        let elements = of(ARRAY, COUNT_PARAMETER).and_then(named).or_else(|| of(ARRAY, COUNT_CONSTANT).and_then(number));
        // (An element of memory of no type is a byte.)
        let is_of_bytes = matches!(&param.ty, Type::PtrMut(inner, 1) | Type::PtrConst(inner, 1) if **inner == Type::Void);
        let elements = elements.map(|count| if is_of_bytes { format!("{count} bytes") } else { count });
        elements.or_else(|| of(MEMORY_SIZE, BYTES_PARAMETER).and_then(named).map(|size| format!("{size} bytes")))
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_parameter_is_passed_as_microsoft_states() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let graphics = ["Direct3D", "Direct3D11", "Direct3D12", "Dxgi"].map(|name| format!("Windows.Win32.Graphics.{name}"));
        let read = read(&index, &graphics.iter().map(String::as_str).collect::<Vec<_>>());
        let method_at = |place: &str| match place.split_once(crate::names::PATH_SEPARATOR) {
            Some((interface, method)) => read.interfaces.values().find(|of| of.name == interface)?.methods.iter().find(|of| of.name == method),
            None => read.functions.values().find(|of| of.name == place),
        };
        let (mut otherwise, mut held) = (Vec::new(), [0; 4]);
        for (place, parameters) in STATED.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.rsplit_once(':')) {
            let method = method_at(place).unwrap_or_else(|| panic!("no {place}"));
            let stated: Vec<&str> = parameters.split(',').map(str::trim).filter(|stated| !stated.is_empty()).collect();
            // (A method no page has has no parameter stated.)
            let names = |names: Vec<&str>| names.iter().map(|name| name.to_lowercase()).collect::<Vec<_>>();
            if !stated.is_empty() && names(method.params.iter().map(|param| param.name.as_str()).collect()) != names(stated.iter().filter_map(|stated| stated.split(' ').next()).collect()) {
                otherwise.push(format!("{place} has {:?}", method.params.iter().map(|param| &param.name).collect::<Vec<_>>()));
            }
            for (param, stated) in method.params.iter().zip(stated) {
                let place = format!("{place} {}", param.name);
                let (words, count) = stated.split_once(' ').map_or("", |(_, words)| words).split_once("of ").map_or_else(|| (stated.split_once(' ').map_or("", |(_, words)| words), None), |(words, count)| (words.trim(), Some(count)));
                // A value is given, whatever the page leaves out; an interface is a pointer.
                let is_an_object = matches!(&param.ty, Type::Name(name) if name.name == "IUnknown" || read.interfaces.contains_key(&(name.namespace.clone(), name.name.clone())));
                let is_a_value = !is_an_object && !matches!(param.ty, Type::PtrMut(..) | Type::PtrConst(..));
                let words = if words == "-" && is_a_value { "in" } else { words };
                let other = OTHERWISE.iter().find(|(of, _)| *of == place).map(|(_, words)| *words);
                held[0] += usize::from(words != "-");
                held[1] += usize::from(other.is_some_and(|other| other != words));
                if words != "-" && passed(param) != other.unwrap_or(words) {
                    otherwise.push(format!("{place} is {}, stated {words}", passed(param)));
                }
                if let Some(count) = count {
                    held[2] += 1;
                    if OF_NO_SIZE.contains(&place.as_str()) && counted(method, param).is_none() {
                        held[3] += 1;
                        continue;
                    }
                    if counted(method, param).is_none_or(|counted| !counted.eq_ignore_ascii_case(count)) {
                        otherwise.push(format!("{place} is of {:?}, stated {count}", counted(method, param)));
                    }
                }
            }
        }
        assert_eq!(otherwise, Vec::<String>::new());
        assert_eq!(held, [1816, OTHERWISE.len(), 238, OF_NO_SIZE.len()], "how many are stated: how they are passed and of what count, and what the metadata has otherwise of each");
    }
}
