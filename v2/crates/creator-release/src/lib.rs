//! CC-09, CC-10, CC-11, CC-12, CC-13, CC-14, CC-15, CC-16, CC-17, CC-18, CC-19, CC-20, CC-21, CC-22, CC-23, CC-24, CC-227, CC-234
//! Typed release operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-09 · Build each supported Rust target on a native runner
pub mod cc_009;
/// CC-10 · Audit distributable media runtimes and publish corresponding source
pub mod cc_010;
/// CC-11 · Stage a self-contained native payload for each target
pub mod cc_011;
/// CC-12 · Prepare a relocatable Linux runtime and launcher
pub mod cc_012;
/// CC-13 · Produce the Ubuntu and Debian amd64 DEB
pub mod cc_013;
/// CC-14 · Produce the signed Fedora x86-64 RPM
pub mod cc_014;
/// CC-15 · Produce the portable x86-64 AppImage
pub mod cc_015;
/// CC-16 · Sign and verify publisher-owned Windows binaries
pub mod cc_016;
/// CC-17 · Build a signed per-user NSIS setup EXE
pub mod cc_017;
/// CC-18 · Build a signed managed MSI with repair and rollback
pub mod cc_018;
/// CC-19 · Stage and sign native Mac app bundles inside out
pub mod cc_019;
/// CC-20 · Build the arm64 drag-install DMG
pub mod cc_020;
/// CC-21 · Build the arm64 managed PKG
pub mod cc_021;
/// CC-22 · Build the Intel drag-install DMG
pub mod cc_022;
/// CC-23 · Build the Intel managed PKG
pub mod cc_023;
/// CC-24 · Notarize and staple all four Mac containers
pub mod cc_024;
/// CC-227 · Authenticate updates and recover interrupted upgrades
pub mod cc_227;
/// CC-234 · Block promotion unless every artifact and signed proof passes
pub mod cc_234;
