//! The conformance suite on the direct crate, over the bridge and the pinned Mesa this crate's build links (only
//! where `WCONTAINERS_MESA` names Mesa's build and the `standalone` feature links it).
#![cfg(all(mesa, feature = "standalone"))]

wcontainers_mesa_compiler_conformance::tests!(<wcontainers_mesa_compiler_direct::Bridge as wcontainers_mesa_compiler::MesaCompiler>::new());

/// The suite again over the lying wrapper telling no lie: every test passes, so that each lie the suite refuses is
/// refused for that lie alone (and the wrapper passes every answer on as it was given).
mod telling_no_lie {
    wcontainers_mesa_compiler_conformance::tests!(<wcontainers_mesa_compiler_conformance::lies::Lying<wcontainers_mesa_compiler_direct::Bridge> as wcontainers_mesa_compiler::MesaCompiler>::new());
}
