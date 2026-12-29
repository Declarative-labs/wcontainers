//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of what C notes, held to what an implementation received and to what the glues have, on notes made up here.

use super::super::interfaces::{constants_in, key};
use super::*;

const PLACE: &str = "ID3D12Device::Draw";

/// The structures of the calls made up here.
const STRUCTURES: &str = "/// A C union of `x`.
pub struct DescAnonymous { pub wide: u64, pub narrow: u32 }
pub struct Desc { pub format: enumerations::Format, pub first_2d: f32, pub anonymous: DescAnonymous }
pub struct Bytes { pub shader_bytecode: Vec<u8> }
pub struct Descriptor<'a, A> { pub heap: &'a <A as Direct3D12>::Heap, pub index: u32 }
pub struct Format(pub i32);";

/// Returns C's notes of a call of `place`, each of `notes` as what it is a note of and the rest.
fn noted(place: &str, notes: &[&str]) -> Vec<String> {
    notes
        .iter()
        .filter_map(|note| note.split_once(' '))
        .map(|(of, rest)| format!("C {of} {place} {rest}"))
        .collect()
}

/// Returns the lines of a call of `PLACE` with the `arguments`, which answers `answer` and of which C notes `notes`.
fn lines(arguments: &str, answer: &str, notes: &[&str]) -> Vec<String> {
    let received = [
        vec![format!("{PLACE}({arguments}) on #direct3d_12::Device@0")],
        noted(PLACE, &["in This=object 13"]),
        noted(PLACE, notes),
    ]
    .concat();
    vec![
        format!("{PLACE} -> {answer}"),
        format!("{PLACE} on direct3d_12::Device: the implementation received {received:?}"),
    ]
}

/// Returns what is told of the calls `lines` make of the methods `declared`, whose answers the drive notes in `every` too.
fn read_by(declared: &[&str], lines: &[String], every: &[&str]) -> Vec<(String, Said)> {
    let interfaces = Interfaces::read([
        (
            "component_object_model",
            "pub struct Guid { pub data1: u32, pub data2: u16, pub data3: u16, pub data4: [u8; 8] }",
        ),
        (
            "direct3d_12",
            format!(
                "{STRUCTURES}\npub trait Device {{ {} }}",
                declared
                    .iter()
                    .map(|method| format!("fn {method};"))
                    .collect::<String>()
            )
            .as_str(),
        ),
    ]);
    let kinds = vec![Some("direct3d_12::Device".to_string())];
    let methods = interfaces.traits["direct3d_12::Device"]
        .methods
        .iter()
        .map(|method| (key("ID3D12Device", &method.name), (method, kinds.clone())))
        .collect();
    let mut answers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (label, answer) in lines
        .iter()
        .map(String::as_str)
        .chain(every.iter().copied())
        .filter_map(|line| line.split_once(ANSWERED))
    {
        answers
            .entry(key_of(place_of(label)))
            .or_default()
            .insert(answer.to_string());
    }
    let mut reader = Reader {
        interfaces: &interfaces,
        methods,
        answers,
        named: Named::default(),
        unlogged: Vec::new(),
        found: Found::default(),
    };
    calls(lines).iter().for_each(|call| reader.hold_call(call));
    reader
        .found
        .0
        .into_iter()
        .map(|finding| (finding.part, finding.said))
        .collect()
}

/// Returns what is told of the call `lines` make of a method declared as `declared`.
fn misread_of(declared: &str, lines: &[String]) -> Vec<(String, Said)> {
    read_by(&[&format!("draw(&self, {declared}")], lines, &[])
}

fn told_as(said: Said, parts: &[&str]) -> Vec<(String, Said)> {
    parts.iter().map(|part| (part.to_string(), said)).collect()
}

fn not_read(parts: &[&str]) -> Vec<(String, Said)> {
    told_as(Said::NotWhatCReads, parts)
}

fn read_alone(parts: &[&str]) -> Vec<(String, Said)> {
    told_as(Said::ReadByCAlone, parts)
}

fn out_alone(parts: &[&str]) -> Vec<(String, Said)> {
    told_as(Said::HandedOutAlone, parts)
}

/// Returns everything `told`, in the order a reader tells it.
fn all(told: &[Vec<(String, Said)>]) -> Vec<(String, Said)> {
    let mut told = told.concat();
    told.sort_unstable();
    told
}

/// Returns what is told of a call of which `parts` are not what C reads, and of which C reads `alone` besides.
fn both(parts: &[&str], alone: &[&str]) -> Vec<(String, Said)> {
    all(&[not_read(parts), read_alone(alone)])
}

#[test]
fn a_note_is_what_it_is_of_its_name_its_path_and_its_value() {
    let note = |of, name, path, value| {
        Some(Note {
            of,
            name,
            path,
            value,
        })
    };
    assert_eq!(
        note_of("C in I::Draw pDesc.Name=text a = b"),
        note(Word::Given, "I::Draw", "pDesc.Name", "text a = b")
    );
    assert_eq!(
        note_of("C constant D3D11_X=5"),
        note(Word::Constant, "D3D11_X", "", "5")
    );
    assert_eq!(
        ["I::Draw(a=1)", "C in", "C in I::Draw", "C more I::Draw a=1"].map(note_of),
        [None; 4]
    );
    assert_eq!(
        lines_of(b"C in a b=1\nC out a b=2\n"),
        ["C in a b=1", "C out a b=2"]
    );
}

#[test]
fn a_documented_path_and_ours_share_their_key() {
    let keys = [
        (
            "pDst.PlacedFootprint.Footprint.RowPitch",
            "dst.placed_footprint.footprint.row_pitch",
        ),
        ("ppBuffers[0]", "buffers[0]"),
        (
            "pBarriers[1].Transition.pResource",
            "barriers[1].anonymous.transition.resource",
        ),
        (
            "pDesc.Texture2D.MipSlice",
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
        path_key("pDesc.Texture2D[3].MipSlice"),
        "desc.texture2d[3].mipslice"
    );
    assert_eq!(
        ["", "count", "desc.count", "desc.views[1].count"].map(owner),
        ["", "", "desc", "desc.views[1]"]
    );
}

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
        [
            "7", "8", "list 7", "room 7", "float 7", "id 7", "null", "object 7"
        ]
        .map(|read| is_read(read, &number)),
        [true, false, false, false, false, false, false, false]
    );
    // A float by its bits, as IEEE 754 has them: 0x40200000 is 2.5, and 0x80000000 minus zero.
    let float = leaf("f32", "2.5");
    assert_eq!(
        ["float 1075838976", "float 1075838977", "float x"].map(|read| is_read(read, &float)),
        [true, false, false]
    );
    assert!(
        is_read("float 2147483648", &leaf("f32", "-0.0"))
            && !is_read("float 0", &leaf("f32", "-0.0"))
    );
    let text = leaf("&core::ffi::CStr", "known2");
    assert_eq!(
        ["text known2", "text known3", "null"].map(|read| is_read(read, &text)),
        [true, false, false]
    );
    let truth = leaf("bool", "true");
    assert_eq!(["1", "0"].map(|read| is_read(read, &truth)), [true, false]);
    let mut id = number.clone();
    (id.ty, id.text) = (
        INTERFACE_ID.to_string(),
        "Guid { data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }".to_string(),
    );
    assert_eq!(
        [
            "id 2 3 4 5 6 7 8 9 10 11 12",
            "id 3 2 4 5 6 7 8 9 10 11 12",
            "id 2 3 4"
        ]
        .map(|read| is_read(read, &id)),
        [true, false, false]
    );
    let mut lent = number;
    (lent.ty, lent.text) = (HELD_BYTES.to_string(), "256".to_string());
    assert_eq!(
        ["room 256", "list 256", "room 255", "256"].map(|read| is_read(read, &lent)),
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
        all(&[not_read(&["src_offset"]), out_alone(&["srcoffset=3"])])
    );
    // A value alike in another place, noted twice, is read once.
    assert_eq!(
        of(&["in DstOffset=2", "in SrcOffset=3", "in SrcOffset=3"]),
        read_alone(&["srcoffset=3"])
    );
}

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
        "in pDesc.Wide=8",
        "in pDesc.Narrow=8",
    ];
    assert_eq!(of(&whole), []);
    assert_eq!(
        of(&[&whole[..], &["in pDesc.Other=9"]].concat()),
        read_alone(&["desc.other=9"])
    );
    assert_eq!(of(&whole[1..]), not_read(&["desc.format"]));
    assert_eq!(of(&whole[..3]), not_read(&["desc.anonymous.narrow"]));
}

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

#[test]
fn an_export_is_called_on_nothing_c_reads() {
    let of = |note: &str| {
        let received = [
            vec![format!("{PLACE}(value=\"#direct3d_12::Buffer@0\")")],
            noted(PLACE, &[note]),
        ]
        .concat();
        misread_of(
            "value: &<Self::Api as Direct3D12>::Buffer)",
            &[
                format!("{PLACE} -> nothing"),
                format!("{PLACE}: the implementation received {received:?}"),
            ],
        )
    };
    assert_eq!(of("in pValue=object 160"), []);
    assert_eq!(
        of("in This=object 160"),
        both(&["value"], &["this=object 160"])
    );
}

/// Bytes the caller lends are told by how many there are, whether C reads them before the call, each zero as lent, or finds room for them.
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
        of(&["in pData=list 4", "in pData[0]=0", "in DataSize=4"]),
        []
    );
    assert_eq!(
        of(&["in pData=list 4", "in pData[0]=9", "in DataSize=4"]),
        read_alone(&["data[0]=9"])
    );
    assert_eq!(
        of(&["in pData=room 4", "in Data2[0]=0"]),
        read_alone(&["data2[0]=0"])
    );
    assert_eq!(
        of(&["in pData=room 4", "in DataSize=5"]),
        read_alone(&["datasize=5"])
    );
    assert_eq!(of(&["in pData=room 5"]), both(&["data"], &["data=room 5"]));
}

/// Checks that the bytes a method wrote are those the suite reads back.
#[test]
fn bytes_written_are_those_c_reads() {
    let answered = |answer: &str, wrote: &str, notes: &[&str]| {
        let mut lines = lines(
            "start=4, data=\\\"3 bytes\\\"",
            answer,
            &[&["in Start=4"], notes].concat(),
        );
        lines.insert(1, format!("{PLACE} wrote {wrote}"));
        misread_of(
            &format!(
                "start: u32, data: component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>){}",
                if answer == "nothing" {
                    ""
                } else {
                    " -> Result<(), HResult>"
                }
            ),
            &lines,
        )
    };
    let of = |wrote: &str, notes: &[&str]| answered("nothing", wrote, notes);
    let whole = [
        "in pData=room 3",
        "out pData=list 3",
        "out pData[0]=2",
        "out pData[1]=31",
        "out pData[2]=60",
    ];
    assert_eq!(of("[2, 31, 60]", &whole), []);
    assert_eq!(
        of("[2, 31, 61]", &whole),
        all(&[
            told_as(Said::ByteOtherwise, &["data[2]"]),
            out_alone(&["data[2]=60"])
        ])
    );
    assert_eq!(
        of("[2, 31, 60]", &[&whole[..], &["out pMore=9"]].concat()),
        out_alone(&["more=9"])
    );
    // A call that fails writes none of them, whatever the suite then reads.
    assert_eq!(
        answered(
            "Err(HResult(-3))",
            "[0, 0, 0]",
            &["in pData=room 3", "out return=-3"]
        ),
        []
    );
}

/// Checks that the room for a list is as many as the call then answers, and as the caller says there is room for.
#[test]
fn room_is_as_many_as_the_list_answered() {
    let of = |answer: &str, notes: &[&str]| {
        misread_of(
            "start: u32) -> Result<Vec<u32>, HResult>",
            &lines("start=2", answer, notes),
        )
    };
    let answered = |room: &str, count: &str| {
        [format!(
            "in Start=2 in pValues=room {room} in NumValues={count}"
        )]
        .concat()
    };
    let whole = |room: &str, count: &str| {
        let notes = answered(room, count);
        let (start, rest) = notes.split_once(" in p").expect("the list");
        let (list, count) = rest.split_once(" in N").expect("the count");
        let given = [
            start.to_string(),
            format!("in p{list}"),
            format!("in N{count}"),
        ];
        let notes: Vec<&str> = given
            .iter()
            .map(String::as_str)
            .chain([
                "out return=0",
                "out pValues=list 3",
                "out pValues[0]=4",
                "out pValues[1]=5",
                "out pValues[2]=6",
            ])
            .collect();
        of("Ok([4, 5, 6])", &notes)
    };
    assert_eq!(whole("3", "3"), []);
    assert_eq!(
        whole("4", "3"),
        read_alone(&["numvalues=3", "values=room 4"])
    );
    assert_eq!(whole("3", "4"), read_alone(&["numvalues=4"]));
    // A call that fails hands nothing out: the room is what the number beside it says.
    let failed = |notes: &[&str]| {
        of(
            "Err(HResult(-3))",
            &[&["in Start=2"], notes, &["out return=-3"]].concat(),
        )
    };
    assert_eq!(failed(&["in pValues=room 3", "in NumValues=3"]), []);
    assert_eq!(
        failed(&["in pValues=room 3", "in NumValues=4"]),
        read_alone(&["numvalues=4", "values=room 3"])
    );
    assert_eq!(
        failed(&["in pValues=room 3", "in pDesc.NumValues=3"]),
        read_alone(&["desc.numvalues=3", "values=room 3"])
    );
}

/// Checks that a list asked how many it holds is none at first, and that what the call says is what there is room for next.
#[test]
fn a_list_is_asked_how_many_it_holds_first() {
    let first = [
        "in Start=2",
        "in pCount=0",
        "in pValues=null",
        "out return=0",
        "out pCount=2",
        "out pValues=null",
    ];
    let then = [
        "in This=object 13",
        "in Start=2",
        "in pCount=2",
        "in pValues=room 2",
        "out return=0",
        "out pCount=2",
        "out pValues=list 2",
        "out pValues[0]=4",
        "out pValues[1]=5",
    ];
    let of = |first: &[&str], then: &[&str]| {
        misread_of(
            "start: u32) -> Result<Vec<u32>, HResult>",
            &lines("start=2", "Ok([4, 5])", &[first, then].concat()),
        )
    };
    assert_eq!(of(&first, &then), []);
    let with = |at: usize, note: &'static str| {
        let mut first = first;
        first[at] = note;
        of(&first, &then)
    };
    assert_eq!(with(0, "in Start=3"), both(&["start"], &["start=3"]));
    assert_eq!(
        with(1, "in pCount=1"),
        read_alone(&["count=1", "values=null"]),
        "no list, and a count of some"
    );
    assert_eq!(
        with(3, "out return=1"),
        told_as(Said::StatusOtherwise, &["return=1"])
    );
    assert_eq!(with(4, "out pCount=3"), out_alone(&["count=3"]));
    assert_eq!(with(5, "out pMore=null"), out_alone(&["more=null"]));
    assert_eq!(
        with(4, "out pCount=null"),
        out_alone(&["count=null"]),
        "only the list is none before there is room for it"
    );
    assert_eq!(
        with(5, "out pValues=memory"),
        out_alone(&["values=memory"]),
        "and it is no memory"
    );
    // A call that fails leaves no object, nor a list of any, and says so; anything else it hands out is told.
    let left = |notes: &[&str]| {
        misread_of(
            "start: u32) -> Result<Vec<u32>, HResult>",
            &lines(
                "start=2",
                "Err(HResult(-3))",
                &[&["in Start=2", "out return=-3"], notes].concat(),
            ),
        )
    };
    assert_eq!(
        [
            left(&["out pValues=null"]),
            left(&[
                "out pValues=list 2",
                "out pValues[0]=null",
                "out pValues[1]=null"
            ])
        ],
        [vec![], vec![]]
    );
    assert_eq!(left(&["out pValues=3"]), out_alone(&["values=3"]));
    // A call that fails is asked again by none, and one that succeeds and is not asked again is no such question.
    let failed = |status: &str, notes: &[&str]| {
        misread_of(
            "start: u32) -> Result<Vec<u32>, HResult>",
            &lines(
                "start=2",
                "Err(HResult(-3))",
                &[&["in Start=2"], notes, &[&format!("out return={status}")]].concat(),
            ),
        )
    };
    assert_eq!(failed("-3", &["in pCount=0", "in pValues=null"]), []);
    assert_eq!(
        failed("-3", &["in pCount=0", "in pDesc.pValues=null"]),
        read_alone(&["count=0", "desc.values=null"])
    );
    assert_eq!(
        of(&first, &[]),
        all(&[
            told_as(Said::NotHandedOut, &["the answer"]),
            read_alone(&["count=0", "values=null"]),
            out_alone(&["count=2", "values=null"])
        ])
    );
}

/// Checks that a call asks how many a list holds only where the next call is of its method, and has room for the list that this one gives none of.
#[test]
fn a_question_of_how_many_is_followed_by_room_for_that_list() {
    let is_asked = |first: &[&str], next: (&str, &[&str])| {
        let notes = [
            noted(PLACE, &["in This=object 1"]),
            noted(PLACE, first),
            noted(next.0, &["in This=object 1"]),
            noted(next.0, next.1),
        ]
        .concat();
        let calls = asked(
            &notes.iter().map(String::as_str).collect::<Vec<_>>(),
            |line| panic!("{line} is a note"),
        );
        calls[0].is_how_many(&calls[1])
    };
    assert!(is_asked(
        &["in pValues=null"],
        (PLACE, &["in pValues=room 2"])
    ));
    assert!(
        !is_asked(
            &["in pValues=null"],
            ("ID3D12Device::Other", &["in pValues=room 2"])
        ),
        "another method"
    );
    assert!(
        !is_asked(
            &["in pValues=null"],
            (PLACE, &["in pValues=null", "in pOthers=room 2"])
        ),
        "room for another list"
    );
    assert!(
        !is_asked(
            &["in pValues=list 2", "in pOthers=null"],
            (PLACE, &["in pValues=room 2"])
        ),
        "a list given"
    );
}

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
    assert_eq!(of(&["in pDst=object 160", "in pSrc=object 176"]), []);
    assert_eq!(
        of(&["in pDst=object 160", "in pSrc=null"]),
        both(&["src"], &["src=null"])
    );
    assert_eq!(of(&["in pDst=object 160"]), not_read(&["src"]));
    let copied = |[dst, src]: [&str; 2]| {
        let place = "ID3D12GraphicsCommandList::CopyBufferRegion";
        let own = format!(
            "{place}(dst_buffer=#direct3d_12::Resource@0, dst_offset=2, src_buffer=#direct3d_12::Resource@1, src_offset=3, num_bytes=4) on #direct3d_12::GraphicsCommandList@0"
        );
        let notes = noted(
            place,
            &[
                "in This=object 192",
                &format!("in pDstBuffer={dst}"),
                "in DstOffset=2",
                &format!("in pSrcBuffer={src}"),
                "in SrcOffset=3",
                "in NumBytes=4",
            ],
        );
        vec![
            format!("{place} -> nothing"),
            format!(
                "{place} on direct3d_12::GraphicsCommandList: the implementation received {:?}",
                [vec![own], notes].concat()
            ),
        ]
    };
    let of = |calls: &[[&str; 2]]| {
        told(
            misread(
                "direct3d_12",
                &(
                    calls.iter().flat_map(|call| copied(*call)).collect(),
                    Vec::new(),
                ),
            )
            .0,
        )
    };
    assert_eq!(
        of(&[["object 160", "object 176"], ["object 160", "object 176"]]),
        Vec::<String>::new()
    );
    assert_eq!(
        of(&[["object 160", "object 176"], ["object 168", "object 176"]]),
        Vec::<String>::new(),
        "one object by each table it answers"
    );
    assert_eq!(
        of(&[["object 160", "object 176"], ["object 176", "object 160"]]),
        [
            "object 160 #direct3d_12::Resource@0, #direct3d_12::Resource@1 are two objects at one address",
            "object 176 #direct3d_12::Resource@0, #direct3d_12::Resource@1 are two objects at one address"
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

/// Checks that a call no implementation writes down is of an object some other call names, of a kind that has the method.
#[test]
fn a_call_no_implementation_writes_down_is_of_an_object_named_elsewhere() {
    let place = "ID3D12Fence::GetCompletedValue";
    let of = |addresses: [&str; 2], kind: &str| {
        let call = |own: &[String], address: &str| {
            vec![
                format!("{place} -> 7"),
                format!(
                    "{place} on direct3d_12::Fence: the implementation received {:?}",
                    [
                        own,
                        &noted(place, &[&format!("in This={address}"), "out return=7"])
                    ]
                    .concat()
                ),
            ]
        };
        let logged = call(
            &[format!("{place}() on #direct3d_12::{kind}@0")],
            addresses[0],
        );
        told(
            misread(
                "direct3d_12",
                &([logged, call(&[], addresses[1])].concat(), Vec::new()),
            )
            .0,
        )
    };
    assert_eq!(
        of(["object 13", "object 13"], "Fence"),
        Vec::<String>::new()
    );
    assert_eq!(
        of(["object 13", "object 14"], "Fence"),
        [format!(
            "{place} object 14 is where C reads an object no other call names"
        )]
    );
    assert_eq!(
        of(["object 13", "object 13"], "Device"),
        [format!(
            "{place} object 13 is where C reads an object no other call names"
        )]
    );
    // Of another object it is given the kind is not asked, and what is no object is read by C alone.
    let place = "ID3D12CommandQueue::Signal";
    let signal = |own: &[String], notes: &[&str]| {
        vec![
            format!("{place} -> Ok(())"),
            format!(
                "{place} on direct3d_12::CommandQueue: the implementation received {:?}",
                [
                    own,
                    &noted(
                        place,
                        &[
                            &["in This=object 20", "in pFence=object 13"],
                            notes,
                            &["out return=0"]
                        ]
                        .concat()
                    )
                ]
                .concat()
            ),
        ]
    };
    let logged = signal(
        &[format!(
            "{place}(fence=#direct3d_12::Fence@0, value=5) on #direct3d_12::CommandQueue@1"
        )],
        &["in Value=5"],
    );
    let unlogged = |notes: &[&str]| {
        told(
            misread(
                "direct3d_12",
                &([logged.clone(), signal(&[], notes)].concat(), Vec::new()),
            )
            .0,
        )
    };
    assert_eq!(unlogged(&[]), Vec::<String>::new());
    assert_eq!(
        unlogged(&["in Value=6"]),
        [format!(
            "{place} value=6 is read by C, and is no part of what is received"
        )]
    );
}

#[test]
fn a_call_s_notes_are_its_own() {
    let note = |place: &str, note: &str| noted(place, &[note]).concat();
    let lines = [
        note("I::Get", "in This=a"),
        note(PLACE, "in This=b"),
        note(PLACE, "in pCount=0"),
        note(PLACE, "out pCount=2"),
        note(PLACE, "in pCount=5"),
        note(PLACE, "in This=c"),
        "C kind x=1".to_string(),
        "C in I::Get=3".to_string(),
        note(PLACE, "in pCount=9"),
    ];
    let mut told = Vec::new();
    let asked = asked(
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
        |line| told.push(line.to_string()),
    );
    let pairs = |reads: &[Read<'_>]| reads.iter().map(Read::shown).collect::<Vec<_>>();
    let asked: Vec<(&str, Vec<String>, Vec<String>)> = asked
        .iter()
        .map(|one| (one.place, pairs(&one.given), pairs(&one.handed_out)))
        .collect();
    let of = |reads: &[&str]| reads.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        asked,
        [
            ("I::Get", of(&["this=a"]), of(&[])),
            (PLACE, of(&["this=b", "count=0"]), of(&["count=2"])),
            (PLACE, of(&["count=5"]), of(&[])),
            (PLACE, of(&["this=c", "count=9"]), of(&[]))
        ]
    );
    assert_eq!(told, ["C kind x=1", "C in I::Get=3"]);
}

#[test]
fn a_call_c_is_not_asked_for_is_told() {
    let received = |lines: &[String]| {
        let own = [format!("{PLACE}(value=2) on #direct3d_12::Device@0")];
        misread_of(
            "value: u32)",
            &[
                format!("{PLACE} -> nothing"),
                format!(
                    "{PLACE} on direct3d_12::Device: the implementation received {:?}",
                    [&own[..], lines].concat()
                ),
            ],
        )
    };
    assert_eq!(received(&[]), told_as(Said::NotReadByC, &[""]));
    assert_eq!(
        received(&noted(PLACE, &["in This=object 13", "in Value=2"])),
        []
    );
    assert_eq!(
        received(
            &[
                noted(
                    "ID3D12Device::Draws",
                    &["in This=object 13", "out return=1"]
                ),
                noted(PLACE, &["in This=object 13", "in Value=2"])
            ]
            .concat()
        ),
        told_as(Said::OfNoMethod, &["return=1", "this=object 13"]),
        "a method of none here"
    );
    assert_eq!(
        received(
            &[
                noted(PLACE, &["in This=object 13", "in Value=2"]),
                vec!["C of nothing".to_string()]
            ]
            .concat()
        ),
        told_as(Said::NoNote, &["C of nothing"])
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

/// Checks that a call made during another is answered as the drive notes of that method somewhere.
#[test]
fn a_call_made_during_another_is_held_to_its_own_answers() {
    let of = |returned: &str, every: &[&str]| {
        let own = [
            format!("{PLACE}() on #direct3d_12::Device@0"),
            "ID3D12Device::Ask() on #direct3d_12::Device@0".to_string(),
        ];
        let received = [
            own.to_vec(),
            noted(PLACE, &["in This=object 13"]),
            noted(
                "ID3D12Device::Ask",
                &["in This=object 13", &format!("out return={returned}")],
            ),
        ]
        .concat();
        read_by(
            &["draw(&self)", "ask(&self) -> u32"],
            &[
                format!("{PLACE} -> nothing"),
                format!("{PLACE} on direct3d_12::Device: the implementation received {received:?}"),
            ],
            every,
        )
    };
    let every = [
        "ID3D12Device::Ask on direct3d_12::Device -> 7",
        "ID3D12Device::Ask on direct3d_12::Device -> 8",
    ];
    assert_eq!([of("7", &every), of("8", &every)], [[], []]);
    assert_eq!(
        of("9", &every),
        all(&[
            told_as(Said::NotHandedOut, &["the answer"]),
            out_alone(&["return=9"])
        ])
    );
    assert_eq!(of("7", &[]), told_as(Said::AnswerNotNoted, &["return=7"]));
}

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
        "out ppBuffer=object 160",
    ];
    let answer = "Ok((4, [2.5], an object))";
    let missing = |parts: &[&str], alone: &[&str]| {
        all(&[told_as(Said::NotHandedOut, parts), out_alone(alone)])
    };
    assert_eq!(of(answer, &whole), []);
    assert_eq!(
        of(
            answer,
            &[&whole[..1], &["out pMore=9"], &whole[1..]].concat()
        ),
        out_alone(&["more=9"]),
        "a value the trait has no part for"
    );
    let every = [
        "buffer=object 160",
        "count=4",
        "scales=list 1",
        "scales[0]=float 1075838976",
    ];
    assert_eq!(
        of(&answer.replace('4', "5"), &whole),
        missing(&["the answer.0", "the answer.1", "the answer.2"], &every),
        "none after a part not found"
    );
    assert_eq!(
        of(&answer.replace("2.5", "2.25"), &whole),
        missing(
            &["the answer.1", "the answer.2"],
            &[every[0], every[2], every[3]]
        )
    );
    assert_eq!(of(answer, &whole[..4]), missing(&["the answer.2"], &[]));
    assert_eq!(
        of(
            answer,
            &[
                &whole[..4],
                &["out ppBuffer=object 160", "out ppBuffer.More=1"]
            ]
            .concat()
        ),
        out_alone(&["buffer.more=1"]),
        "more of a part than it has"
    );
    assert_eq!(
        of(answer, &[whole[0], whole[4], whole[2], whole[3], whole[1]]),
        missing(
            &["the answer.1", "the answer.2"],
            &[every[0], every[2], every[3]]
        ),
        "out of order"
    );
    // How many a list beside it holds is told by the list.
    assert_eq!(of(answer, &[&whole[..], &["out NumScales=1"]].concat()), []);
    assert_eq!(
        of(answer, &[&whole[..], &["out NumScales=2"]].concat()),
        out_alone(&["numscales=2"])
    );
    assert_eq!(
        of(answer, &[&whole[..], &["out pDesc.NumScales=1"]].concat()),
        out_alone(&["desc.numscales=1"])
    );
    // A status is no value handed out, and what a function returns is where it is no status.
    assert_eq!(
        misread_of(
            "start: u32) -> Result<u32, HResult>",
            &lines("start=2", "Ok(0)", &["in Start=2", "out return=0"])
        ),
        missing(&["the answer"], &[])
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
        missing(&["the answer"], &["return=8"])
    );
    // What an optional pair holds is handed out as one value, and a success's as each of its own.
    assert_eq!(
        [
            "Option<(u32, u32)>",
            "Result<(u32, u32), HResult>",
            "(u32, u32)",
            "u32"
        ]
        .map(|ty| parts_of(&super::super::interfaces::interfaces_tests::typed(ty))),
        [1, 2, 2, 1]
    );
    // A structure is returned by the pointer it is written through.
    let desc = |notes: &[&str]| {
        misread_of(
            "start: u32) -> structures::Desc",
            &lines(
                "start=2",
                "Desc { format: Format(5), first_2d: 2.5, anonymous: DescAnonymous { wide: 8, narrow: 8 } }",
                &[&["in Start=2"], notes].concat(),
            ),
        )
    };
    let written = [
        "out RetVal.Format=5",
        "out RetVal.First2D=float 1075838976",
        "out RetVal.Wide=8",
        "out RetVal.Narrow=8",
    ];
    assert_eq!(desc(&[&["out return=1"], &written[..]].concat()), []);
    assert_eq!(
        desc(&[&["out return=0"], &written[..]].concat()),
        out_alone(&["return=0"])
    );
}

/// Checks that a status is 0, S_OK, of a success, the failure's own of a failure, and 1, S_FALSE, where what is asked for is not ready.
#[test]
fn a_status_says_what_was_answered() {
    let of = |answer: &str, status: &str| {
        misread_of(
            "start: u32) -> Result<(), HResult>",
            &lines(
                "start=2",
                answer,
                &["in Start=2", &format!("out return={status}")],
            ),
        )
    };
    let otherwise = |status: &str| told_as(Said::StatusOtherwise, &[&format!("return={status}")]);
    assert_eq!(
        [
            of("Ok(())", "0"),
            of("Err(HResult(-1))", "-1"),
            of("Err(0x80004001)", "-2147467263")
        ],
        [[], [], []]
    );
    assert_eq!(
        [
            of("Ok(())", "1"),
            of("Err(HResult(-1))", "-2"),
            of("Err(HResult(-1))", "0")
        ],
        ["1", "-2", "0"].map(otherwise)
    );
    assert_eq!(
        misread_of(
            "start: u32) -> Result<(), HResult>",
            &lines("start=2", "Ok(())", &["in Start=2"])
        ),
        otherwise(""),
        "no status at all"
    );
    let get_data = "ID3D11DeviceContext::GetData";
    assert_eq!(
        ["Ok(true)", "Ok(false)", "Err(HResult(-5))"].map(|answer| status_of(get_data, answer)),
        ["0", "1", "-5"].map(|status| Some(status.to_string()))
    );
    assert_eq!(status_of(PLACE, "Ok(false)").as_deref(), Some("0"));
    assert_eq!(status_of(PLACE, "Err(more)"), None);
}

/// Checks a crate's constants as C notes them: a text, an id, a float by its bits, and a number in base 10.
#[test]
fn a_constant_is_noted_as_c_has_it() {
    let text = "/// The header's `A_STRUCTURE`, [as Microsoft documents it](x).
#[derive(Clone)]
pub struct Structure(pub i32);

/// The header's `PATH`, [as](x).
pub const PATH: &str = \"Software\\\\Microsoft\";
/// The header's `LEVEL`, [as](x).
pub const LEVEL: crate::enumerations::Level =
    crate::enumerations::Level(-5);
/// The header's `E_FAIL`, [as](x).
pub const E_FAIL: crate::structures::HResult = crate::structures::HResult(0x80004005_u32 as i32);
/// The header's `HALF`, [as](x).
pub const HALF: f32 = 0.5_f32;
/// The header's `QUARTER`, [as](x).
pub const QUARTER: f64 = 0.25f64;
/// The header's `MASK`, [as](x).
pub const MASK: u32 = 0xff;
/// The header's `FORMAT`, [as](x).
pub const FORMAT: &str = \"a \\\"%s\\\"\";
/// The header's `WIDE`, [as](x).
pub const WIDE: u32 = 0xf64_u32;
/// The header's `D::Array`, [as](x).
pub const D_ARRAY: usize = 8;
/// The header's `IID_IThing`, [as](x).
pub const IID_I_THING: component_object_model::structures::Guid =
    component_object_model::structures::Guid {
        data1: 0x0000000a,
        data2: 0x000b,
        data3: 0x000c,
        data4: [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x10],
    };
";
    assert_eq!(
        constants_in(text)
            .filter(Constant::is_a_length)
            .map(|constant| constant.documented)
            .collect::<Vec<_>>(),
        ["D::Array"]
    );
    let constants: Vec<(&str, Option<String>)> = constants_in(text)
        .map(|constant| (constant.documented, constant.noted()))
        .collect();
    let noted = [
        ("PATH", "text Software\\Microsoft"),
        ("LEVEL", "-5"),
        ("E_FAIL", "2147500037"),
        ("HALF", "float 1056964608"),
        ("QUARTER", "double 4598175219545276416"),
        ("MASK", "255"),
        ("FORMAT", "text a \"%s\""),
        ("WIDE", "3940"),
        ("D::Array", "8"),
        ("IID_IThing", "id 10 11 12 1 2 3 4 5 6 7 16"),
    ];
    assert_eq!(
        constants,
        noted.map(|(documented, noted)| (documented, Some(noted.to_string())))
    );
    assert_eq!(
        Constant {
            documented: "X",
            ty: "u32",
            value: "more"
        }
        .noted(),
        None
    );
    // One number in as many bits, whatever its sign: 32 of them where they hold it.
    assert_eq!(
        [
            "-1",
            "4294967295",
            "-4294967296",
            "18446744069414584320",
            "5",
            "x"
        ]
        .map(bits_of),
        [
            Some(4294967295),
            Some(4294967295),
            Some(18446744069414584320),
            Some(18446744069414584320),
            Some(5),
            None
        ]
    );
}

/// The crate whose constants the facts made up here are of, and what C notes of the methods and the structure they are of.
const COM: &str = "component_object_model";
const OF_METHODS: &[&str] = &[
    "C entry I::A=24",
    "C type I::A=1",
    "C size S=12",
    "C alignment S=4",
    "C field S.First=0",
    "C field S.Last=8",
];

/// Returns what is told of a header that has what the COM crate declares, but for `other`: a fact's name with what the header has in its place.
fn of_com(entries: &[Entry<'_>], layouts: &[Layout<'_>], other: &[(&str, &str)]) -> Vec<String> {
    let constants = constants_of(COM);
    let word = |constant: &Constant<'_>| {
        if constant.is_a_length() {
            Word::Length
        } else {
            Word::Constant
        }
    };
    let declared = constants.iter().map(|constant| {
        format!(
            "{OF_C}{} {}={}",
            word(constant).text(),
            constant.documented,
            constant.noted().expect("a value")
        )
    });
    let otherwise = |line: String| {
        let note = note_of(&line).expect("a note");
        other
            .iter()
            .find(|(name, _)| *name == note.name)
            .map_or(line.clone(), |(_, value)| {
                format!("{OF_C}{} {}={value}", note.of.text(), note.name)
            })
    };
    let more = other
        .iter()
        .map(|(_, more)| *more)
        .filter(|more| more.starts_with(OF_C))
        .map(str::to_string);
    facts_differing(
        &[COM],
        &[entries],
        &[layouts],
        "",
        &declared
            .chain(OF_METHODS.iter().map(ToString::to_string))
            .map(otherwise)
            .chain(more)
            .collect::<Vec<_>>(),
    )
}

#[test]
fn each_name_is_what_the_headers_declare() {
    let (table, laid_out) = (
        [("I", "I::A", 24), ("J", "I::A", 24)],
        [("S", [12, 4], &[("First", 0), ("Last", 8)][..])],
    );
    assert_eq!(of_com(&table, &laid_out, &[]), Vec::<String>::new());
    let otherwise = |name: &str, both: &str| {
        vec![format!(
            "{name} {both} are what it is here and what the header has, and nothing says why"
        )]
    };
    assert_eq!(
        of_com(&table, &laid_out, &[("E_FAIL", "-3")]),
        otherwise("efail", "2147500037 and -3")
    );
    assert_eq!(
        of_com(&table, &laid_out, &[("E_FAIL", "-2147467259")]),
        Vec::<String>::new(),
        "a status, whose bits are 0x80004005"
    );
    assert_eq!(
        of_com(&table, &laid_out, &[("GUID::Data4", "7")]),
        otherwise("guid::data4", "8 and 7")
    );
    assert_eq!(
        of_com(&[("I", "I::A", 24), ("J", "I::A", 32)], &laid_out, &[]),
        otherwise("i::a", "in the table of J at 32 and 24")
    );
    assert_eq!(
        of_com(&table, &[("S", [16, 8], &[("First", 4), ("Last", 8)])], &[]),
        [
            otherwise("s", "16 and 12"),
            otherwise("s", "aligned at 8 and 4"),
            otherwise("s.first", "4 and 0")
        ]
        .concat()
    );
    // A type that is not the header's, and what the headers say nothing of, or of nothing here.
    let of_nothing = |name: &str, of: &str| {
        format!(
            "{name} {of} is what the header says of a name, and nothing here is of it, and nothing says why"
        )
    };
    let not_there = |name: &str, of: &str| {
        format!("{name} {of} is what the headers say nothing of, and nothing says why")
    };
    assert_eq!(
        of_com(&[], &laid_out, &[]),
        [of_nothing("i::a", "entry"), of_nothing("i::a", "type")]
    );
    assert_eq!(
        of_com(&[&table[..], &[("I", "I::B", 32)]].concat(), &laid_out, &[]),
        [not_there("i::b", "entry"), not_there("i::b", "type")]
    );
    assert_eq!(
        of_com(
            &table,
            &laid_out,
            &[
                ("", "C constant E_MORE=1"),
                ("", "C more"),
                ("", "C in I::A a=1")
            ]
        ),
        ["c in i::a a=1", "c more"]
            .map(|line| format!(
                "{line} is a line of C's that says nothing of the headers, and nothing says why"
            ))
            .into_iter()
            .chain([of_nothing("emore", "constant")])
            .collect::<Vec<_>>()
    );
    // An export's type is held where its library is among those tested, and a parameter's length is as its page has it.
    let told = facts_differing(
        &["direct3d_12"],
        &[],
        &[],
        "",
        &["C type D3D12CreateDevice=0".to_string()],
    );
    assert!(told.contains(&"d3d12createdevice 1 and 0 are what it is here and what the header has, and nothing says why".to_string()));
    assert!(
        told.iter()
            .all(|line| !line.contains("clearrendertargetview("))
            && told
                .iter()
                .any(|line| line.starts_with("d3d12highestshadermodel")
                    || line.starts_with("d3dhighestshadermodel")),
        "a length its page has, and what MinGW has otherwise"
    );
}

/// Checks that the type of each field is the header's, but of an array of arrays, which is one array here.
#[test]
fn the_type_of_an_array_of_arrays_is_another() {
    let told = |values: [&str; 3]| -> Vec<String> {
        let notes: Vec<String> = ["Plain", "Of", "OfThose"]
            .iter()
            .zip(values)
            .map(|(field, value)| format!("C type D3D_SHADER_MACRO.{field}={value}"))
            .collect();
        let told = facts_differing(
            &["direct3d_common"],
            &[],
            &[],
            "struct D3D_SHADER_MACRO { int Plain; int Of[2]; int OfThose[2][3]; };",
            &notes,
        );
        told.into_iter()
            .filter_map(|line| {
                Some(
                    line.strip_prefix("d3dshadermacro.")?
                        .split_once(" are what it is here and what the header has")?
                        .0
                        .to_string(),
                )
            })
            .collect()
    };
    assert_eq!(
        told(["1 int", "1 int [2]", "0 int [6]"]),
        Vec::<String>::new()
    );
    assert_eq!(
        told(["0 int", "0 int [2]", "1 int [6]"]),
        ["of 1 and 0", "ofthose 0 and 1", "plain 1 and 0"]
    );
}

#[test]
fn an_object_is_named_by_the_order_it_is_met_in() {
    let named = by_order(
        [
            "C in I::A This=object 80",
            "C in I::A Object=object 64",
            "C out I::A return=80",
            "C out I::A Object=object 80",
            "C in I::A Room=room 64",
        ]
        .map(str::to_string)
        .to_vec(),
    );
    assert_eq!(
        named,
        [
            "C in I::A This=object #0",
            "C in I::A Object=object #1",
            "C out I::A return=80",
            "C out I::A Object=object #0",
            "C in I::A Room=room 64"
        ]
    );
}

#[test]
fn every_word_is_both_written_and_read() {
    let written = |words: &[&str]| {
        words_differing(
            &words
                .iter()
                .map(|word| format!("C word {word}=0"))
                .chain(["C size S=12".to_string()])
                .collect::<Vec<_>>(),
        )
    };
    let words: Vec<&str> = WORDS.iter().map(|(_, word)| *word).collect();
    assert_eq!(written(&words), Vec::<String>::new());
    assert_eq!(
        written(&words[1..]),
        ["in is a word read, and C writes it never"]
    );
    assert_eq!(
        written(&[&words[..], &["more"]].concat()),
        ["more is a word C writes, and none reads"]
    );
    assert!(
        WORDS
            .iter()
            .all(|(word, written)| word.text() == *written && Word::of(written) == Some(*word)),
        "each word has one text, and each text one word"
    );
}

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
