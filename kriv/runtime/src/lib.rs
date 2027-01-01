//! Kriv runtime library: pure values (strings, lists, maps, structs, unions, JSON),
//! reference counting, equality, rendering, and the test/report harness. C ABI.
#![allow(clippy::missing_safety_doc)]
#![allow(unexpected_cfgs)]

mod collections;
mod construct;
mod equality;
mod escape;
mod float;
mod functions;
mod int;
mod json;
mod render;
mod rng;
mod runtime;
mod string;
mod test;
mod value;
mod world;
#[cfg(kriv_fake)]
mod world_fake;
#[cfg(not(kriv_fake))]
mod world_real;
