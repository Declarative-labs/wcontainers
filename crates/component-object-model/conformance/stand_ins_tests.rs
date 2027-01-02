//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A stand-in for each thing a check says, wrong in that alone, which the check must refuse; and the same made right, which it must not.
//!
//! The checks are listed by the type of what they say (said.rs): one with no arm here, or a variant no check makes, does not compile.
#![cfg(test)]

use super::declared::ID_OF;
use super::drives::{
    Design, NotCompared, answers_not_compared, answers_not_known, differences_through_both_glues,
    every_method_answers, interfaces_answered_otherwise,
};
use super::interfaces::{Interfaces, constants_of, key_of};
use super::logged::logged_tests::RECORDED;
use super::made_up::{CERTIFICATE, DATA, EXTRA, LOGS, MadeUp, PRIORITY, Wrong, forget, suite};
use super::said::Said;
use super::shown::shown_tests::suite as shown_by;
use super::{arguments, documented, limits, logged, otherwise, said, shown, swept, whole};

/// What a check tells of the stand-in made right, and of the one wrong in one thing.
type Told = [Vec<String>; 2];

/// One call of a method, in all its rounds, and what the suite made for it.
struct Call<'a> {
    alias: &'a str,
    place: &'a str,
    /// The kind it is called on.
    kind: &'a str,
    /// What its label ends with.
    more: &'a str,
}

impl Call<'_> {
    /// Returns the lines of a round that answers `answer`, logs `arguments`, and has the objects `asked` say which they are.
    fn round(&self, answer: &str, arguments: &str, asked: &[&str]) -> Vec<String> {
        let own = format!("{}({arguments}) on #{}@0", self.place, self.kind);
        let received: Vec<String> = [own]
            .into_iter()
            .chain(asked.iter().map(|object| format!("I::Get() on {object}")))
            .collect();
        vec![
            format!("{} -> {answer}", self.place),
            self.received(&format!("{received:?}")),
        ]
    }

    /// Returns the lines of a round that answers `answer` and logs `arguments`, of which C notes `notes`, each what it is a note of and the rest.
    fn noted(&self, answer: &str, arguments: &str, notes: &[&str]) -> Vec<String> {
        let own = format!("{}({arguments}) on #{}@0", self.place, self.kind);
        let received: Vec<String> = [own]
            .into_iter()
            .chain(
                notes
                    .iter()
                    .filter_map(|note| note.split_once(' '))
                    .map(|(of, rest)| format!("C {of} {} {rest}", self.place)),
            )
            .collect();
        vec![
            format!("{} -> {answer}", self.place),
            self.received(&format!("{received:?}")),
        ]
    }

    /// Returns what is told of the call where C notes `notes` of it.
    fn read_by_c(&self, answer: &str, arguments: &str, notes: &[&str]) -> Vec<String> {
        said::told(
            documented::misread(
                self.alias,
                &(self.noted(answer, arguments, notes), Vec::new()),
            )
            .0,
        )
    }

    fn received(&self, received: &str) -> String {
        format!(
            "{} on {}{}: the implementation received {received}",
            self.place, self.kind, self.more
        )
    }

    /// Returns what the reference tells of the method, called by `lines` alone.
    fn told(&self, lines: &[String]) -> Vec<String> {
        self.told_at(lines, &[])
    }

    fn told_at(&self, lines: &[String], limits: &[String]) -> Vec<String> {
        of(
            self.place,
            said::told(whole::shortages(self.alias, lines, limits, &[(self.kind, 2, "")]).0),
        )
    }
}

/// Returns what of `told` is of the method at `place`.
fn of(place: &str, told: Vec<String>) -> Vec<String> {
    told.into_iter()
        .filter(|line| {
            line.split(' ')
                .next()
                .is_some_and(|word| key_of(word) == key_of(place))
        })
        .collect()
}

const LATENCY: Call<'static> = Call {
    alias: "directx_graphics_infrastructure",
    place: "IDXGIDevice1::SetMaximumFrameLatency",
    kind: "directx_graphics_infrastructure::Device",
    more: "",
};
const QUEUE: Call<'static> = Call {
    alias: "direct3d_12",
    place: "ID3D12CommandQueue::Signal",
    kind: "direct3d_12::CommandQueue",
    more: "",
};
const LISTS: Call<'static> = Call {
    alias: "direct3d_12",
    place: "ID3D12CommandQueue::ExecuteCommandLists",
    kind: "direct3d_12::CommandQueue",
    more: "",
};
const NULLED: Call<'static> = Call {
    more: " with every object element and optional list none",
    ..LISTS
};
const COPY: Call<'static> = Call {
    alias: "direct3d_12",
    place: "ID3D12GraphicsCommandList::CopyBufferRegion",
    kind: "direct3d_12::GraphicsCommandList",
    more: "",
};
const BARRIER: Call<'static> = Call {
    alias: "direct3d_12",
    place: "ID3D12GraphicsCommandList::ResourceBarrier",
    kind: "direct3d_12::GraphicsCommandList",
    more: "",
};
const MODE: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode",
    kind: "direct3d_11::VideoContext",
    more: "",
};
const PREDICATION: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11DeviceContext::SetPredication",
    kind: "direct3d_11::DeviceContext",
    more: "",
};
const FLUSH: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11DeviceContext::Flush",
    kind: "direct3d_11::DeviceContext",
    more: "",
};
const SAMPLERS: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11DeviceContext::PSGetSamplers",
    kind: "direct3d_11::DeviceContext",
    more: "",
};
const LAYOUT: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11DeviceContext::SOSetTargets",
    kind: "direct3d_11::DeviceContext",
    more: "",
};
const MESSAGE: Call<'static> = Call {
    alias: "direct3d_11",
    place: "ID3D11InfoQueue::AddApplicationMessage",
    kind: "direct3d_11::InfoQueue",
    more: "",
};
const SESSION: Call<'static> = Call {
    alias: "direct3d_11",
    place: CERTIFICATE,
    kind: "direct3d_11::CryptoSession",
    more: "",
};

/// Returns what is told of tables whose entries lie as `laid_out` has them, of headers whose one table has two.
fn entries(laid_out: &[(&str, &str, usize)]) -> Vec<String> {
    let noted = [
        "C entry I::A=24",
        "C type I::A=1",
        "C entry I::B=32",
        "C type I::B=1",
    ]
    .map(str::to_string);
    documented::facts_differing(&[], &[laid_out], &[], "", &noted)
        .iter()
        .map(|told| told.replace(&Said::Unexplained.to_string(), ""))
        .collect()
}

/// Returns what is told of headers that hold `text`, where C notes `noted` of them.
fn declared(text: &str, noted: &[&str]) -> Vec<String> {
    plain(&documented::facts_differing(
        &["direct3d_common"],
        &[],
        &[],
        text,
        &noted.iter().map(ToString::to_string).collect::<Vec<_>>(),
    ))
}

/// Returns `told` without that nothing says why.
fn plain(told: &[String]) -> Vec<String> {
    told.iter()
        .map(|told| told.replace(&Said::Unexplained.to_string(), ""))
        .collect()
}

/// Returns C's notes of an object asked for the interface `id`, which answers with `status` and `object`.
fn asks(id: &str, status: &str, object: &str) -> [String; 4] {
    [
        ("in", "This", "object 7"),
        ("in", "riid", id),
        ("out", "return", status),
        ("out", "ppvObject", object),
    ]
    .map(|(of, name, value)| format!("C {of} {} {name}={value}", documented::ASKS))
}

/// Returns what is told of an object of Direct3D 12 for each interface, each answered but those `unanswered` and refused but those `unrefused`.
fn answers(unanswered: &[&str], unrefused: &[&str]) -> Vec<String> {
    let ids = ["direct3d_common", "direct3d_12"]
        .into_iter()
        .flat_map(constants_of)
        .filter(|constant| constant.documented.starts_with(ID_OF));
    let of = |documented: &str, id: &str| {
        [
            Some(asks(id, "0", "object 8")).filter(|_| !unanswered.contains(&documented)),
            Some(asks(id, documented::E_NOINTERFACE, "null"))
                .filter(|_| !unrefused.contains(&documented)),
        ]
        .into_iter()
        .flatten()
        .flatten()
        .collect::<Vec<_>>()
    };
    plain(&documented::answered_otherwise(
        "direct3d_12",
        &ids.flat_map(|constant| of(constant.documented, &constant.noted().unwrap_or_default()))
            .collect::<Vec<_>>(),
    ))
}

/// The ids of the interfaces no object the suite of Direct3D 12 makes is of.
const OF_NO_KIND: [&str; 2] = ["IID_ID3DBlob", "IID_ID3DDestructionNotifier"];

/// Returns what is told where C writes the words of a note but `less`, and `more`.
fn by_words(less: &str, more: &[&str]) -> Vec<String> {
    let words = [
        "in",
        "out",
        "entry",
        "type",
        "constant",
        "length",
        "size",
        "alignment",
        "field",
        "word",
        "null",
        "memory",
        "object",
        "text",
        "id",
        "list",
        "room",
        "float",
        "double",
    ];
    documented::words_differing(
        &words
            .iter()
            .filter(|word| **word != less)
            .chain(more)
            .map(|word| format!("C word {word}=0"))
            .collect::<Vec<_>>(),
    )
}

/// Returns what is told of a call of one argument of which C notes `right`, and of one of which it notes `wrong`.
fn by_notes(right: [&str; 2], wrong: &[&str]) -> Told {
    [&right[..], wrong].map(|notes| LATENCY.read_by_c("Ok(())", "max_latency=2", notes))
}

/// Returns what the reference tells of one round of `call` answering `answer`, by each of the arguments.
fn by_arguments(call: &Call<'_>, answer: &str, arguments: [&str; 2]) -> Told {
    arguments.map(|arguments| call.told(&call.round(answer, arguments, &[])))
}

/// Returns what it tells of a call of two rounds, by the last argument of each: a Boolean's.
fn by_truths(rounds: [[bool; 2]; 2]) -> Told {
    rounds.map(|rounds| MODE.told(&rounds.iter().flat_map(|enable| MODE.round("nothing", &format!("video_processor=\"#direct3d_11::VideoProcessor@0\", stream_index=9, enable={enable}"), &[])).collect::<Vec<_>>()))
}

/// Returns what it tells of a copy from the buffer `from`, at the offset `at`.
fn of_a_copy(from: &str, at: u32) -> Vec<String> {
    COPY.told(&COPY.round("nothing", &format!("dst_buffer=\"#direct3d_12::Resource@0\", dst_offset=2, src_buffer=\"#direct3d_12::Resource@{from}\", src_offset={at}, num_bytes=4"), &[]))
}

/// Returns `count` lists of commands as the log names them, each its own.
fn lists_of(count: usize) -> String {
    (0..count)
        .map(|at| format!("\"#direct3d_12::GraphicsCommandList@{at}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Returns what it tells of the call that passes each list of commands none, by its rounds' lists.
fn of_nulled(rounds: &[&str]) -> Vec<String> {
    NULLED.told(
        &rounds
            .iter()
            .flat_map(|lists| NULLED.round("nothing", &format!("command_lists=[{lists}]"), &[]))
            .collect::<Vec<_>>(),
    )
}

/// Returns what it tells of a call that answers two samplers, asked which they are as `asked`.
fn of_samplers(asked: &[&str]) -> Vec<String> {
    SAMPLERS.told(&SAMPLERS.round(
        "[Some(an object), Some(an object)]",
        "start_slot=2, num_samplers=3",
        asked,
    ))
}

/// Returns what it tells of a call that wrote `wrote` of the caller's bytes and logged them as `logged`.
fn of_bytes(wrote: &str, logged: &str) -> Vec<String> {
    let mut lines = SESSION.round("Ok(())", &format!("certificate=\"{logged}\""), &[]);
    lines.insert(1, format!("{CERTIFICATE} wrote {wrote}"));
    SESSION.told(&lines)
}

/// Returns what it tells of the objects of one kind the suite made.
fn of_made(count: usize, by: &str) -> Vec<String> {
    let kind = "direct3d_12::Fence";
    of(
        kind,
        said::told(whole::shortages("direct3d_12", &[], &[], &[(kind, count, by)]).0),
    )
}

/// Returns what is told of the answers of the drive at `at`, of the three in which an implementation answers otherwise.
fn of_otherwise(alias: &str, at: usize, answers: &[(&str, &str)]) -> Vec<String> {
    let mut drives = [Vec::new(), Vec::new(), Vec::new()];
    drives[at].extend(
        answers
            .iter()
            .map(|(place, answer)| format!("{place} -> {answer}")),
    );
    let left_out = Said::LeftOutOfADrive.to_string();
    said::told(otherwise::answered_otherwise(alias, &drives).0)
        .into_iter()
        .filter(|line| {
            !line.ends_with(&left_out) && answers.iter().any(|(place, _)| line.starts_with(place))
        })
        .collect()
}

/// The two of d3dcommon.h's methods a call of which reaches an implementation, with each choice of their arguments.
const LISTED: [(&str, &str, &str); 4] = [
    ("ID3DBlob::GetBufferSize", "", "called"),
    (
        "ID3DDestructionNotifier::UnregisterDestructionCallback",
        "",
        "called",
    ),
    (
        "ID3DDestructionNotifier::UnregisterDestructionCallback",
        "callback_id",
        "0",
    ),
    (
        "ID3DDestructionNotifier::UnregisterDestructionCallback",
        "callback_id",
        "other",
    ),
];

/// Returns what is told of a hostile implementation that lists those, and of one that lists `other`.
fn by_lists(other: &[(&str, &str, &str)], never: &[(&str, &str, &str)]) -> Told {
    [
        arguments::differences("direct3d_common", &LISTED, &[]),
        arguments::differences("direct3d_common", other, never),
    ]
}

/// Returns what is told of the rows a suite's limit drive has of one method, by each list of them.
fn by_rows(place: &'static str, rows: [&[(&'static str, Option<&'static str>, bool)]; 2]) -> Told {
    rows.map(|rows| {
        of(
            place,
            limits::differences(
                "direct3d_12",
                &rows
                    .iter()
                    .map(|(what, answer, asked)| (place, *what, *answer, *asked))
                    .collect::<Vec<_>>(),
            ),
        )
    })
}

const SIGNATURE: &str = "ID3D12Device::CreateRootSignature";
const SIGNATURE_ROW: (&str, Option<&str>, bool) =
    ("count blobLengthInBytes", Some("Err(0x80070057)"), false);

/// Returns what is told of a recorder that logs every argument, and of one whose text has `to` for `from`.
fn by_text(check: fn(&str, &str) -> Vec<String>, [from, to]: [&str; 2]) -> Told {
    [
        check("direct3d_common", RECORDED),
        check("direct3d_common", &RECORDED.replacen(from, to, 1)),
    ]
}

/// Returns what is told of a recorder of one Direct3D 12 method that logs a GPU address as `shown`.
fn of_an_address(shown: &str) -> Vec<String> {
    let text = format!(
        "\nimpl<A: Recorded> direct3d_12::GraphicsCommandList for RecordedGraphicsCommandList<A> {{\n    fn set_compute_root_constant_buffer_view(&self, root_parameter_index: u32, buffer_location: G) {{\n        record(format!(\"{{}}(root_parameter_index={{:?}})\", P, root_parameter_index)); record_arguments(format!(\"{{}}(root_parameter_index={{:?}}, buffer_location={{:?}})\", P, root_parameter_index, {shown}), &format!(\" on {{}}\", named(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND, self.identity())));\n    }}\n}}\n"
    );
    of(
        "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView",
        logged::unlogged("direct3d_12", &text),
    )
}

/// Returns what is told of one Direct3D 12 method whose structure a recorder logs as `shown`.
fn of_a_structure(shown: &str) -> Vec<String> {
    let text = format!(
        "\nimpl<A: Recorded> direct3d_12::Device for RecordedDevice<A> {{\n    fn create_compute_pipeline_state(&self, desc: D, riid: &Guid) {{\n        record_arguments(format!(\"{{}}(desc={{:?}}, riid={{:?}})\", P, {shown}, riid), &format!(\" on {{}}\", named(direct3d_12::names::DEVICE_KIND, self.identity())));\n    }}\n}}\n"
    );
    of(
        "ID3D12Device::CreateComputePipelineState",
        logged::unlogged("direct3d_12", &text),
    )
}

const DESIGN: Design<'static> = Design {
    refused: &[],
    extra: &[(PRIORITY, EXTRA), (DATA, EXTRA)],
    others: &[],
};

/// Returns what a run through both glues tells of a right implementation, and of one wrong as `wrong` says.
fn by_glues(wrong: Wrong) -> Told {
    [Wrong::Nothing, wrong].map(|wrong| {
        differences_through_both_glues(
            &suite(),
            || MadeUp::through_glues(wrong),
            &suite(),
            MadeUp::default,
            LOGS,
            &DESIGN,
        )
    })
}

/// Returns what it tells of a right implementation, and of one said to differ as `design` says.
fn by_design(design: &Design<'_>) -> Told {
    [&DESIGN, design].map(|design| {
        differences_through_both_glues(
            &suite(),
            || MadeUp::through_glues(Wrong::Nothing),
            &suite(),
            MadeUp::default,
            LOGS,
            design,
        )
    })
}

/// Returns what is told of a recorder's own answers where no drive compares them, by each of the lists that hold them.
fn by_held(wrong: Wrong, lists: [NotCompared<'_>; 2]) -> Told {
    lists.map(|held| {
        forget();
        answers_not_compared(&suite(), || MadeUp::wrong(wrong), LOGS, held)
    })
}

const HELD: NotCompared<'static> = NotCompared {
    answers: &[],
    logged: &[],
    unmade: &[],
};

/// Returns what the check that says `said` tells of a stand-in made right, and of one wrong in that alone.
fn stand_ins(said: Said) -> Told {
    match said {
        Said::IsZero => by_arguments(&LATENCY, "Ok(())", ["max_latency=2", "max_latency=0"]),
        Said::IsFalse => by_truths([[true, false], [false, false]]),
        Said::IsNone => by_arguments(&PREDICATION, "nothing", ["predicate=\"#direct3d_11::Predicate@0\", predicate_value=true", "predicate=\"none\", predicate_value=true"]),
        Said::IsAnEmptyText => by_arguments(&MESSAGE, "Ok(())", ["severity=InfoQueueMessageSeverity(2), description=known3", "severity=InfoQueueMessageSeverity(2), description="]),
        Said::IsAnEmptyList => [2, 0].map(|count| LISTS.told(&LISTS.round("nothing", &format!("command_lists=[{}]", lists_of(count)), &[]))),
        Said::IsAFailure => ["Ok(())", "Err(HResult(-1))"].map(|answer| LATENCY.told(&LATENCY.round(answer, "max_latency=2", &[]))),
        Said::IsOfAnotherKind => by_arguments(&QUEUE, "Ok(())", ["fence=\"#direct3d_12::Fence@0\", value=2", "fence=\"#direct3d_12::Device@0\", value=2"]),
        Said::FieldNotShown => ["flags: ResourceBarrierFlags(1), ", ""].map(|flags| BARRIER.told(&BARRIER.round("nothing", &format!("barriers=[ResourceBarrier {{ {flags}anonymous: Uav(ResourceUavBarrier {{ resource: #direct3d_12::Resource@0 }}) }}]"), &[]))),
        Said::NothingNotShown => ["nothing", "1"].map(|answer| FLUSH.told(&FLUSH.round(answer, "", &[]))),
        Said::AnswerNotShown => ["Ok(())", "Ok(()) more"].map(|answer| LATENCY.told(&LATENCY.round(answer, "max_latency=2", &[]))),
        Said::ArgumentNotShown => by_arguments(&LATENCY, "Ok(())", ["max_latency=2", "max_latency=two"]),
        Said::ArgumentsNotEnded => by_arguments(&LATENCY, "Ok(())", ["max_latency=2", "max_latency=2, more=3"]),
        Said::ReceiverNotShown => [" on #directx_graphics_infrastructure::Device@0", ""].map(|on| LATENCY.told(&[format!("{} -> Ok(())", LATENCY.place), LATENCY.received(&format!("[\"{}(max_latency=2){on}\"]", LATENCY.place))])),
        Said::AnswerNotCompared => [0, 1].map(|from| LATENCY.told(&[LATENCY.round("Ok(())", "max_latency=2", &[]), LATENCY.round("Ok(())", "max_latency=2", &[])[from..].to_vec()].concat())),
        Said::NotLogged => ["[\"IDXGIDevice1::SetMaximumFrameLatency(max_latency=2) on #directx_graphics_infrastructure::Device@0\"]", "[]"].map(|received| LATENCY.told(&[format!("{} -> Ok(())", LATENCY.place), LATENCY.received(received)])),
        Said::BytesNotWritten => ["[2, 31]", "[2, 0]"].map(|wrote| of_bytes(wrote, "2 bytes")),
        Said::BytesOfAnotherLength => ["2 bytes", "3 bytes"].map(|logged| of_bytes("[2, 31]", logged)),
        Said::NotAsked => [of_samplers(&["#direct3d_11::SamplerState@0", "#direct3d_11::SamplerState@1"]), of_samplers(&["#direct3d_11::SamplerState@0"])],
        Said::OneObjectAnswered => ["1", "0"].map(|second| of_samplers(&["#direct3d_11::SamplerState@0", &format!("#direct3d_11::SamplerState@{second}")])),
        Said::OneObjectPassed => ["1", "0"].map(|from| of_a_copy(from, 3)),
        Said::NotHeld => ["1", "new0"].map(|from| of_a_copy(from, 3)),
        Said::OneValue => [3, 2].map(|at| of_a_copy("1", at)),
        Said::NeverFalse => by_truths([[true, false], [true, true]]),
        Said::OneElement => [2, 1].map(|count| LISTS.told(&LISTS.round("nothing", &format!("command_lists=[{}]", lists_of(count)), &[]))),
        Said::OneLength => {
            // (Two lists of one length that one parameter counts are none.)
            let of = |bytes: &str| {
                let call = Call { alias: "direct3d_11", place: "ID3D11Device::CreateInputLayout", kind: "direct3d_11::Device", more: "" };
                let element = |at: u32| format!("InputElementDesc {{ semantic_name: \"known{at}\", semantic_index: {}, format: Format({}), input_slot: {}, aligned_byte_offset: {}, input_slot_class: InputClassification({}), instance_data_step_rate: {} }}", at + 1, at + 2, at + 3, at + 4, at + 5, at + 6);
                call.told(&call.round("Ok(an object)", &format!("input_element_descs=[{}, {}], shader_bytecode_with_input_signature=[{bytes}]", element(2), element(12)), &["#direct3d_11::InputLayout@0"]))
            };
            let together = LAYOUT.told(&LAYOUT.round("nothing", "so_targets=[\"#direct3d_11::Buffer@0\", \"#direct3d_11::Buffer@1\"], offsets=[2, 3]", &[]));
            [[of("2, 3, 4"), together].concat(), of("2, 3")]
        }
        Said::NeverNone => [of_nulled(&["\"none\", \"none\"", &format!("\"none\", {}", lists_of(1))]), of_nulled(&[&format!("\"none\", {}", lists_of(1))])],
        Said::NeverNoneBefore => [of_nulled(&["\"none\", \"none\"", &format!("\"none\", {}", lists_of(1))]), of_nulled(&["\"none\", \"none\"", &format!("{}, \"none\"", lists_of(1))])],
        Said::CallsNoMethod => [LATENCY.place, "IDXGIDevice1::SetMaximumFrameLatencies"].map(|place| {
            let call = Call { place, ..LATENCY };
            call.told(&call.round("Ok(())", "max_latency=2", &[]))
        }),
        Said::NotCompared => [LATENCY.told(&LATENCY.round("Ok(())", "max_latency=2", &[])), LATENCY.told(&[])],
        Said::NotNulled => {
            let called = LISTS.round("nothing", &format!("command_lists=[{}]", lists_of(2)), &[]);
            let nulled = NULLED.round("nothing", "command_lists=[\"none\", \"none\"]", &[]);
            [LISTS.told(&[called.clone(), nulled].concat()), LISTS.told(&called)]
        }
        Said::NeverLong | Said::OneObjectAtALimit => {
            let called = LISTS.round("nothing", &format!("command_lists=[{}]", lists_of(2)), &[]);
            let limit = |lists: &str| vec![format!("{} count NumCommandLists: the implementation received {:?}", LISTS.place, [format!("{}(command_lists=[{lists}]) on #direct3d_12::CommandQueue@0", LISTS.place)])];
            let wrong = if said == Said::NeverLong { lists_of(2) } else { format!("{}, {}", lists_of(3), lists_of(1)) };
            [lists_of(4), wrong].map(|lists| LISTS.told_at(&called, &limit(&lists)))
        }
        Said::NeverMade => [2, 0].map(|count| of_made(count, "ID3D12Device::CreateFence")),
        Said::MadeOnce => [2, 1].map(|count| of_made(count, "ID3D12Device::CreateFence")),
        Said::MadeById => {
            let of = |kind: &str, by: &str| of(kind, said::told(whole::shortages("direct3d_11", &[], &[], &[(kind, 2, by)]).0));
            ["ID3D11Device::CreateBuffer", "ID3D11Device5::CreateFence for Buffer"].map(|by| of("direct3d_11::Buffer", by))
        }
        Said::LeftOutOfADrive => {
            let answered = || vec![format!("{} -> Err(HResult(-3))", LATENCY.place)];
            [answered(), Vec::new()].map(|last| of(LATENCY.place, said::told(otherwise::answered_otherwise(LATENCY.alias, &[answered(), answered(), last]).0)))
        }
        Said::DoesNotFail => ["Err(HResult(-3))", "Ok(())"].map(|answer| of_otherwise(LATENCY.alias, 0, &[(LATENCY.place, answer)])),
        Said::FailsAsAnother => ["-4", "-3"].map(|code| of_otherwise(LATENCY.alias, 0, &[(LATENCY.place, "Err(HResult(-3))"), ("IDXGIDevice::SetGPUThreadPriority", &format!("Err(HResult({code}))"))])),
        Said::IsSomething => ["0", "7"].map(|answer| of_otherwise("direct3d_12", 1, &[("ID3D12Fence::GetCompletedValue", answer)])),
        Said::DoesNotEndInNone => ["None", "an object"].map(|last| of_otherwise("direct3d_11", 2, &[("ID3D11DeviceContext::VSGetConstantBuffers", &format!("[an object, {last}]"))])),
        Said::Unexplained => {
            let kind = "direct3d_12::Fence";
            [2, 1].map(|count| of(kind, whole::differences("direct3d_12", &[], &[], &[(kind, count, "")])))
        }
        Said::NotSo => {
            // (No method hands a blob out, as is said with a reason.)
            let kind = "direct3d_common::Blob";
            [0, 2].map(|count| of(kind, whole::differences("direct3d_12", &[], &[], &[(kind, count, "")])))
        }
        Said::NotListed => by_lists(&LISTED[1..], &[]),
        Said::ListedAndLeftOut => by_lists(&[LISTED.as_slice(), &[("ID3DBlob::GetBufferPointer", "", "called")]].concat(), &[]),
        Said::OfNoForm => {
            let of = |ty: &str| said::told(arguments::differences_in(&Interfaces::read([("direct3d_12", format!("pub trait Device {{ fn draw(&self, count: {ty}); }}").as_str())]), "direct3d_12", &[], &[("ID3D12Device::Draw", "", "called"), ("ID3D12Device::Draw", "count", "0"), ("ID3D12Device::Draw", "count", "other")], &[]));
            [of("u32"), of("Missing")]
        }
        Said::ChoiceNotListed => by_lists(&LISTED[..3], &[]),
        Said::ChoiceNotAllowed => by_lists(&[LISTED.as_slice(), &[("ID3DBlob::GetBufferSize", "size", "0")]].concat(), &[]),
        Said::ListedAsNoMethod => by_lists(&[LISTED.as_slice(), &[("ID3DBlob::GetBuffer", "", "called")]].concat(), &[]),
        Said::NeverCrossesInOneList => by_lists(&LISTED, &LISTED[2..3]),
        Said::NotedAsAnother => ["b::names::BUFFER_KIND", "b::names::DEVICE_KIND"].map(|noted| arguments::arms_misnamed(&format!("match &a {{ b::AnyRef::Buffer(_) => {noted}, }}"))),
        Said::NotesNoArm => ["match &a { b::AnyRef::Buffer(_) => b::names::BUFFER_KIND, }", "match &a {}"].map(arguments::arms_misnamed),
        Said::CountsAtALimit => by_rows(SIGNATURE, [&[SIGNATURE_ROW], &[SIGNATURE_ROW, SIGNATURE_ROW]]),
        Said::FieldsAtALimit => {
            let rows = [("field desc.cs.shader_bytecode", SIGNATURE_ROW.1, false), ("field desc.cached_pso.cached_blob", SIGNATURE_ROW.1, false)];
            by_rows("ID3D12Device::CreateComputePipelineState", [&rows, &rows[1..]])
        }
        Said::RefusedOtherwise => by_rows(SIGNATURE, [&[SIGNATURE_ROW], &[(SIGNATURE_ROW.0, Some("[]"), false)]]),
        Said::AskedOtherwise => by_rows(SIGNATURE, [&[SIGNATURE_ROW], &[(SIGNATURE_ROW.0, SIGNATURE_ROW.1, true)]]),
        Said::LimitOfNoMethod => [SIGNATURE, "ID3D12Device::CreateNothing"].map(|place| of(place, limits::differences("direct3d_12", &[(place, SIGNATURE_ROW.0, SIGNATURE_ROW.1, false)]))),
        Said::NotWritten => by_text(logged::unlogged, ["fn get_buffer_size", "fn get_buffer_sizes"]),
        Said::ReceiverNotLogged => by_text(logged::unlogged, ["DESTRUCTION_NOTIFIER_KIND, self.identity()", "DESTRUCTION_NOTIFIER_KIND, other.identity()"]),
        Said::LoggedOtherwise => by_text(logged::unlogged, ["UNREGISTER, callback_id\n        ), ", "UNREGISTER, 0\n        ), "]),
        Said::LoggedByAnotherField => {
            let shown = |mask: &str| of_a_structure(&format!("format!(\"Desc {{{{ root: {{}}, node_mask: {{:?}} }}}}\", desc.root.as_ref().map(|object| named(K, object.identity())), desc.{mask})"));
            [shown("node_mask"), shown("flags")]
        }
        Said::LoggedAtAnotherPlace => ["buffer_location", "other"].map(|of| of_an_address(&format!("format!(\"{{}} at byte {{}}\", named(K, buffer_location.resource.identity()), {of}.offset)"))),
        Said::NotInTheLogOfCalls => by_text(logged::unlogged, ["callback_id={:?}", "callback_id"]),
        Said::NotUsed => by_text(logged::unused, ["callback_id={:?}", "callback_id"]),
        Said::ShownOfNoMethod | Said::ShownOtherwise | Said::ShowsNoAnswer => {
            let plain = "format!(\"{:?}\", &answer)";
            let wrong = match said {
                Said::ShownOfNoMethod => shown_by(plain, plain).replace("ID3D12_FENCE_GET", "ID3D12_FENCE_TAKE"),
                Said::ShownOtherwise => shown_by("format!(\"{:?}\", &other)", plain),
                _ => String::new(),
            };
            [shown_by(plain, plain), wrong].map(|suite| shown::misshown("direct3d_12", &suite))
        }
        Said::LimitsDrawnOtherwise => ["count blobLengthInBytes", "text pName"].map(|what| of(SIGNATURE, swept::limits_differing(&[(SIGNATURE, what)]))),
        Said::IdOtherwise => ["ID3D12Device::CreateFence", "I::M"].map(|named| of("ID3D12Device::CreateFence", swept::ids_differing(&[named]))),
        Said::OutsOtherwise => {
            let footprints = "ID3D12Device::GetCopyableFootprints";
            [swept::compared_differing(&[footprints], &[footprints]), swept::compared_differing(&[footprints], &[])]
        }
        Said::NotAsManyLines => by_glues(Wrong::LeavesOneOut),
        Said::Differs => by_glues(Wrong::AnswersAnother),
        Said::DoesNotDiffer => by_design(&Design { refused: &[DATA], ..DESIGN }),
        Said::ReceivedWithout => by_design(&Design { extra: &[(PRIORITY, EXTRA), (DATA, EXTRA), (DATA, "I::Get()")], ..DESIGN }),
        Said::DiffersAtALimit => by_glues(Wrong::ReceivesAnother),
        Said::UnreachedAtALimit => by_glues(Wrong::RefusesTheLimit),
        Said::NotDrivenPast => by_glues(Wrong::LimitNotDriven),
        Said::ReceivedPast => by_glues(Wrong::TakesMore),
        Said::AnsweredPast => by_glues(Wrong::AnswersMoreOtherwise),
        Said::LoggedAsAnother => [Wrong::Nothing, Wrong::LogsNoCall].map(|wrong| differences_through_both_glues(&suite(), || MadeUp::through_glues(Wrong::Nothing), &suite(), || MadeUp::wrong(wrong), LOGS, &DESIGN)),
        Said::NotReadByC => by_notes(["in This=object 13", "in MaxLatency=2"], &[]),
        Said::NotWhatCReads => by_notes(["in This=object 13", "in MaxLatency=2"], &["in This=object 13"]),
        Said::ReadByCAlone => by_notes(["in This=object 13", "in MaxLatency=2"], &["in This=object 13", "in MaxLatency=2", "in Flags=3"]),
        Said::NoNote => by_notes(["in This=object 13", "in MaxLatency=2"], &["in This=object 13", "in MaxLatency=2", "size S=3"]),
        Said::NotHandedOut | Said::StatusOtherwise | Said::HandedOutAlone => {
            let lowest = Call { place: "IDXGIDevice1::GetMaximumFrameLatency", ..LATENCY };
            let wrong = match said {
                Said::NotHandedOut => vec!["out return=0"],
                Said::StatusOtherwise => vec!["out return=1", "out pMaxLatency=2"],
                _ => vec!["out return=0", "out pMaxLatency=2", "out pMore=3"],
            };
            [vec!["out return=0", "out pMaxLatency=2"], wrong].map(|notes| lowest.read_by_c("Ok(2)", "", &[&["in This=object 13"], &notes[..]].concat()))
        }
        Said::ByteOtherwise => ["2", "3"].map(|byte| {
            let mut lines = SESSION.noted("Ok(())", "certificate=\"1 bytes\"", &["in This=object 13", "in CertificateSize=1", "in pCertificate=room 1", "out return=0", "out pCertificate=list 1", &format!("out pCertificate[0]={byte}")]);
            lines.insert(1, format!("{CERTIFICATE} wrote [2]"));
            said::told(documented::misread(SESSION.alias, &(lines, Vec::new())).0)
        }),
        Said::OfNoMethod | Said::AnswerNotNoted => {
            let latency = "IDXGIDevice1::GetMaximumFrameLatency";
            let other = if said == Said::OfNoMethod { "IDXGIDevice1::GetMaximumFrameLatencies" } else { latency };
            [(latency, vec![format!("{latency} -> Ok(2)")]), (other, Vec::new())].map(|(place, every)| {
                let own = [format!("{}(max_latency=2) on #{}@0", LATENCY.place, LATENCY.kind), format!("{place}() on #{}@0", LATENCY.kind)];
                let notes = [format!("C in {} This=object 13", LATENCY.place), format!("C in {} MaxLatency=2", LATENCY.place), format!("C out {} return=0", LATENCY.place), format!("C in {place} This=object 13"), format!("C out {place} return=0"), format!("C out {place} pMaxLatency=2")];
                let lines = vec![format!("{} -> Ok(())", LATENCY.place), LATENCY.received(&format!("{:?}", [&own[..], &notes].concat()))];
                said::told(documented::misread(LATENCY.alias, &(lines, every)).0)
            })
        }
        Said::NoObjectNamed => ["13", "14"].map(|other| {
            let fence = Call { place: "ID3D12Fence::GetCompletedValue", kind: "direct3d_12::Fence", ..QUEUE };
            let unlogged = format!("{:?}", [format!("C in {} This=object {other}", fence.place), format!("C out {} return=7", fence.place)]);
            let lines = [fence.noted("7", "", &["in This=object 13", "out return=7"]), vec![format!("{} -> 7", fence.place), fence.received(&unlogged)]].concat();
            said::told(documented::misread(fence.alias, &(lines, Vec::new())).0)
        }),
        Said::OneAddressForTwo => ["176", "160"].map(|from| {
            let notes = ["in This=object 192", "in pDstBuffer=object 160", "in DstOffset=2", &format!("in pSrcBuffer=object {from}"), "in SrcOffset=3", "in NumBytes=4"];
            COPY.read_by_c("nothing", "dst_buffer=\"#direct3d_12::Resource@0\", dst_offset=2, src_buffer=\"#direct3d_12::Resource@1\", src_offset=3, num_bytes=4", &notes)
        }),
        Said::NoFact => [&[][..], &["C more"]].map(|more: &[&str]| documented::facts_differing(&[], &[], &[], "", &more.iter().map(ToString::to_string).collect::<Vec<_>>()).iter().map(|told| told.replace(&Said::Unexplained.to_string(), "")).collect()),
        Said::OtherThanTheHeader => [32, 40].map(|at| entries(&[("I", "I::A", 24), ("I", "I::B", at)])),
        Said::NotInTheHeaders => [&[("I", "I::A", 24), ("I", "I::B", 32)][..], &[("I", "I::A", 24), ("I", "I::B", 32), ("I", "I::C", 40)]].map(entries),
        Said::OfNothingHere => [&[("I", "I::A", 24), ("I", "I::B", 32)][..], &[("I", "I::A", 24)]].map(entries),
        Said::LeftOut => ["struct D3D_SHADER_MACRO { int Name; };", "struct D3D_SHADER_MORE { int Name; };"].map(|text| declared(text, &[])),
        Said::TypeOtherwise => ["unsigned", "int"].map(|ty| declared(&format!("struct D3D_SHADER_MACRO {{ {ty} Name; }};"), &["C type D3D_SHADER_MACRO.Name=1 unsigned"])),
        Said::InAnotherOrder => [["Name", "Definition"], ["Definition", "Name"]].map(|[first, second]| declared(&format!("struct D3D_SHADER_MACRO {{ int {first}; int {second}; }};"), &[])),
        Said::AddressOtherwise => ["D3D12_GPU_VIRTUAL_ADDRESS", "UINT64"].map(|ty| {
            let text = format!("struct D3D12_INDEX_BUFFER_VIEW {{ {ty} BufferLocation; unsigned SizeInBytes; }};");
            plain(&documented::facts_differing(&["direct3d_12"], &[], &[&[("D3D12_INDEX_BUFFER_VIEW", [16, 8], &[])]], &text, &[]))
        }),
        Said::OfAnotherInteger => ["int", "unsigned"].map(|ty| declared(&format!("struct D3D_SHADER_MACRO {{ {ty} Name; }};"), &["C type D3D_SHADER_MACRO.Name=1 D3D_FEATURE_LEVEL"])),
        Said::CountedOtherwise => ["2", "3"].map(|counted| plain(&documented::answered_otherwise("", &["C in IUnknown::Release This=object 8", "C out IUnknown::Release return=2", &format!("C out IUnknown::Release references={counted}")].map(str::to_string)))),
        Said::AnsweredByAnotherStatus => ["0", "1"].map(|status| plain(&documented::answered_otherwise("", &asks("id 1", status, "object 8")))),
        // (What was noted before the objects were asked is no answer.)
        Said::NotOfCom => [&[][..], &["C in I::A This=object 7"]].map(|notes: &[&str]| {
            let is_asked = std::cell::Cell::new(false);
            let noted = || if is_asked.get() { notes.iter().map(ToString::to_string).collect() } else { vec!["C in I::B This=object 7".to_string()] };
            plain(&interfaces_answered_otherwise(&suite(), MadeUp::wrong(Wrong::Nothing), || is_asked.set(true), noted))
        }),
        // (No object of Direct3D 12 is a blob, or answers another notifier.)
        Said::AnsweredOfNoKind => [&OF_NO_KIND[..], &OF_NO_KIND[1..]].map(|unanswered| answers(unanswered, &[])),
        Said::NeverAnswered => [&OF_NO_KIND[..], &[OF_NO_KIND[0], OF_NO_KIND[1], "IID_ID3D12Fence"]].map(|unanswered| answers(unanswered, &[])),
        Said::NeverRefused => [&[][..], &["IID_ID3D12Fence"]].map(|unrefused| answers(&OF_NO_KIND, unrefused)),
        // (The fence's id is one the headers of Direct3D 12 declare, DXGI's object's one of another API's, and IUnknown's COM's own; the id 1 is none.)
        Said::NeverAskedForNone => {
            let id_of = |alias: &str, name: &str| constants_of(alias).into_iter().find(|constant| constant.documented == name).and_then(|constant| constant.noted()).unwrap_or_default();
            let refused = |id: &str| asks(id, documented::E_NOINTERFACE, "null").to_vec();
            let of_another = id_of("directx_graphics_infrastructure", "IID_IDXGIObject");
            let declared = [refused(&id_of("direct3d_12", "IID_ID3D12Fence")), refused(&of_another), refused(documented::IUNKNOWN)].concat();
            // (A second object, asked the same of its own: each object is held alone.)
            let of_another_object = |notes: Vec<String>| notes.iter().map(|note| note.replace("This=object 7", "This=object 9")).collect::<Vec<_>>();
            let each = |second: Vec<String>| [declared.clone(), refused("id 1"), of_another_object(second)].concat();
            [each([declared.clone(), refused("id 1")].concat()), each(declared.clone())].map(|notes| plain(&documented::answered_otherwise("direct3d_12", &notes)))
        }
        Said::WordNotRead => [by_words("", &[]), by_words("", &["more"])],
        Said::WordNotWritten => [by_words("", &[]), by_words("room", &[])],
        Said::Panicked => [Wrong::Nothing, Wrong::Panics].map(|wrong| every_method_answers(&suite(), MadeUp::wrong(wrong))),
        Said::CalledNothing => [Wrong::Nothing, Wrong::MakesNothing].map(|wrong| every_method_answers(&suite(), MadeUp::wrong(wrong))),
        Said::HoldsAZero => [Wrong::Nothing, Wrong::AnswersZero].map(|wrong| answers_not_known(&suite(), MadeUp::wrong(wrong))),
        Said::NotTheFirstValue => [Wrong::Nothing, Wrong::AnswersAnother].map(|wrong| answers_not_known(&suite(), MadeUp::wrong(wrong))),
        Said::NotTheKnownBytes => [Wrong::Nothing, Wrong::WritesAnother].map(|wrong| answers_not_known(&suite(), MadeUp::wrong(wrong))),
        Said::AnswersNothing => [Wrong::Nothing, Wrong::MakesNothing].map(|wrong| answers_not_known(&suite(), MadeUp::wrong(wrong))),
        Said::Unreached => by_held(Wrong::Nothing, [HELD, NotCompared { logged: &["I::M"], ..HELD }]),
        Said::AnsweredOtherwise => by_held(Wrong::Nothing, [NotCompared { answers: &[(PRIORITY, "2")], ..HELD }, NotCompared { answers: &[(PRIORITY, "3")], ..HELD }]),
        Said::LoggedAsNoCall => {
            let [right, wrong] = [Wrong::Nothing, Wrong::LogsNoCall].map(|wrong| by_held(wrong, [HELD, NotCompared { logged: &[DATA], ..HELD }]));
            [right.concat(), wrong.concat()]
        }
        Said::ReachedOfNoKind => by_held(Wrong::Nothing, [NotCompared { unmade: &["I::M"], ..HELD }, NotCompared { unmade: &[PRIORITY], ..HELD }]),
        Said::NotHeldHere => {
            let every: Vec<String> = whole::not_compared("direct3d_11").into_iter().collect();
            let every: Vec<&str> = every.iter().map(String::as_str).collect();
            by_held(Wrong::Nothing, [NotCompared { unmade: &every, ..HELD }, NotCompared { unmade: &every[1..], ..HELD }])
        }
        Said::HeldThoughCompared => by_held(Wrong::Nothing, [HELD, NotCompared { unmade: &[PRIORITY], ..HELD }]),
    }
}

#[test]
fn each_check_refuses_its_stand_in() {
    for (name, said) in Said::EVERY {
        let [right, wrong] = stand_ins(*said);
        let says = |told: &[String]| told.iter().any(|line| line.ends_with(&said.to_string()));
        assert!(says(&wrong), "{name}: the stand-in is accepted: {wrong:?}");
        assert!(
            !says(&right),
            "{name}: the stand-in made right is refused: {right:?}"
        );
    }
}

#[test]
fn each_check_says_what_no_other_does_at_one_place() {
    for (name, said) in Said::EVERY {
        let same: Vec<&str> = Said::EVERY
            .iter()
            .filter(|(_, other)| other.to_string().ends_with(&said.to_string()))
            .map(|(other, _)| *other)
            .collect();
        assert_eq!(same, [*name]);
        let made = |text: &str| {
            text.match_indices(&format!("Said::{name}"))
                .filter(|(at, mark)| {
                    !text[at + mark.len()..].starts_with(|next: char| next.is_alphanumeric())
                })
                .count()
        };
        assert_eq!(
            CHECKS.iter().map(|text| made(text)).sum::<usize>(),
            1,
            "{name}"
        );
    }
}

/// The text of every module that holds a check, up to its tests.
const CHECKS: [&str; 11] = [
    include_str!("suite.rs"),
    include_str!("arguments.rs"),
    include_str!("declared.rs"),
    include_str!("documented.rs"),
    include_str!("drives.rs"),
    include_str!("limits.rs"),
    include_str!("logged.rs"),
    include_str!("otherwise.rs"),
    include_str!("shown.rs"),
    include_str!("swept.rs"),
    include_str!("whole.rs"),
];
