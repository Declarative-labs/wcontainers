//! The cache file: it round-trips, merges by union in either order, loads every
//! whole entry before a cut or a damaged entry, and a damaged record decodes without a panic. Cuts and
//! damage are seeded: `WCONTAINERS_CACHE_SEED` (default 1), `WCONTAINERS_CACHE_CUTS` (how many places,
//! default 10) and `WCONTAINERS_CACHE_DAMAGES` (damaged copies of each record, default 20).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use wcontainers_gpu::{
    format::Format, reflect::DrawBaseSource, reflect::Interpolation, reflect::LinkedValues,
    reflect::SlotKind, reflect::TargetInShader, reflect::TexelBufferRoute, reflect::VariantFlags,
    reflect::VariantKey, reflect::ViewComponent, resource::CompareFn, state::DepthStencilDesc,
    state::Topology, state::VertexFormat,
};
use wcontainers_gpu_conformance::{apart_by_field, keys::Apart};
use wcontainers_shaders::cache::{self, Cache, Kind, LoadError};
use wcontainers_shaders::{ConvertError, Converted, Source, refusal};

fn number(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .map(|v| {
            v.parse()
                .unwrap_or_else(|_| panic!("{name} is not a number"))
        })
        .unwrap_or(default)
}

fn own(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/own")
            .join(name),
    )
    .unwrap()
}

/// Every entry as a map, the form two caches holding the same entries share.
fn contents(c: &Cache) -> BTreeMap<(u8, [u8; 32]), Vec<u8>> {
    c.entries()
        .map(|(k, key, p)| ((k, key), p.to_vec()))
        .collect()
}

fn key(n: u8) -> [u8; 32] {
    *blake3::hash(&[n]).as_bytes()
}

/// Every kind of entry.
const KINDS: [Kind; 3] = [Kind::Combination, Kind::Shader, Kind::Views];

/// A cache of `n` entries of every kind in turn, with payloads of varied length, from `first` on.
fn made(first: u8, n: u8) -> Cache {
    let mut c = Cache::default();
    for i in first..first + n {
        let payload: Vec<u8> = (0..u32::from(i) * 7 % 50).map(|b| b as u8 ^ i).collect();
        assert!(
            !c.insert(KINDS[usize::from(i) % KINDS.len()], key(i), &payload)
                .is_empty()
        );
    }
    c
}

#[test]
fn converted_shaders_round_trip_through_the_file() {
    let mut c = Cache::default();
    let mut appended = c.bytes().to_vec();
    let mut keys = Vec::new();
    for name in [
        "vs_transform.dxbc",
        "ps_textured.dxbc",
        "ps_negate.dxil",
        "vs_carry.dxil",
    ] {
        let bytes = own(name);
        let source = if name.ends_with("dxil") {
            Source::Dxil(&bytes)
        } else {
            Source::Dxbc(&bytes)
        };
        let variant = VariantKey::default();
        let (converted, added) = cache::convert_cached(&mut c, source, &variant, None).unwrap();
        assert!(!added.is_empty(), "{name}: a first conversion is recorded");
        appended.extend_from_slice(&added);
        let key = cache::shader_key(source, &variant);
        assert_eq!(converted.modules[0].key, key, "{name}");
        // Again: from the cache, nothing appended, the same record.
        let (again, added) = cache::convert_cached(&mut c, source, &variant, None).unwrap();
        assert!(added.is_empty(), "{name}");
        assert_eq!(cache::encode(&again), cache::encode(&converted), "{name}");
        assert_eq!(again.reflection, converted.reflection, "{name}");
        let keys_of = |c: &Converted| c.modules.iter().map(|m| m.key).collect::<Vec<_>>();
        assert_eq!(keys_of(&again), keys_of(&converted), "{name}");
        // What was validated of each module is of that module.
        let known = |c: &Converted| {
            format!(
                "{:?}",
                c.modules.iter().map(|m| &m.info).collect::<Vec<_>>()
            )
        };
        assert_eq!(known(&again), known(&converted), "{name}");
        // A root signature is refused although the program is in the cache.
        let refused = cache::convert_cached(&mut c, source, &variant, Some(&[])).err();
        let layout = ConvertError::Unsupported(refusal::ROOT_SIGNATURE_LAYOUT);
        assert_eq!(refused, Some(layout), "{name}");
        keys.push((name, key, cache::encode(&converted)));
    }
    // What a host appended to its file is the file.
    assert_eq!(appended, c.bytes());
    let (loaded, dropped) = Cache::load(c.bytes().to_vec()).unwrap();
    assert_eq!(dropped, 0);
    assert_eq!(loaded.bytes(), c.bytes());
    assert_eq!(loaded.len(), 4);
    for (name, key, record) in keys {
        let payload = loaded.get(Kind::Shader, &key).expect(name);
        assert_eq!(payload, record.as_slice(), "{name}");
        let decoded = cache::decode(key, payload).unwrap();
        assert_eq!(cache::encode(&decoded), record, "{name}");
    }
}

#[test]
fn caches_merge_by_union_in_either_order() {
    let (a, b) = (made(0, 12), made(8, 12));
    let mut ab = a.clone();
    ab.merge(&b);
    let mut ba = b.clone();
    ba.merge(&a);
    assert_eq!(contents(&ab), contents(&ba));
    assert_eq!(ab.len(), 20);
    let mut union = contents(&a);
    union.extend(contents(&b));
    assert_eq!(contents(&ab), union);
    assert_eq!((ab.disagreements(), ba.disagreements()), (0, 0));
    // A merged file reads back as itself.
    let (loaded, dropped) = Cache::load(ab.bytes().to_vec()).unwrap();
    assert_eq!((contents(&loaded), dropped), (contents(&ab), 0));
    // Merging is idempotent.
    let mut again = ab.clone();
    again.merge(&ba);
    assert_eq!(again.bytes(), ab.bytes());
}

/// An entry a file holds twice is one entry, and disagrees with nothing.
#[test]
fn an_entry_a_file_holds_twice_is_one() {
    let once = made(0, 4);
    let mut bytes = once.bytes().to_vec();
    bytes.extend_from_slice(&once.bytes()[16..]);
    let (loaded, dropped) = Cache::load(bytes).unwrap();
    assert_eq!((loaded.disagreements(), dropped), (0, 0));
    assert_eq!(contents(&loaded), contents(&once));
}

#[test]
fn a_disagreeing_payload_is_counted_and_the_first_kept() {
    let mut a = made(0, 4);
    let mut b = Cache::default();
    b.insert(Kind::Shader, key(1), b"other");
    a.merge(&b);
    assert_eq!(a.disagreements(), 1);
    assert_ne!(a.get(Kind::Shader, &key(1)), Some(&b"other"[..]));
    // Within one file, as appends of two writers would leave it.
    let mut bytes = made(0, 4).bytes().to_vec();
    bytes.extend_from_slice(&b.bytes()[16..]);
    let (loaded, dropped) = Cache::load(bytes).unwrap();
    assert_eq!((loaded.disagreements(), dropped, loaded.len()), (1, 0, 4));
}

#[test]
fn a_cut_file_keeps_every_whole_entry_before_the_cut() {
    let seed = number("WCONTAINERS_CACHE_SEED", 1);
    let cuts = number("WCONTAINERS_CACHE_CUTS", 10);
    let full = made(0, 30);
    let bytes = full.bytes().to_vec();
    // Where each entry ends, in file order.
    let mut ends = Vec::new();
    let mut so_far = Cache::default();
    for (kind, key, payload) in full.entries() {
        let kind = KINDS.into_iter().find(|&k| k as u8 == kind).unwrap();
        so_far.insert(kind, key, payload);
        ends.push(so_far.bytes().len());
    }
    let header = Cache::default().bytes().len();
    // A file cut inside its header is an empty cache, the cut bytes dropped.
    for at in 0..header {
        let (c, dropped) = Cache::load(bytes[..at].to_vec()).unwrap();
        assert_eq!(
            (c.len(), dropped, c.bytes()),
            (0, at, Cache::default().bytes())
        );
    }
    let mut rng = fastrand::Rng::with_seed(seed);
    for cut in 0..cuts {
        let at = rng.usize(header..bytes.len());
        let (mut c, dropped) = Cache::load(bytes[..at].to_vec()).unwrap();
        let whole = ends.iter().filter(|&&e| e <= at).count();
        let kept = ends[..whole].last().copied().unwrap_or(header);
        eprintln!(
            "seed {seed} cut {cut}: at {at} of {}, {whole} entries kept",
            bytes.len()
        );
        assert_eq!(c.len(), whole, "seed {seed} cut {cut} at {at}");
        assert_eq!(dropped, at - kept, "seed {seed} cut {cut} at {at}");
        assert_eq!(c.bytes(), &bytes[..kept], "seed {seed} cut {cut} at {at}");
        // Appending after a cut gives a file that loads whole.
        c.insert(Kind::Shader, key(200), b"after the cut");
        let (again, dropped) = Cache::load(c.bytes().to_vec()).unwrap();
        assert_eq!((again.len(), dropped), (whole + 1, 0));
    }
    // A damaged byte inside an entry ends the file there.
    let mut damaged = bytes.clone();
    damaged[ends[9] + 50] ^= 1;
    let (c, dropped) = Cache::load(damaged).unwrap();
    assert_eq!((c.len(), dropped), (10, bytes.len() - ends[9]));
}

/// Each seeded damaged copy of the record of every own shader that converts (a record whose bytes
/// were changed after its checksum was made: a foreign or damaged file), given to `decode` with its
/// name and case. `WCONTAINERS_CACHE_SEED`, `WCONTAINERS_CACHE_DAMAGES` copies of each.
fn damaged_records(mut decode: impl FnMut(&str, u64, &[u8]) -> bool) {
    let seed = number("WCONTAINERS_CACHE_SEED", 1);
    let damages = number("WCONTAINERS_CACHE_DAMAGES", 20);
    let most_bytes_changed = 4;
    let mut rng = fastrand::Rng::with_seed(seed);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".dxbc") || n.ends_with(".dxil"))
        .collect();
    names.sort();
    let (mut records, mut decoded, mut refused) = (0, 0, 0);
    for name in &names {
        let bytes = own(name);
        let source = if name.ends_with("dxil") {
            Source::Dxil(&bytes)
        } else {
            Source::Dxbc(&bytes)
        };
        let Ok(converted) = wcontainers_shaders::convert(source, &VariantKey::default(), None)
        else {
            continue;
        };
        records += 1;
        let record = cache::encode(&converted);
        for case in 0..damages {
            let mut damaged = record.clone();
            for _ in 0..rng.usize(1..=most_bytes_changed) {
                let at = rng.usize(0..damaged.len());
                damaged[at] = rng.u8(..);
            }
            if decode(name, case, &damaged) {
                decoded += 1;
            } else {
                refused += 1;
            }
        }
    }
    eprintln!(
        "seed {seed}: {records} records x {damages} damaged copies: {decoded} decoded, {refused} refused"
    );
}

/// A damaged record decodes to a conversion or an error, never a panic that reaches the caller.
#[test]
fn damaged_records_decode_to_a_conversion_or_an_error() {
    damaged_records(|name, case, damaged| {
        std::panic::catch_unwind(|| cache::decode(key(0), damaged))
            .unwrap_or_else(|_| panic!("{name} case {case}: decode panicked"))
            .is_ok()
    });
}

thread_local! {
    /// Where each panic on this thread was raised, contained or not.
    static PANICS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// A damaged record decodes without any panic, even one the conversion contains: where panics abort
/// (WebAssembly) a panic ends the instance. Every damaged copy is decoded; the failure lists each
/// case that panicked and how often each place panicked.
#[test]
fn damaged_records_decode_without_a_panic() {
    std::panic::set_hook(Box::new(|info| {
        let at = info.location().map_or_else(String::new, |l| l.to_string());
        PANICS.with_borrow_mut(|p| p.push(at));
    }));
    let mut cases = Vec::new();
    let mut places = BTreeMap::<String, usize>::new();
    damaged_records(|name, case, damaged| {
        let result = cache::decode(key(0), damaged);
        for at in PANICS.take() {
            cases.push(format!("{name} case {case} at {at}"));
            *places.entry(at).or_default() += 1;
        }
        result.is_ok()
    });
    let _ = std::panic::take_hook();
    assert!(
        cases.is_empty(),
        "{} decodes panicked, by place {places:?}; first {:?}",
        cases.len(),
        &cases[..cases.len().min(20)]
    );
}

#[test]
fn other_files_are_not_read_as_caches() {
    assert_eq!(
        Cache::load(b"not a cache file".to_vec()).unwrap_err(),
        LoadError::NotACache
    );
    let mut bytes = Cache::default().bytes().to_vec();
    let other = cache::VERSION + 1;
    bytes[cache::MAGIC.len()..][..size_of::<u16>()].copy_from_slice(&other.to_le_bytes());
    assert_eq!(Cache::load(bytes).unwrap_err(), LoadError::Version(other));
    let (c, dropped) = Cache::load(Vec::new()).unwrap();
    assert_eq!(
        (c.len(), dropped, c.bytes()),
        (0, 0, Cache::default().bytes())
    );
}

/// A front's state combination, in part: a block, the targets, the topology and the program's
/// shader keys.
#[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Tuple {
    depth_stencil: DepthStencilDesc,
    targets: Vec<Format>,
    topology: Topology,
    shaders: Vec<([u8; 32], VariantKey)>,
}

#[test]
fn state_combinations_are_recorded_once_and_read_back() {
    let tuple = |compare| Tuple {
        depth_stencil: DepthStencilDesc {
            depth_compare: Some(compare),
            depth_write: true,
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        },
        targets: vec![Format::Rgba8Unorm],
        topology: Topology::TriangleList,
        shaders: vec![(key(1), VariantKey::default())],
    };
    let mut c = made(0, 3);
    assert!(!cache::record_combination(&mut c, &tuple(CompareFn::Less)).is_empty());
    assert!(cache::record_combination(&mut c, &tuple(CompareFn::Less)).is_empty());
    assert!(!cache::record_combination(&mut c, &tuple(CompareFn::Always)).is_empty());
    let (loaded, _) = Cache::load(c.bytes().to_vec()).unwrap();
    let read: Vec<Tuple> = cache::combinations(&loaded).collect();
    assert_eq!(read, [tuple(CompareFn::Less), tuple(CompareFn::Always)]);
}

/// A recorded conversion is what the file holds, not made again: here under the key of bytes that are no shader.
#[test]
fn a_recorded_conversion_is_not_converted_again() {
    let (bytes, variant) = (own("ps_negate.dxil"), VariantKey::default());
    let mut c = Cache::default();
    let (converted, _) =
        cache::convert_cached(&mut c, Source::Dxil(&bytes), &variant, None).unwrap();
    let source = Source::Dxbc(b"no shader");
    assert!(cache::convert_cached(&mut c, source, &variant, None).is_err());
    let record = cache::encode(&converted);
    c.insert(Kind::Shader, cache::shader_key(source, &variant), &record);
    let (read, appended) = cache::convert_cached(&mut c, source, &variant, None).unwrap();
    assert_eq!((cache::encode(&read), appended), (record, Vec::new()));
}

/// A file shorter than the header is an empty cache only where it is the start of one, and the
/// header alone is an empty cache with nothing dropped; an entry makes a cache not empty.
#[test]
fn a_short_file_is_empty_only_where_it_starts_a_cache() {
    assert_eq!(
        Cache::load(vec![0xff, 0xfe, 0xfd]).unwrap_err(),
        LoadError::NotACache
    );
    // The magic, format version 1 and four reserved zeros.
    let header = Cache::default().bytes().to_vec();
    assert_eq!(header, b"WCGPUCACHE\x01\0\0\0\0\0");
    let (mut c, dropped) = Cache::load(header.clone()).unwrap();
    assert_eq!((c.bytes(), dropped, c.is_empty()), (&header[..], 0, true));
    c.insert(Kind::Shader, [1; 32], b"payload");
    assert!(!c.is_empty());
}

/// Each error of the shaders crate says when it happens: a cache file of another format version names
/// that version and this crate's, 1; a container that does not hold together, a conversion the
/// converter or naga refused, and a stage-helper refusal each name their reason.
#[test]
fn each_error_says_why() {
    use wcontainers_gpu::error::GpuError;
    use wcontainers_shaders::ConvertError;
    use wcontainers_shaders::container::Malformed;
    use wcontainers_shaders::stage::StageError;
    let texts = [
        (
            LoadError::NotACache.to_string(),
            "the file does not start with a cache's header",
        ),
        (
            LoadError::Version(7).to_string(),
            "the file is a cache of format version 7, not 1",
        ),
        (
            Malformed.to_string(),
            "the bytes do not hold together as a container, a signature or a program",
        ),
        (
            ConvertError::Rejected("r".into()).to_string(),
            "the converter refused the bytecode: r",
        ),
        (
            ConvertError::Unsupported("u").to_string(),
            "the shader uses what this conversion does not provide yet: u",
        ),
        (
            ConvertError::Reader("s".into()).to_string(),
            "naga's SPIR-V reader cannot read the converted module: s",
        ),
        (
            ConvertError::Malformed("m".into()).to_string(),
            "the converter's output is not what this crate understands: m",
        ),
        (
            ConvertError::Invalid("v".into()).to_string(),
            "the converted module failed naga's validation: v",
        ),
        (
            StageError::Convert(ConvertError::Unsupported("u")).to_string(),
            "the shader did not convert: the shader uses what this conversion does not provide yet: u",
        ),
        (
            StageError::Gpu(GpuError::DeviceLost).to_string(),
            "the graphics back end refused a call: the device is lost",
        ),
        (
            StageError::Unsupported("x").to_string(),
            "the stage helper does not provide this yet: x",
        ),
        (
            StageError::TopologyMismatch.to_string(),
            "the draw's topology does not give the shader's input primitive",
        ),
        (
            StageError::Declaration.to_string(),
            "a stream output declaration names an output the shader does not write, or does not fit its stride",
        ),
    ];
    for (text, want) in texts {
        assert_eq!(text, want);
    }
}

/// The content key names the kind of the source bytes beside them: the same bytes as DXBC, DXIL
/// and SPIR-V are three sources, converted apart, with three keys.
#[test]
fn the_same_bytes_of_three_kinds_have_three_keys() {
    let words = [0x0723_0203u32, 1, 2, 3];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let variant = wcontainers_gpu::reflect::VariantKey::default();
    let keys: std::collections::BTreeSet<_> = [
        cache::shader_key(Source::Dxbc(&bytes), &variant),
        cache::shader_key(Source::Dxil(&bytes), &variant),
        cache::shader_key(Source::SpirV(&words), &variant),
    ]
    .into_iter()
    .collect();
    assert_eq!(keys.len(), 3);
}

/// These tests, which name the parts of a variant.
struct Own;

apart_by_field! {
    [Own] VariantKey: flags filter_in_shader border_in_shader mirror_once_in_shader lod_bias constants_as_storage constants_as_texture
        pulled storage_formats texel_buffers texel_formats storage_packed texels_through_buffer decoded targets_in_shader
        min_lod_clamped texture_layers swizzled draw_base output_interpolation linked samples layout register_ranges;
}

/// One program converted through one cache for variants unlike in one part alone, down to the last, is found again by each alone: every
/// one is the conversion that variant gives with no cache, and has an entry of its own. A variant the conversion refuses is refused
/// through the cache as well, and has none.
#[test]
fn a_program_is_found_again_by_every_part_of_its_variant() {
    use ViewComponent::{A, B, G, R};
    let changes: [(&str, fn(&mut VariantKey)); 24] = [
        ("flags", |v| v.flags = VariantFlags::TEXTURE_INFO),
        ("filter_in_shader", |v| v.filter_in_shader = 1),
        ("border_in_shader", |v| v.border_in_shader = 1),
        ("mirror_once_in_shader", |v| v.mirror_once_in_shader = 1),
        ("lod_bias", |v| v.lod_bias = 1),
        ("constants_as_storage", |v| v.constants_as_storage = 1),
        ("constants_as_texture", |v| v.constants_as_texture = 1),
        ("pulled", |v| v.pulled = vec![(3, VertexFormat::Float32x1)]),
        ("storage_formats", |v| {
            v.storage_formats = vec![(0, Format::R32Float)]
        }),
        ("texel_buffers", |v| {
            v.texel_buffers = TexelBufferRoute::Storage
        }),
        ("texel_formats", |v| {
            v.texel_formats = vec![(0, Format::R32Float)]
        }),
        ("storage_packed", |v| v.storage_packed = 1),
        ("texels_through_buffer", |v| v.texels_through_buffer = 1),
        ("decoded", |v| v.decoded = vec![(0, Format::Rgba16Unorm)]),
        ("targets_in_shader", |v| {
            v.targets_in_shader = vec![TargetInShader {
                target: 0,
                format: Format::Rgba16Unorm,
                combine: false,
            }]
        }),
        ("min_lod_clamped", |v| v.min_lod_clamped = 1),
        ("texture_layers", |v| v.texture_layers = vec![(1, 2)]),
        ("swizzled", |v| v.swizzled = vec![(0, [B, G, R, A])]),
        ("draw_base", |v| v.draw_base = DrawBaseSource::Helpers),
        ("output_interpolation", |v| {
            v.output_interpolation = vec![(5, Interpolation::Flat)]
        }),
        ("linked", |v| {
            v.linked = LinkedValues {
                location: 6,
                clip_distances: 0,
            }
        }),
        ("samples", |v| v.samples = 4),
        ("layout", |v| v.layout = [1; 32]),
        ("register_ranges", |v| {
            v.register_ranges = vec![(SlotKind::Texture, 0, 0..4)]
        }),
    ];
    let named: Vec<String> = changes.iter().map(|(name, _)| (*name).into()).collect();
    assert_eq!(<VariantKey as Apart<Own>>::parts(), named);
    let bytes = own("ps_textured.dxbc");
    let source = Source::Dxbc(&bytes);
    let fresh = |variant: &VariantKey| wcontainers_shaders::convert(source, variant, None);
    let mut c = Cache::default();
    let base = VariantKey::default();
    let first = cache::encode(&fresh(&base).unwrap());
    let mut refused = Vec::new();
    for (name, change) in changes {
        let mut variant = base.clone();
        change(&mut variant);
        let unlike = Apart::<Own>::apart(&base, &variant);
        assert_eq!(unlike, [name.to_string()].into(), "{name}");
        refused.extend(fresh(&variant).is_err().then_some(name));
        for (variant, want) in [
            (&base, Ok(first.clone())),
            (&variant, fresh(&variant).map(|w| cache::encode(&w))),
        ] {
            for _ in 0..2 {
                let found = cache::convert_cached(&mut c, source, variant, None);
                assert_eq!(found.map(|(got, _)| cache::encode(&got)), want, "{name}");
            }
        }
    }
    // Every one that is not refused has its entry beside the first.
    assert_eq!(refused, ["storage_packed", "layout"]);
    assert_eq!(c.len(), 1 + changes.len() - refused.len());
}

/// The BLAKE3 hash of `parts`, one after another.
fn hash(parts: &[&[u8]]) -> [u8; 32] {
    *blake3::hash(&parts.concat()).as_bytes()
}

/// `bytes` after how many they are, seven bits a byte from the lowest, as postcard writes a slice.
fn counted(bytes: &[u8]) -> Vec<u8> {
    let (mut length, mut out) = (bytes.len(), Vec::new());
    while length > 0x7f {
        out.push(length as u8 | 0x80);
        length >>= 7;
    }
    out.push(length as u8);
    out.extend_from_slice(bytes);
    out
}

/// Each content key is the hash of all that decides the entry: the kind of the source, its bytes, the converters' version
/// and the variant; of a module after the first, the conversion's key and the module's number; of the views a container
/// declares, its bytes and the version; of a combination, its record. So a file another version wrote gives none of its
/// entries.
#[test]
fn each_content_key_is_the_hash_of_all_that_decides_its_entry() {
    let bytes = own("gs_adjacent.dxbc");
    let version = counted(wcontainers_shaders::CONVERTER_VERSION.as_bytes());
    let variants = [
        VariantKey::default(),
        VariantKey {
            flags: wcontainers_gpu::reflect::VariantFlags::CLIP_DISTANCE,
            ..VariantKey::default()
        },
    ];
    let words = [0x0723_0203u32, 1, 2, 3];
    let word_bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    for variant in &variants {
        let changed = postcard::to_allocvec(variant).unwrap();
        let held = |tag: u8, b: &[u8]| hash(&[&[tag], &counted(b), &version, &changed]);
        let keys = [
            (Source::Dxbc(&bytes), held(0, &bytes)),
            (Source::Dxil(&bytes), held(1, &bytes)),
            (Source::SpirV(&words), held(2, &word_bytes)),
        ];
        for (source, want) in keys {
            assert_eq!(cache::shader_key(source, variant), want, "{variant:?}");
        }
        assert_eq!(cache::rewritten_key(&[7; 32], variant), held(3, &[7; 32]));
    }
    assert_eq!(
        cache::views_key(&bytes),
        hash(&[&counted(&bytes), &version])
    );

    let source = Source::Dxbc(&bytes);
    let made = wcontainers_shaders::convert(source, &variants[0], None).unwrap();
    let own = cache::shader_key(source, &variants[0]);
    let keys: Vec<_> = made.modules.iter().map(|m| m.key).collect();
    assert_eq!(keys, [own, hash(&[&own, &1u32.to_le_bytes()])]);

    let mut c = Cache::default();
    let combination = (7u32, "a combination");
    cache::record_combination(&mut c, &combination);
    let record = postcard::to_allocvec(&combination).unwrap();
    let key = hash(&[&record]);
    assert_eq!(c.get(Kind::Combination, &key), Some(&record[..]));
}
