//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what C reads by a documented name, held to what an implementation received, on calls made up here.

use super::super::said::told;
use super::*;

const PLACE: &str = "ID3D12Device::Draw";

/// The structures of the calls made up here.
const STRUCTURES: &str = "/// A C union of `x`.
pub struct DescAnonymous { pub wide: u64, pub narrow: u32 }
pub struct Desc { pub format: enumerations::Format, pub first_2d: f32, pub anonymous: DescAnonymous }
pub struct Bytes { pub shader_bytecode: Vec<u8> }
pub struct Descriptor<'a, A> { pub heap: &'a <A as Direct3D12>::Heap, pub index: u32 }
pub struct Format(pub i32);";

/// Returns the lines of a call of `PLACE` with the `arguments`, which answers `answer` and of which C notes `notes`.
fn lines(arguments: &str, answer: &str, notes: &[&str]) -> Vec<String> {
    let own = format!("{PLACE}({arguments}) on #direct3d_12::Device@0");
    // (What the implementation wrote down stands between what C read on the way in and on the way out.)
    let (before, after) = notes.split_at(
        notes
            .iter()
            .take_while(|note| note.starts_with("in "))
            .count(),
    );
    let noted = |notes: &[&str]| {
        notes
            .iter()
            .map(|note| format!("C {PLACE} {note}"))
            .collect::<Vec<_>>()
    };
    let received = [
        noted(&["in This=@d0"]),
        noted(before),
        vec![own],
        noted(after),
    ]
    .concat();
    vec![
        format!("{PLACE} -> {answer}"),
        format!("{PLACE} on direct3d_12::Device: the implementation received {received:?}"),
    ]
}

/// Returns what is told of the call `lines` make of a method declared as `declared`.
fn misread_of(declared: &str, lines: &[String]) -> Vec<(String, Said)> {
    let interfaces = Interfaces::read([
        (
            "component_object_model",
            "pub struct Guid { pub data1: u32, pub data2: u16, pub data3: u16, pub data4: [u8; 8] }",
        ),
        (
            "direct3d_12",
            format!("{STRUCTURES}\npub trait Device {{ fn draw(&self, {declared}; }}").as_str(),
        ),
    ]);
    let mut found = Found::default();
    let mut named = Named::default();
    for call in calls(lines) {
        hold_call(
            &interfaces,
            &call,
            &interfaces.traits["direct3d_12::Device"].methods[0],
            &mut named,
            &mut found,
        );
    }
    found
        .0
        .into_iter()
        .map(|finding| (finding.part, finding.said))
        .collect()
}

fn not_read(parts: &[&str]) -> Vec<(String, Said)> {
    parts
        .iter()
        .map(|part| (part.to_string(), Said::NotWhatCReads))
        .collect()
}

fn read_alone(parts: &[&str]) -> Vec<(String, Said)> {
    parts
        .iter()
        .map(|part| (part.to_string(), Said::ReadByCAlone))
        .collect()
}

/// Returns what is told of a call of which `parts` are not what C reads, and of which C reads `alone` besides.
fn both(parts: &[&str], alone: &[&str]) -> Vec<(String, Said)> {
    let mut told = [not_read(parts), read_alone(alone)].concat();
    told.sort_unstable();
    told
}

/// Checks that the header's names and ours share a key: `pp`, `p` and the names of unnamed members are the header's or ours alone.
#[test]
fn a_documented_path_and_ours_share_their_key() {
    let keys = [
        (
            "pDst.PlacedFootprint.Footprint.RowPitch",
            "dst.placed_footprint.footprint.row_pitch",
        ),
        ("ppBuffers[0]", "buffers[0]"),
        (
            "pBarriers[1].|Transition.pResource",
            "barriers[1].anonymous.transition.resource",
        ),
        (
            "pDesc.|Texture2D.MipSlice",
            "desc.anonymous1.texture_2d.mip_slice",
        ),
        ("Type", "type_"),
        ("pitch", "pitch"),
        ("hEvent", "h_event"),
        ("p", "p"),
    ];
    for (documented, ours) in keys {
        assert_eq!(path_key(documented), path_key(ours), "{documented}");
    }
    assert_eq!(
        path_key("pDesc.|Texture2D[3].MipSlice"),
        "desc.texture2d[3].mipslice"
    );
    assert_eq!(
        ["", "count", "desc.count", "desc.views[1].count"].map(owner),
        ["", "", "desc", "desc.views[1]"]
    );
}

/// Checks each form of note, a float's by its bits as IEEE 754 has them: 0x40200000 is two and a half, and 0x80000000 minus zero.
#[test]
fn a_value_is_read_as_c_notes_it() {
    let leaf = |ty: &str, text: &str| {
        let interfaces = Interfaces::read([("direct3d_12", STRUCTURES)]);
        let mut shown = Shown::new(&interfaces, text);
        shown.read(
            "a",
            &super::super::interfaces::interfaces_tests::typed(ty),
            None,
        );
        shown.leaves[0].clone()
    };
    let number = leaf("u32", "7");
    assert_eq!(
        ["7", "8", "text 7", "float 7", "null", "@7"].map(|note| is_read(note, &number)),
        [true, false, true, false, false, false]
    );
    let float = leaf("f32", "2.5");
    assert_eq!(
        ["float 1075838976", "float 1075838977", "2.5", "float x"]
            .map(|note| is_read(note, &float)),
        [true, false, true, false]
    );
    assert!(
        is_read("float 2147483648", &leaf("f32", "-0.0"))
            && !is_read("float 0", &leaf("f32", "-0.0"))
    );
    let text = leaf("&core::ffi::CStr", "known2");
    assert_eq!(
        ["text known2", "text known3", "null"].map(|note| is_read(note, &text)),
        [true, false, false]
    );
    let truth = leaf("bool", "true");
    assert_eq!(["1", "0"].map(|note| is_read(note, &truth)), [true, false]);
    let mut id = number.clone();
    id.text =
        "Guid { data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }".to_string();
    assert_eq!(
        [
            "id 2 3 4 5 6 7 8 9 10 11 12",
            "id 3 2 4 5 6 7 8 9 10 11 12",
            "id 2 3 4"
        ]
        .map(|note| is_read(note, &id)),
        [true, false, false]
    );
    let mut lent = number;
    (lent.ty, lent.text) = (HELD_BYTES.to_string(), "256".to_string());
    assert_eq!(
        ["room 256", "list 256", "room 255", "256"].map(|note| is_read(note, &lent)),
        [true, true, false, false]
    );
}

#[test]
fn each_argument_is_the_one_c_reads_by_its_name() {
    let of = |notes: &[&str]| {
        misread_of(
            "dst_offset: u32, src_offset: u32)",
            &lines("dst_offset=2, src_offset=3", "nothing", notes),
        )
    };
    assert_eq!(of(&["in DstOffset=2", "in SrcOffset=3"]), []);
    assert_eq!(
        of(&["in DstOffset=3", "in SrcOffset=2"]),
        both(
            &["dst_offset", "src_offset"],
            &["dstoffset=3", "srcoffset=2"]
        )
    );
    assert_eq!(of(&["in DstOffset=2"]), not_read(&["src_offset"]));
    assert_eq!(
        of(&["in DstOffset=2", "in SrcOffset=3", "in Flags=1"]),
        read_alone(&["flags=1"])
    );
    // A value C reads after the call is none of those given.
    assert_eq!(
        of(&["in DstOffset=2", "out SrcOffset=3"]),
        not_read(&["src_offset"])
    );
}

/// Checks that a structure's fields are read by the header's names, and a union's by the member each is of.
#[test]
fn each_field_is_the_one_c_reads_by_its_name() {
    let of = |notes: &[&str]| {
        misread_of(
            "desc: &structures::Desc)",
            &lines(
                "desc=Desc { format: Format(5), first_2d: 2.5, anonymous: DescAnonymous { wide: 8, narrow: 8 } }",
                "nothing",
                notes,
            ),
        )
    };
    let whole = [
        "in pDesc.Format=5",
        "in pDesc.First2D=float 1075838976",
        "in pDesc.|Wide=8",
        "in pDesc.|Narrow=8",
    ];
    assert_eq!(of(&whole), []);
    assert_eq!(
        of(&[&whole[..], &["in pDesc.|Other=9"]].concat()),
        [],
        "a member of a union that is not the one written"
    );
    assert_eq!(
        of(&[&whole[..], &["in pDesc.Other=9"]].concat()),
        read_alone(&["desc.other=9"])
    );
    assert_eq!(of(&whole[1..]), not_read(&["desc.format"]));
    assert_eq!(of(&whole[..3]), not_read(&["desc.anonymous.narrow"]));
}

/// Checks that a pointer leads to a list of as many as the header counts, to memory it counts none of, or to nothing.
#[test]
fn each_list_is_as_long_as_c_reads_it() {
    let of = |values: &str, notes: &[&str]| {
        misread_of(
            "values: &[u32])",
            &lines(&format!("values=[{values}]"), "nothing", notes),
        )
    };
    let two = [
        "in NumValues=2",
        "in pValues=list 2",
        "in pValues[0]=4",
        "in pValues[1]=5",
    ];
    assert_eq!(of("4, 5", &two), []);
    assert_eq!(
        of(
            "4, 5",
            &[
                "in NumValues=3",
                "in pValues=list 2",
                "in pValues[0]=4",
                "in pValues[1]=5"
            ]
        ),
        read_alone(&["numvalues=3"])
    );
    assert_eq!(
        of(
            "4, 5",
            &["in pValues=list 3", "in pValues[0]=4", "in pValues[1]=5"]
        ),
        both(&["values"], &["values=list 3"])
    );
    assert_eq!(
        of(
            "4, 5",
            &["in pValues=list 2", "in pValues[0]=5", "in pValues[1]=4"]
        )
        .len(),
        4
    );
    assert_eq!(of("4, 5", &["in pValues=memory"]), []);
    assert_eq!(
        of("4, 5", &["in pValues=null"]).len(),
        4,
        "the list, each element, and what C reads"
    );
    assert_eq!(of("", &["in pValues=null", "in NumValues=0"]), []);
    assert_eq!(of("", &["in pValues=list 0", "in NumValues=0"]), []);
    assert_eq!(of("", &["in pValues=memory"]), []);
    // The count and the list of one name, but for the pointer's prefix.
    assert_eq!(
        of(
            "4, 5",
            &[
                "in pValues=list 2",
                "in pValues[0]=4",
                "in pValues[1]=5",
                "in Values=2"
            ]
        ),
        []
    );
    // A count is beside its list: in one structure, or both given alone.
    let within = |notes: &[&str]| {
        misread_of(
            "bytes: &structures::Bytes)",
            &lines("bytes=Bytes { shader_bytecode: [4, 5] }", "nothing", notes),
        )
    };
    assert_eq!(
        within(&[
            "in pBytes.pShaderBytecode=memory",
            "in pBytes.BytecodeLength=2"
        ]),
        []
    );
    assert_eq!(
        within(&["in pBytes.pShaderBytecode=memory", "in BytecodeLength=2"]),
        read_alone(&["bytecodelength=2"])
    );
}

#[test]
fn what_is_none_is_a_pointer_to_nothing() {
    let of = |value: &str, notes: &[&str]| {
        misread_of(
            "value: Option<&[u32]>)",
            &lines(&format!("value={value}"), "nothing", notes),
        )
    };
    assert_eq!(of("None", &["in pValue=null", "in Count=0"]), []);
    assert_eq!(
        of("None", &["in pValue=null", "in Count=1"]),
        read_alone(&["count=1"])
    );
    assert_eq!(
        of("None", &["in pValue=list 1", "in pValue[0]=4"]),
        both(&["value"], &["value=list 1", "value[0]=4"])
    );
}

/// Checks that an id is one value, whose list of bytes C is asked for no more.
#[test]
fn an_id_is_read_whole() {
    let of = |notes: &[&str]| {
        misread_of(
            "riid: component_object_model::Guid)",
            &lines(
                "riid=Guid { data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }",
                "nothing",
                notes,
            ),
        )
    };
    assert_eq!(of(&["in riid=id 2 3 4 5 6 7 8 9 10 11 12"]), []);
    assert_eq!(
        of(&["in riid=id 2 3 4 5 6 7 8 9 10 11 13"]),
        both(&["riid"], &["riid=id 2 3 4 5 6 7 8 9 10 11 13"])
    );
}

/// Checks that the last object of a method's call is the one it is called on, and of an export's its last argument.
#[test]
fn an_export_is_called_on_nothing_c_reads() {
    let of = |notes: [&str; 1]| {
        let received = [
            format!("{PLACE}(value=\"#direct3d_12::Buffer@0\")"),
            format!("C {PLACE} {}", notes[0]),
        ];
        misread_of(
            "value: &<Self::Api as Direct3D12>::Buffer)",
            &[
                format!("{PLACE} -> nothing"),
                format!("{PLACE}: the implementation received {received:?}"),
            ],
        )
    };
    assert_eq!(of(["in pValue=@a0"]), []);
    assert_eq!(of(["in This=@a0"]), both(&["value"], &["this=@a0"]));
}

/// Bytes the caller lends are told by how many there are, whether C reads them before the call or finds room for them.
#[test]
fn bytes_lent_are_as_many_as_c_reads() {
    let of = |notes: &[&str]| {
        misread_of(
            "data: component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>)",
            &lines("data=\\\"4 bytes\\\"", "nothing", notes),
        )
    };
    assert_eq!(of(&["in pData=room 4", "in DataSize=4"]), []);
    assert_eq!(
        of(&["in pData=list 4", "in pData[0]=9", "in DataSize=4"]),
        []
    );
    assert_eq!(
        of(&["in pData=room 4", "in DataSize=5"]),
        read_alone(&["datasize=5"])
    );
    assert_eq!(of(&["in pData=room 5"]), not_read(&["data"]));
    // Room for a list the call answers, and how many it is told there is room for.
    let answered = |notes: &[&str]| misread_of("start: u32)", &lines("start=2", "nothing", notes));
    assert_eq!(
        answered(&["in Start=2", "in ppBuffers=room 3", "in NumBuffers=3"]),
        []
    );
    assert_eq!(
        answered(&["in Start=2", "in ppBuffers=room 3", "in NumBuffers=4"]),
        read_alone(&["numbuffers=4"])
    );
}

/// Checks that an object, and a descriptor in a heap, is one address all drive long, and an address one of them.
#[test]
fn an_object_is_read_as_one_address() {
    let declared =
        "dst: &<Self::Api as Direct3D12>::Buffer, src: Option<&<Self::Api as Direct3D12>::Buffer>)";
    let of = |notes: &[&str]| {
        misread_of(
            declared,
            &lines(
                "dst=\\\"#direct3d_12::Buffer@0\\\", src=\\\"#direct3d_12::Buffer@1\\\"",
                "nothing",
                notes,
            ),
        )
    };
    assert_eq!(of(&["in pDst=@a0", "in pSrc=@b0"]), []);
    assert_eq!(
        of(&["in pDst=@a0", "in pSrc=null"]),
        both(&["src"], &["src=null"])
    );
    assert_eq!(of(&["in pDst=@a0"]), not_read(&["src"]));
    let copied = |[dst, src]: [&str; 2]| {
        let place = "ID3D12GraphicsCommandList::CopyBufferRegion";
        let received = [
            format!(
                "{place}(dst_buffer=#direct3d_12::Resource@0, dst_offset=2, src_buffer=#direct3d_12::Resource@1, src_offset=3, num_bytes=4) on #direct3d_12::GraphicsCommandList@0"
            ),
            format!("C {place} in This=@c0"),
            format!("C {place} in pDstBuffer={dst}"),
            format!("C {place} in DstOffset=2"),
            format!("C {place} in pSrcBuffer={src}"),
            format!("C {place} in SrcOffset=3"),
            format!("C {place} in NumBytes=4"),
        ];
        format!(
            "{place} on direct3d_12::GraphicsCommandList: the implementation received {received:?}"
        )
    };
    let of = |calls: &[[&str; 2]]| {
        told(
            misread(
                "direct3d_12",
                &calls.iter().map(|call| copied(*call)).collect::<Vec<_>>(),
            )
            .0,
        )
    };
    assert_eq!(of(&[["@a0", "@b0"], ["@a0", "@b0"]]), Vec::<String>::new());
    assert_eq!(
        of(&[["@a0", "@b0"], ["@a8", "@b0"]]),
        Vec::<String>::new(),
        "one object by each table it answers"
    );
    assert_eq!(
        of(&[["@a0", "@b0"], ["@b0", "@a0"]]),
        [
            "@a0 #direct3d_12::Resource@0, #direct3d_12::Resource@1 are two objects at one address",
            "@b0 #direct3d_12::Resource@0, #direct3d_12::Resource@1 are two objects at one address"
        ]
    );
    let descriptor = |notes: &[&str]| {
        misread_of(
            "at: structures::Descriptor<'_, Self::Api>)",
            &lines("at=\\\"#direct3d_12::Heap@2 at 1\\\"", "nothing", notes),
        )
    };
    assert_eq!(descriptor(&["in At.ptr=4128"]), []);
    assert_eq!(
        descriptor(&["in At.other=4128"]),
        both(&["at"], &["at.other=4128"])
    );
}

/// Checks that a call's notes are its own, not those of the calls the calling glue makes before it or of another after it.
#[test]
fn a_call_s_notes_are_its_own() {
    let note = |place: &str, note: &str| format!("C {place} {note}");
    let received = [
        note("I::Get", "in This=@a"),
        note(PLACE, "in This=@b"),
        note(PLACE, "in pCount=0"),
        note(PLACE, "out pCount=2"),
        note(PLACE, "in This=@b"),
        note(PLACE, "in pCount=2"),
        note(PLACE, "out pCount=2"),
        note("I::Ask", "in This=@c"),
        note(PLACE, "in pCount=9"),
    ];
    let received: Vec<&str> = [format!("{PLACE}() on #direct3d_12::Device@0")]
        .iter()
        .chain(&received)
        .map(|line| Box::leak(line.clone().into_boxed_str()) as &str)
        .collect();
    let [given, handed_out] = notes_of(&received, PLACE);
    let pairs = |notes: &[Note<'_>]| {
        notes
            .iter()
            .map(|note| format!("{}={}", note.key, note.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (pairs(&given), pairs(&handed_out)),
        (
            vec!["this=@b".to_string(), "count=2".to_string()],
            vec!["count=2".to_string()]
        )
    );
    assert_eq!(notes_of(&received, "I::None"), [Vec::new(), Vec::new()]);
    assert_eq!(
        lines_of(b"C a in b=1\nC a out b=2\n"),
        ["C a in b=1", "C a out b=2"]
    );
}

#[test]
fn a_call_c_is_not_asked_for_is_told() {
    let of = |notes: &[&str]| {
        misread_of(
            "value: u32)",
            &[
                format!("{PLACE} -> nothing"),
                format!(
                    "{PLACE} on direct3d_12::Device: the implementation received {:?}",
                    [
                        &[format!("{PLACE}(value=2) on #direct3d_12::Device@0")][..],
                        &notes
                            .iter()
                            .map(|note| note.to_string())
                            .collect::<Vec<_>>()
                    ]
                    .concat()
                ),
            ],
        )
    };
    assert_eq!(
        of(&["C ID3D12Device::Draws in This=@d0"]),
        [(String::new(), Said::NotReadByC)]
    );
    assert_eq!(
        of(&[
            &format!("C {PLACE} in This=@d0"),
            &format!("C {PLACE} in Value=2")
        ]),
        []
    );
    // One the implementation did not receive is held by the drives through both glues.
    assert_eq!(
        misread_of(
            "value: u32)",
            &[format!(
                "{PLACE} on direct3d_12::Device: the implementation received []"
            )]
        ),
        []
    );
}

/// Checks that each part of an answer is a value handed out, in the documented order of the parameters.
#[test]
fn each_part_of_an_answer_is_a_value_handed_out() {
    let of = |answer: &str, notes: &[&str]| {
        misread_of(
            "start: u32) -> Result<(u32, Vec<f32>, <Self::Api as Direct3D12>::Buffer), HResult>",
            &lines("start=2", answer, &[&["in Start=2"], notes].concat()),
        )
    };
    let whole = [
        "out return=0",
        "out pCount=4",
        "out pScales=list 1",
        "out pScales[0]=float 1075838976",
        "out ppBuffer=@a0",
    ];
    let answer = "Ok((4, [2.5], an object))";
    let missing = |parts: &[&str]| {
        parts
            .iter()
            .map(|part| (part.to_string(), Said::NotHandedOut))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(answer, &whole), []);
    assert_eq!(
        of(
            answer,
            &[&whole[..1], &["out pMore=9"], &whole[1..]].concat()
        ),
        [],
        "a value the trait has no part for"
    );
    assert_eq!(
        of(&answer.replace('4', "5"), &whole),
        missing(&["the answer.0", "the answer.1", "the answer.2"]),
        "none after a part not found"
    );
    assert_eq!(
        of(&answer.replace("2.5", "2.25"), &whole),
        missing(&["the answer.1", "the answer.2"])
    );
    assert_eq!(of(answer, &whole[..4]), missing(&["the answer.2"]));
    assert_eq!(
        of(answer, &[whole[0], whole[4], whole[2], whole[3], whole[1]]),
        missing(&["the answer.1", "the answer.2"]),
        "out of order"
    );
    assert_eq!(
        of("Err(HResult(-1))", &["out return=-1"]),
        [],
        "a failure hands nothing out"
    );
    // A status is no value handed out, and what a function returns is where it is no status.
    assert_eq!(
        misread_of(
            "start: u32) -> Result<u32, HResult>",
            &lines("start=2", "Ok(0)", &["in Start=2", "out return=0"])
        ),
        missing(&["the answer"])
    );
    assert_eq!(
        misread_of(
            "start: u32) -> u32",
            &lines("start=2", "7", &["in Start=2", "out return=7"])
        ),
        []
    );
    assert_eq!(
        misread_of(
            "start: u32) -> u32",
            &lines("start=2", "7", &["in Start=2", "out return=8"])
        ),
        missing(&["the answer"])
    );
    assert_eq!(
        misread_of(
            "start: u32) -> structures::Desc",
            &lines(
                "start=2",
                "Desc { format: Format(5), first_2d: 2.5, anonymous: DescAnonymous { wide: 8, narrow: 8 } }",
                &[
                    "in Start=2",
                    "out pDesc.Format=5",
                    "out pDesc.First2D=float 1075838976",
                    "out pDesc.|Wide=8",
                    "out pDesc.|Narrow=8"
                ]
            )
        ),
        []
    );
}

/// Checks that every table is held, with the entries of the interface it extends, and that one the header is not asked for lies nowhere.
#[test]
fn an_entry_lies_where_the_header_puts_its_method() {
    let noted = [
        "C entry I::A at 24",
        "C entry I::B at 32",
        "C entry J::C at 40",
        "C I::A in This=@d0",
        "C entry I::D",
    ]
    .map(str::to_string);
    let of = |laid_out: &[&[(&str, &str, usize)]]| entries_misplaced(laid_out, &noted);
    let extended: &[(&str, &str, usize)] = &[("I", "I::A", 24), ("I", "I::B", 32)];
    let extending: &[(&str, &str, usize)] =
        &[("J", "I::A", 24), ("J", "I::B", 32), ("J", "J::C", 40)];
    assert_eq!(of(&[extended, extending]), Vec::<String>::new());
    let elsewhere = |table: &str, entry: &str| {
        format!("{table} {entry} is not where the header puts it in the table")
    };
    assert_eq!(
        of(&[
            extended,
            &[("J", "I::A", 32), ("J", "I::B", 24), ("J", "J::C", 40)]
        ]),
        [elsewhere("J", "I::A at 32"), elsewhere("J", "I::B at 24")]
    );
    assert_eq!(
        of(&[extended]),
        ["J::C is an entry of the header's, and of no table here"]
    );
    assert_eq!(
        of(&[extending, &[("K", "K::E", 24)]]),
        [elsewhere("K", "K::E at 24")]
    );
}

/// Checks that what C reads and the trait has no part for is named with its reason, and that what is named is so.
#[test]
fn what_is_named_is_told_where_it_is_not_so() {
    let told = differences("direct3d_12", &[]);
    assert_eq!(
        told.len(),
        READ_BY_C_ALONE
            .iter()
            .filter(|(suites, ..)| suites.contains(&"direct3d_12"))
            .count()
    );
    assert!(told.contains(&"id3d12graphicscommandlist::omsetrendertargets rtssinglehandletodescriptorrange=0 is read by C, and is no part of what is received, as is said with a reason, and it is not so".to_string()), "{told:?}");
    assert_eq!(differences("direct3d_common", &[]), Vec::<String>::new());
}
