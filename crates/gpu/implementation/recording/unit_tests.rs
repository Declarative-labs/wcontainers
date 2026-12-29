//! The recording back end's own tests: the interface's rules it enforces, the fast-path defaults and the
//! shared helpers it runs, and random call sequences it records and replays.

mod calls;
mod compute;
mod draws;
mod evaluator;
mod fast_paths;
mod helpers;
mod keys;
mod programs;
mod recorder;
mod rules;
mod sequences;
mod series;
mod several;
mod standalone;
mod texels;
mod vertices;
