//! Dispatches: the compute program converted by the NIR route, its resources bound as a draw's.

use std::rc::Rc;

use wcontainers_gallium::GridInfo;
use wcontainers_gpu::{
    Gpu, Object, draw::DispatchCall, draw::DispatchGroups, shader::Program, shader::StageSet,
    slow::SlowPath,
};

use crate::draw::{self, Context, Variant};
use crate::guest::refused;
use crate::images::Images;
use crate::resources::Resource;
use crate::shaders::Drawn;
use crate::stage::Stage;

/// `pipe_context.launch_grid`: one dispatch of the bound compute program.
pub(crate) fn dispatch<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    info: &GridInfo<'_, Resource<B>>,
) -> Result<(), String> {
    let bound = &context.stages.get(Stage::Compute);
    let Some(shader) = bound.shader else {
        return refused(format_args!("a dispatch without a compute program"));
    };
    if info.variable_shared_mem != 0 {
        return refused(format_args!(
            "workgroup memory sized at the dispatch (the screen reports none)"
        ));
    }
    let (variant, swizzled) = Variant::sampling(bound);
    if swizzled {
        backend.record_slow_path(SlowPath::SwizzleInShader);
    }
    let shader = Drawn::Given(Rc::clone(shader));
    let programs = &mut *context.programs;
    let key = (shader.id(), variant.clone());
    let missing = !programs.compute.contains_key(&key);
    let built = programs.built_for(backend, &shader, &variant)?;
    if missing {
        let shader = built
            .shader
            .as_ref()
            .ok_or("a compute program without its shader")?;
        let program = backend
            .create_program(&Program::Compute(shader))
            .map_err(|e| format!("a compute program: {e:?}"))?;
        programs.compute.insert(key.clone(), program);
    }
    let built = programs.built_for(backend, &shader, &variant)?;
    // Outside a pass, where images bound through a twin are copied.
    context
        .tracker
        .close(backend)
        .map_err(|e| format!("closing the pass for a dispatch: {e:?}"))?;
    let mut images = Images::default();
    let sets = draw::binding_sets(
        backend,
        &context.stages,
        &[(Stage::Compute, built)],
        &[],
        0,
        StageSet::COMPUTE,
        &mut images,
    )?;
    let groups = match info.indirect {
        None => DispatchGroups::Direct(info.grid),
        Some(resource) => DispatchGroups::Indirect {
            args: resource
                .buffer()
                .ok_or("a dispatch's counts in a texture")?,
            offset: u64::from(info.indirect_offset),
        },
    };
    let result = backend.dispatch(&DispatchCall {
        program: &programs.compute[&key],
        bindings: std::array::from_fn(|set| sets[set].as_ref()),
        immediates: &[],
        groups,
    });
    for set in sets.into_iter().flatten() {
        backend.destroy(Object::BindingSet(set));
    }
    images.finish(backend);
    result.map_err(|e| format!("a dispatch: {e:?}"))
}
