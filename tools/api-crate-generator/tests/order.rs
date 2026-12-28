//! Whether each argument of each C call the generator writes stands in its own parameter's place, and each field in its own field's.
//!
//! The libraries' stand-ins read no value of a call, so that two arguments of one type passed for each other would pass every other
//! test. The parameters are read here from the registries and the bridge's headers themselves, by code of this file alone.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Runs the generator's `command` on `inputs`, and returns the text of each of `files` it writes.
fn written<const FILES: usize>(command: &str, inputs: &[String], files: [&str; FILES]) -> [String; FILES] {
    // (Two tests that run the same command each write in a folder of their own.)
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let out = std::env::temp_dir().join(format!("gac-order-{}-{}", std::process::id(), RUNS.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg(command).args(inputs).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let texts = files.map(|file| std::fs::read_to_string(out.join("crates").join(file)).unwrap_or_else(|error| panic!("{file}: {error}")));
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    texts
}

/// Returns the arguments of the call whose opening bracket `text` follows, each split at the commas outside every bracket.
fn arguments(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut split) = (0_i32, 0, Vec::new());
    for (at, character) in text.char_indices() {
        let closes = ")]}".contains(character);
        if depth == 0 && (closes || character == ',') {
            let argument = text[start..at].trim();
            split.extend((!argument.is_empty()).then_some(argument));
            start = at + 1;
            if closes {
                return split;
            }
        }
        depth += i32::from("([{".contains(character)) - i32::from(closes);
    }
    split
}

fn words(expression: &str) -> impl Iterator<Item = &str> {
    expression.split(|character: char| !character.is_alphanumeric() && character != '_').filter(|word| !word.is_empty())
}

/// Returns a C name's words in lower case, joined by `_`, as a Rust name has them.
fn snake(name: &str) -> String {
    let mut snake = String::new();
    let mut before = ' ';
    for character in name.chars() {
        if character.is_ascii_uppercase() && before.is_ascii_lowercase() {
            snake.push('_');
        }
        snake.push(character.to_ascii_lowercase());
        before = character;
    }
    snake
}

/// The parameters whose argument is named otherwise than they are, by command, parameter and argument, each with why.
const NAMED_OTHERWISE: [(&str, &str, &str, &str); 4] = [
    ("glCompressedTexSubImage2D", "imageSize", "data_size", "it is the number of bytes of the data"),
    ("glCompressedTexSubImage3D", "imageSize", "data_size", "it is the number of bytes of the data"),
    ("glShaderSource", "length", "string_lengths.as_ptr()", "it is the length of each text"),
    ("eglGetDisplay", "display_id", "core::ptr::null_mut()", "the default display alone is asked for"),
];

/// Returns the text between `before` and `after`, wherever both stand.
fn between<'t>(text: &'t str, before: &str, after: &str) -> Option<&'t str> {
    text.split_once(before)?.1.split_once(after).map(|(inside, _)| inside)
}

/// Returns the parameters of each command the `registries` declare, by its name.
fn commands(registries: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut declared: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for registry in registries {
        let text = std::fs::read_to_string(registry).expect("a registry");
        for command in text.split("<command").skip(1).filter_map(|rest| rest.split("</command>").next()) {
            let Some(name) = between(command, "<proto", "</proto>").and_then(|proto| between(proto, "<name>", "</name>")) else { continue };
            let parameters = command.split("<param").skip(1).filter_map(|parameter| between(parameter, "<name>", "</name>")).map(str::to_string).collect();
            declared.insert(name.to_string(), parameters);
        }
    }
    declared
}

#[test]
#[ignore = "needs GAC_KHRONOS"]
fn each_command_is_passed_its_own_arguments_in_order() {
    let registries: Vec<String> = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set").lines().map(str::to_string).collect();
    let declared = commands(&registries);
    let (mut calls, mut otherwise) = (0, Vec::new());
    for text in written("khronos", &registries, ["opengl-es/implementation/direct/calls.rs", "egl/implementation/direct/calls.rs"]) {
        for call in text.split("#[expect(unsafe_code, reason = \"").skip(1) {
            let Some((command, rest)) = call.split_once(".xml: ").and_then(|(_, rest)| rest.split_once(" takes the C types")) else { continue };
            let passed = rest.split_once("unsafe { ").and_then(|(_, call)| call.split_once('(')).map(|(entry, passed)| if entry.is_empty() { passed.split_once(")(").map_or("", |(_, passed)| passed) } else { passed }).unwrap_or_default();
            let passed = arguments(passed);
            let parameters = declared.get(command).unwrap_or_else(|| panic!("no registry declares {command}"));
            assert_eq!(passed.len(), parameters.len(), "{command}: {passed:?}, not {parameters:?}");
            for (parameter, argument) in parameters.iter().zip(passed) {
                let own = snake(parameter);
                if !words(argument).any(|word| word.trim_end_matches('_') == own || word.strip_prefix(&own).is_some_and(|rest| rest.starts_with('_'))) {
                    otherwise.push((command.to_string(), parameter.clone(), argument.to_string()));
                }
            }
            calls += 1;
        }
    }
    assert!(calls > 150, "the calls are read: {calls}");
    otherwise.sort();
    let mut named: Vec<(String, String, String)> = NAMED_OTHERWISE.iter().map(|(command, parameter, argument, _)| ((*command).to_string(), (*parameter).to_string(), (*argument).to_string())).collect();
    named.sort();
    assert_eq!(otherwise, named, "an argument that is not its parameter's");
}

/// Checks the parameters of each method of the interfaces themselves: each is one of its command's, after the one before it.
///
/// A method's command is the one its page is of. What a method leaves out (how many a list holds) its call names above.
#[test]
#[ignore = "needs GAC_KHRONOS"]
fn each_method_takes_its_commands_parameters_in_order() {
    let registries: Vec<String> = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set").lines().map(str::to_string).collect();
    let declared = commands(&registries);
    let mut methods = 0;
    for text in written("khronos", &registries, ["opengl-es/interface.rs", "egl/interface.rs"]) {
        for (command, rest) in text.split("/// Calls [`").skip(1).filter_map(|rest| rest.split_once("`]")) {
            let parameters = rest.split_once("(&self").map(|(_, rest)| arguments(rest)).unwrap_or_else(|| panic!("{command} is called by no method"));
            let own: Vec<String> = declared.get(command).unwrap_or_else(|| panic!("no registry declares {command}")).iter().map(|name| snake(name)).collect();
            let mut from = 0;
            for parameter in parameters.iter().filter_map(|parameter| parameter.split_once(": ")).map(|(name, _)| name.trim_end_matches('_')) {
                let at = own[from..].iter().position(|name| name == parameter);
                assert!(at.is_some(), "{command}: {parameter} is none of {:?}", &own[from..]);
                from += at.unwrap_or_default() + 1;
            }
            methods += 1;
        }
    }
    assert!(methods > 150, "the methods are read: {methods}");
}

/// Returns each function `header` declares with its parameters' names, by the function's name.
fn functions(header: &str) -> BTreeMap<String, Vec<String>> {
    let mut functions = BTreeMap::new();
    // (A declaration starts a line; its parameters may go on to the next.)
    for statement in header.split(";\n") {
        let Some(line) = statement.lines().position(|line| !line.starts_with([' ', '/', '*', '#', '}']) && line.contains("wc_") && line.contains('(')) else { continue };
        let declaration = statement.lines().skip(line).collect::<Vec<_>>().join(" ");
        let Some((before, rest)) = declaration.split_once('(') else { continue };
        let name = words(before).last().unwrap_or_default().to_string();
        let named = |parameter: &&str| words(parameter.split('[').next().unwrap_or_default()).last().map(str::to_string);
        functions.insert(name, arguments(rest).iter().filter(|parameter| **parameter != "void").filter_map(named).collect());
    }
    functions
}

#[test]
#[ignore = "needs GAC_TREE"]
fn each_call_and_copy_of_the_mesa_bridge_is_of_its_own_names() {
    let tree = std::env::var_os("GAC_TREE").expect("GAC_TREE (the repository's root) must be set");
    let bridge = Path::new(&tree).join("crates").join("mesa-compiler").join("implementation").join("direct").join("bridge");
    let headers = ["flat.h", "bridge.h"].map(|header| bridge.join(header).to_string_lossy().into_owned());
    let declared: BTreeMap<String, Vec<String>> = headers.iter().flat_map(|header| functions(&std::fs::read_to_string(header).expect("the header"))).collect();
    let [glue] = written("mesa-compiler", &headers, ["mesa-compiler/implementation/direct/implementation.rs"]);
    let mut calls = 0;
    for (function, passed) in glue.split("unsafe { ").skip(1).filter_map(|rest| rest.split_once('(')).filter(|(function, _)| function.starts_with("wc_")) {
        let parameters = declared.get(function).unwrap_or_else(|| panic!("no header declares {function}"));
        let passed = arguments(passed);
        assert_eq!(passed.len(), parameters.len(), "{function}: {passed:?}, not {parameters:?}");
        // (One alone, a structure freed or read, has no other to be passed for.)
        for (at, (parameter, argument)) in parameters.iter().zip(&passed).enumerate().filter(|_| parameters.len() > 1) {
            // The length of a list, which the parameter before it is.
            let length = at.checked_sub(1).map(|before| format!("{}.len()", parameters[before]));
            let own = if parameter.ends_with("count") { length.as_deref() == Some(argument) } else { words(argument).any(|word| word == parameter) };
            assert!(own, "{function} is passed {argument} for {parameter}");
        }
        calls += usize::from(parameters.len() > 1);
    }
    assert!(calls > 10, "the bridge's calls are read: {calls}");
    // The stages of a program lie in the header's own order, each read into the field of its name.
    let header = std::fs::read_to_string(&headers[1]).expect("the header");
    let stages: Vec<String> = between(&header, "enum wc_stage {", "}").map(|stages| words(stages).map(|stage| stage.trim_start_matches("WC_STAGE_").to_lowercase()).collect()).unwrap_or_default();
    let mut fields = 0;
    for (source, line) in glue.lines().map(str::trim).filter_map(|line| ["self.", "value."].iter().find(|source| line.contains(&format!(": {source}")) || line.contains(&format!("({source}"))).map(|source| (*source, line))).filter(|(_, line)| line.ends_with(" }") && line.contains(" { ")) {
        for field in arguments(&format!("{})", line.split_once(" { ").map_or("", |(_, fields)| fields.trim_end_matches(" }")))) {
            let Some((name, value)) = field.split_once(": ") else { continue };
            let read: Vec<&str> = value.split(source).skip(1).filter_map(|rest| words(rest).next()).collect();
            // A list is read by its pointer and its count: `types` and `type_count`, `data` and `size`.
            let counted = |count: &str| count == "size" || count.strip_suffix("_count").is_some_and(|of| name == of || name.trim_end_matches('s') == of);
            let staged = stages.iter().position(|stage| stage == name).is_some_and(|at| read == ["stages"] && value.contains(&format!("stages[{at}]")));
            let own = staged || matches!(read.as_slice(), [one] if *one == name) || matches!(read.as_slice(), [list, count] if *list == name && counted(count));
            assert!(own, "{name} is copied as {value}: {line}");
            fields += 1;
        }
    }
    assert!(fields > 140, "the bridge's copies are read: {fields}");
}

#[test]
#[ignore = "needs GAC_MESA"]
fn each_copy_and_entry_of_gallium_is_of_its_own_name() {
    let mesa = std::env::var_os("GAC_MESA").expect("GAC_MESA (the pinned Mesa inputs) must be set");
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt").to_string_lossy().into_owned();
    let inputs: Vec<String> = [in_scope].into_iter().chain(GALLIUM_HEADERS.iter().map(|header| Path::new(&mesa).join(header).to_string_lossy().into_owned())).collect();
    let [copies, owned, trampolines, entries] = written("gallium", &inputs, ["flat.c", "flat.rs", "serve.c", "serve.rs"].map(|file| ["gallium/implementation/direct/", file].concat()).each_ref().map(String::as_str));
    // C's copy of each field: `out->a.b = in->a.b;`, whatever it is converted by.
    let mut copied = 0;
    for (to, from) in copies.lines().filter_map(|line| line.trim().strip_prefix("out->")?.split_once(" = ")).filter(|(_, from)| from.contains("in->")) {
        let from = from.rsplit("in->").next().unwrap_or_default().trim_end_matches([';', ')']);
        assert_eq!(from, to, "a field of flat.c");
        copied += 1;
    }
    assert!(copied > 500, "the copies of flat.c are read: {copied}");
    // Rust's copy of each: `a: self.a`, whatever it is converted by.
    let mut read = 0;
    for (field, value) in owned.lines().filter_map(|line| line.strip_prefix("            ")?.trim_end_matches(',').split_once(": ")).filter(|(_, value)| value.contains("self.")) {
        let from = value.split("self.").nth(1).and_then(|rest| words(rest).next()).unwrap_or_default();
        assert_eq!(from, field, "a field of flat.rs");
        read += 1;
    }
    // (The three structures the driver fills are copied the other way alone.)
    assert!(read > 280, "the copies of flat.rs are read: {read}");
    // Each entry of Mesa's is a function of its name, which calls the table's of its name, which is the Rust function of its name.
    let mut served = 0;
    for (structure, handle, assigned) in [("context", "pipe", "pipe->"), ("screen", "screen", "screen->")] {
        for (entry, function) in trampolines.lines().filter_map(|line| line.trim().strip_prefix(assigned)?.trim_end_matches(';').split_once(" = wc_")) {
            assert!(function == entry || (entry, function) == ("destroy", &format!("{structure}_destroy")), "{entry} is {function}");
            let body = trampolines.split(&format!("wc_{function}(struct pipe_{structure} *{handle}")).last().and_then(|rest| rest.split("\n}\n").next()).unwrap_or_default();
            if let Some((_, answer, _)) = OF_THE_GLUES_OWN.iter().find(|(own, ..)| *own == function) {
                assert!(body.contains(answer) && !body.contains("table->"), "{function} does otherwise: {body}");
            } else {
                assert!(body.contains(&format!("table->{function}(")), "{function} calls another: {body}");
                assert!(entries.contains(&format!("\n            {function}: {function}::<G>,\n")), "{function} is another's in the table");
            }
            served += 1;
        }
    }
    // The screen's names are kept once, when it is made, each at the place its entry reads.
    let kept: Vec<&str> = trampolines.lines().filter_map(|line| line.trim().strip_prefix("wc_bytes_kept(table->")).collect();
    assert_eq!(kept, ["get_name(key, 0), s->names[0]);", "get_vendor(key, 0), s->names[1]);", "get_device_vendor(key, 0), s->names[2]);"]);
    assert!(served > 80, "the entries of serve.c are read: {served}");
}

/// The entries that call nothing of the table, by function: what each does in its place, and why.
const OF_THE_GLUES_OWN: [(&str, &str, &str); 5] = [
    ("sampler_view_release", "        wc_sampler_view_unreference(pipe, object);", "a release gives up one reference, and only the last calls the table"),
    ("resource_release", "        wc_resource_unreference(object->screen, object);", "a release gives up one reference, and only the last calls the table"),
    ("get_name", "->names[0];", "the text is kept for as long as the screen, which Mesa may read at any time"),
    ("get_vendor", "->names[1];", "the text is kept for as long as the screen, which Mesa may read at any time"),
    ("get_device_vendor", "->names[2];", "the text is kept for as long as the screen, which Mesa may read at any time"),
];

/// Mesa's headers the generator reads Gallium from, in the order its command takes them.
const GALLIUM_HEADERS: [&str; 10] = [
    "source/src/compiler/shader_enums.h",
    "build/src/util/format/u_format_gen.h",
    "source/src/util/format/u_formats.h",
    "source/src/util/blend.h",
    "source/src/util/box.h",
    "source/src/gallium/include/pipe/p_defines.h",
    "source/src/gallium/include/pipe/p_state.h",
    "source/src/gallium/include/pipe/p_screen.h",
    "source/src/gallium/include/pipe/p_context.h",
    "source/src/gallium/auxiliary/util/u_transfer_helper.h",
];

#[test]
#[ignore = "needs GAC_WINMD"]
fn each_served_method_passes_its_own_arguments_in_order() {
    let winmd = std::env::var("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let texts = written("generate", &[winmd, "direct3d-glue".to_string()], ["direct3d-common", "directx-graphics-infrastructure", "direct3d-11", "direct3d-12"].map(|api| format!("{api}/implementation/served/served.rs")).each_ref().map(String::as_str));
    for text in texts {
        let mut methods = 0;
        for method in text.split("\n    fn ").skip(1) {
            let Some((name, rest)) = method.split_once('(') else { continue };
            let parameters = arguments(rest);
            let Some((called, passed)) = method.split_once(" S::").or_else(|| method.split_once("\n        S::")).and_then(|(_, call)| call.split_once('(')) else { continue };
            // (A function of the served trait itself names no `self`.)
            if parameters.first() != Some(&"&self") {
                continue;
            }
            assert!(called.ends_with(&format!("_{name}")), "{name} calls {called}");
            // (A type's own arguments part at commas too: a parameter is a name and its type.)
            let own: Vec<&str> = parameters.iter().skip(1).filter_map(|parameter| parameter.split_once(": ")).map(|(name, _)| name).filter(|name| words(name).eq([*name])).collect();
            assert_eq!(arguments(passed).into_iter().skip(1).collect::<Vec<_>>(), own, "{called}");
            methods += 1;
        }
        assert!(methods > 1, "the served methods are read: {methods}");
    }
}
