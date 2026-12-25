# Architecture

cli.rs selects one mode and independent rendering options. Platform code
is compiled only for QNX. build.rs selects the tested QNX 8 x86_64 adapter.
No other target is supported by this release. The adapter confines SDK
layouts, macros and the x86 CPUID intrinsic to native.c. ffi.rs owns all
unsafe Rust operations. Callbacks synchronously copy terminated strings
without retaining pointers. Descriptor borrows cover the complete devctl
call. Only fixed-width scalars and bounded buffers cross the ABI.

The collector constructs one Snapshot. Privacy suppresses collection of
account, environment, network and mount details before rendering. It does
not anonymize hardware or timing fingerprints. Display rows and typed
JSON fields share sampled values. Terminal-only runs skip the typed map.
JSON uses schema_version 1. Consumers should accept new fields, omitted
keys and null values. No SDK bindings, shell commands, threads, remote
lookups or background services are needed by the executable.

To add another target, validate SDK layouts and semantics, supply its
adapter and update the build target selection. Keep rendering and JSON
independent of SDK types. Test each new architecture on its own guest.
