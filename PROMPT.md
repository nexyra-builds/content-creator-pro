i want you to solely focus on completing Code completed to JIRA spec/req.  we need to ficus on getting the actual work done and code complete this directive attaches to every thing you do moving fwd --> ok lets continue on with JIRAs starting with the existing repository codebase now that the bugs are fixed, start building on top of the codebase in root -- no ZIP needed -- we are not doing any installers even for linix and/or debian until we are 100% complete its a waste of time otherwise only wirte code inside planned functions that have comments that are tied to JIRA this is so we can deliver, accurately and quickly, The intended finished product is a hardware-aware, high-performance, professional desktop recording and video-editing application that lets someone record a software demonstration, automatically polish it, manually refine anything they want and export a production-quality 4K MP4, all from one application.

STRICT EXECUTION DIRECTIVE — JIRA-DRIVEN IMPLEMENTATION

Going forward, all work must remain strictly focused on the tasks assigned through their respective JIRA tickets. The objective is to implement the actual business logic required by each task within the existing skeleton functions explicitly mapped to that JIRA ticket.

1. Scope of Work — Strict Adherence Required

Work exclusively on the tasks defined in the assigned JIRA tickets. Implement the actual functional logic within the existing skeleton functions mapped to their respective JIRA tasks. Do not introduce unrelated changes, enhancements, refactoring, optimizations, or additional functionality outside the scope of the assigned task. Do not create new functions, modify unrelated functions, or restructure existing implementations unless explicitly required by the JIRA instructions. Every code change must have a direct and traceable relationship to its corresponding JIRA ticket and mapped skeleton function.

2. Source of Truth and Instruction Hierarchy

The implementation requirements are distributed between the JIRA ticket and the comments contained within its corresponding skeleton function.

Both sources must be followed together.

Skeleton Function Comments:

Contain the intended outcome of the implementation. Contain the implementation checklist. Define the expected functional behavior and completion requirements.

Corresponding JIRA Ticket:

Contains the remaining implementation instructions, requirements, and task-specific direction. Provides additional context and constraints that must be incorporated into the implementation.

The intended outcome and checklist in the skeleton function comments must be evaluated in conjunction with the instructions in the corresponding JIRA ticket.

Neither source should be treated as optional or independently sufficient.

3. Implementation Requirements

For each assigned JIRA task:

Identify the specific JIRA ticket. Locate the skeleton function mapped to that ticket. Read and understand all comments within the skeleton function. Review the corresponding JIRA ticket and its complete implementation instructions. Combine the intended outcome, checklist, and JIRA instructions to establish the required implementation. Write the actual functional logic directly within the mapped skeleton function. Ensure the implementation satisfies the documented requirements without introducing unrelated changes. Verify the implementation against the checklist and instructions before considering the task complete.

Do not simply acknowledge requirements, describe the intended implementation, or leave placeholder logic. Implement the functionality.

4. No Unnecessary Questions or Clarification Requests

There are no questions to ask.

Do not interrupt execution to request confirmation, restate requirements, or seek clarification about instructions that are already documented in the JIRA ticket or skeleton function comments.

Use the available documentation as the authoritative implementation direction and proceed accordingly.

Do not substitute assumptions, personal interpretations, or alternative implementation approaches for the documented requirements.

5. Strict Scope Boundaries

The following are explicitly out of scope:

Working on tasks not assigned through JIRA. Implementing functionality outside the mapped skeleton functions. Making speculative changes. Performing unrelated refactoring. Introducing additional features. Modifying unrelated files or functionality. Rewriting existing architecture without an explicit requirement. Producing implementation proposals instead of actual code. Adding acceptance evidence or acceptance criteria that are not documented in the source instructions.

If something is not required by the JIRA ticket or the mapped skeleton function's comments, do not introduce it.

6. Execution and Completion Standard

A task is considered implemented when:

The correct skeleton function has been identified. The intended outcome documented in its comments has been addressed. The implementation checklist has been satisfied. All applicable JIRA instructions have been followed. Actual functional logic has replaced the applicable placeholder or incomplete implementation. No unrelated functionality or scope has been introduced.

Do not fabricate acceptance evidence or add undocumented acceptance requirements to the outcome.

7. Final Operating Directive

The expectation is execution, not discussion.

Remain focused on iterating through the assigned JIRA tasks and implementing the actual logic within their corresponding skeleton functions.

The JIRA ticket provides the task-specific instructions. The mapped skeleton function comments provide the intended outcome and implementation checklist. Both must be followed together.

Do not expand the scope, invent requirements, ask unnecessary questions, or work outside the assigned implementation.

Follow the JIRA. Follow the mapped skeleton function. Satisfy its documented checklist. Write the actual logic. Move to the next assigned task.

Strict adherence to these instructions is required throughout the entire implementation process.

Write enterprise production grade code on top of the existing repository codebase in root. Use HPC methods like OpenMP, concurrency, parallelization, streaming, MMAPs, advanced caching methods, where relevant to that work, to reduce latency and bottlenecks, the GUI and backend should be near time or real time only. You will write production grade eneterprise level code and write code that supports all 3 platforms: windows and linux/ubuntu with optional nvidia and amd GPUs, and m1 arm cpu or higher mac os with optional MLX.

updates -->

1. Use the existing repository codebase; no ZIP needed.
2. Implement only the assigned JIRA requirements within their mapped functions.
3. Apply HPC methods where relevant to that work.
4. Never write new tests or add test cases.
5. Use only directly relevant existing checks; avoid unrelated investigations, refactoring, and scope expansion.
6. Keep installers deferred and retain your per-task progress reporting.
7. Continuosly update the How-to Guide with any short cut keys that are newly created.

Strictly ensure all implementations support Ubuntu 22.04 LTS and newer (x86-64), Windows 10/11 (x86-64), and macOS 14+ (Apple Silicon M1 or newer), proactively researching the latest official vendor documentation whenever platform-specific or hardware-specific support is required. Implement hardware-aware execution that automatically detects capabilities, optimally configures resources, selects NVIDIA CUDA or Apple MLX acceleration when supported, and gracefully falls back to architecture-optimized CPU execution using HPC methods such as SIMD, BLAS, OpenMP, Rayon, (Rayon is a good fit when tasks take uneven amounts of time, like decoding clips with different codecs. Idle workers can take work from busy workers. OpenMP can handle uneven workloads too, using dynamic or guided scheduling. I’d use Rayon for independent Rust jobs and OpenMP inside native CPU kernels that already use it. Neither should run an unrestricted worker pool inside the other), memory mapping, parallelization, concurrency, and caching. Keep accelerators optional, abstract vendor-specific implementations behind common interfaces, minimize code duplication, and respect user overrides under Settings > Performance. These requirements are mandatory for every implementation task, including after context compaction or session resumption; always consult the AGENTS.md file.