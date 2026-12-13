//! CC-182, CC-183, CC-184, CC-185, CC-186, CC-187, CC-188, CC-189, CC-190, CC-191, CC-193, CC-194, CC-195, CC-196, CC-197, CC-198, CC-199, CC-200, CC-203, CC-204, CC-205, CC-206, CC-207, CC-208
//! Typed studio operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-182 · Organize libraries and audition alternate takes
pub mod cc_182;
/// CC-183 · Find spoken phrases and visible controls offline
pub mod cc_183;
/// CC-184 · Qualify spoken languages independently of the interface
pub mod cc_184;
/// CC-185 · Synchronize camera angles using timecode and waveform alignment
pub mod cc_185;
/// CC-186 · Switch camera angles without changing the master voice
pub mod cc_186;
/// CC-187 · Add a desktop live multicamera workflow
pub mod cc_187;
/// CC-188 · Correct webcam lighting and match selected camera shots
pub mod cc_188;
/// CC-189 · Preserve color intent through high-precision HDR and SDR delivery
pub mod cc_189;
/// CC-190 · Enforce complete privacy-mask coverage across frames
pub mod cc_190;
/// CC-191 · Protect a selected region with Hide this
pub mod cc_191;
/// CC-193 · Isolate presenters and key backgrounds with editable edges
pub mod cc_193;
/// CC-194 · Track subjects, masks and attached graphics through occlusion
pub mod cc_194;
/// CC-195 · Stabilize shaky recordings and correct rolling shutter
pub mod cc_195;
/// CC-196 · Qualify optical-flow retiming and motion-aware blur
pub mod cc_196;
/// CC-197 · Qualify professional camera profiles and RAW decoding
pub mod cc_197;
/// CC-198 · Qualify depth-aware and Cinematic focus controls
pub mod cc_198;
/// CC-199 · Implement spherical preview, orientation and 360-degree export
pub mod cc_199;
/// CC-200 · Preserve paired-eye spatial video through edits
pub mod cc_200;
/// CC-203 · Maintain a versioned professional feature comparison
pub mod cc_203;
/// CC-204 · Add advanced rotoscoping and surface or camera tracking
pub mod cc_204;
/// CC-205 · Author reusable motion templates and ordered adjustment layers
pub mod cc_205;
/// CC-206 · Run versioned effect extensions outside the editor
pub mod cc_206;
/// CC-207 · Build licensed asset discovery and optional local image tools
pub mod cc_207;
/// CC-208 · Capture and retime editable live drawing
pub mod cc_208;
