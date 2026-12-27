//! A fragment program's form for a pass without a depth target. WebGPU makes no pipeline there of a
//! program that writes a depth; every other API drops what it writes.

use naga::{
    Binding, BuiltIn, Expression, Function, FunctionResult, Module, Span, Statement, Type,
    TypeInner,
};

/// The module of a fragment program, its one entry point writing all it writes but its depth; none for
/// one that writes no depth. The program becomes a function that the new entry point calls.
pub(crate) fn without_depth(module: &Module) -> Option<Module> {
    let is_depth = |b: &Option<Binding>| matches!(b, Some(Binding::BuiltIn(BuiltIn::FragDepth)));
    let mut module = module.clone();
    let mut entry = module.entry_points.pop()?;
    let result = entry.function.result.as_ref()?;
    // The members written still, each with its place in the program's own result.
    let (kept, span) = match &module.types[result.ty].inner {
        TypeInner::Struct { members, span } if members.iter().any(|m| is_depth(&m.binding)) => {
            let members = (0..).zip(members.iter().cloned());
            let kept: Vec<_> = members.filter(|(_, m)| !is_depth(&m.binding)).collect();
            (kept, *span)
        }
        _ if is_depth(&result.binding) => (Vec::new(), 0),
        _ => return None,
    };
    let mut program = core::mem::take(&mut entry.function);
    let mut main = Function {
        arguments: program.arguments.clone(),
        ..Function::default()
    };
    // What the entry point binds, a function it calls is given.
    let bindings = program.arguments.iter_mut().map(|a| &mut a.binding);
    let result = program.result.iter_mut().map(|r| &mut r.binding);
    bindings.chain(result).for_each(|b| *b = None);
    let program = module.functions.append(program, Span::UNDEFINED);
    let given = (0..main.arguments.len() as u32).map(Expression::FunctionArgument);
    let arguments = given
        .map(|argument| main.expressions.append(argument, Span::UNDEFINED))
        .collect();
    let whole = Expression::CallResult(program);
    let whole = main.expressions.append(whole, Span::UNDEFINED);
    let call = Statement::Call {
        function: program,
        arguments,
        result: Some(whole),
    };
    main.body.push(call, Span::UNDEFINED);
    let mut value = None;
    if !kept.is_empty() {
        let start = main.expressions.len();
        let components = kept.iter().map(|&(index, _)| {
            let member = Expression::AccessIndex { base: whole, index };
            main.expressions.append(member, Span::UNDEFINED)
        });
        let components = components.collect();
        let members = kept.into_iter().map(|(_, member)| member).collect();
        let inner = TypeInner::Struct { members, span };
        let ty = module
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED);
        let made = Expression::Compose { ty, components };
        value = Some(main.expressions.append(made, Span::UNDEFINED));
        let emitted = Statement::Emit(main.expressions.range_from(start));
        main.body.push(emitted, Span::UNDEFINED);
        main.result = Some(FunctionResult { ty, binding: None });
    }
    main.body.push(Statement::Return { value }, Span::UNDEFINED);
    entry.function = main;
    module.entry_points.push(entry);
    Some(module)
}

#[cfg(test)]
mod tests {
    use super::without_depth;

    /// A program that writes a depth has a form without it, which writes the rest; one that writes none has no other form.
    #[test]
    fn only_a_program_that_writes_a_depth_has_another_form() {
        let program = |result: &str, value: &str| {
            let source = format!(
                "struct O {{ {result} }}
@fragment fn fs() -> O {{ return O({value}); }}"
            );
            naga::front::wgsl::parse_str(&source).unwrap()
        };
        let colour = "@location(0) a: vec4<f32>";
        let depth = "@builtin(frag_depth) d: f32";
        assert!(without_depth(&program(colour, "vec4<f32>(1.0)")).is_none());
        let both = program(&format!("{colour}, {depth}"), "vec4<f32>(1.0), 0.5");
        let made = without_depth(&both).unwrap();
        let result = made.entry_points[0].function.result.as_ref().unwrap();
        let naga::TypeInner::Struct { members, .. } = &made.types[result.ty].inner else {
            panic!("{result:?}");
        };
        let bindings: Vec<_> = members.iter().map(|m| m.binding.clone()).collect();
        assert!(
            matches!(
                bindings[..],
                [Some(naga::Binding::Location { location: 0, .. })]
            ),
            "{bindings:?}"
        );
        let alone = without_depth(&program(depth, "0.5")).unwrap();
        assert!(alone.entry_points[0].function.result.is_none());
        for module in [made, alone] {
            let mut validator = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            );
            validator.validate(&module).unwrap();
        }
    }
}
