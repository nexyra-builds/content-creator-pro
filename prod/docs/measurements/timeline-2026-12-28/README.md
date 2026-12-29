# Desktop timeline and file workflow · 2026-12-28

Scope covers CC-49, CC-51, CC-53, CC-55 and CC-81 through CC-83.
CC-32, CC-33, CC-36, CC-50 and CC-54 supply journal, packet and status behavior.
The evidence is from the working tree based on 89dea1cf8bdfbc3850dd5979ed40d26770afac01.
Checks used Linux x86-64, an isolated Xvfb display and a 1440 × 900
editor with reduced motion. The 52.533-second local MP4 had picture and
sound. No original media, personal paths or report credentials are included.

- `cargo check --locked --offline -p creator-desktop`
- `cargo build --locked --offline --profile preview -p creator-desktop`
- `target/preview/creator-desktop --reduced-motion`

## Native observations across the preview builds

| Area | Observed behavior |
| --- | --- |
| CC-49 | Moved the divider. The saved local preference was 524 and the shifted timeline was present after restart. |
| CC-51 | [File menu](file.png) covered the card. Help also suppressed the background tooltip. Escape restored normal hover behavior. |
| CC-53 | From 18000 to 25000 showed This moment, 7.000 seconds. Opening precision edits and returning with Escape retained the scope. |
| CC-55 | Used Split, Link/Unlink, Duplicate, Undo and Redo through their keyboard routes. Previous conflict and rebinding observations are in MENUS_AND_MODALS.md. |
| CC-81 | [Earlier timeline](before-timeline.png) and [Select range](range.png). A drag over the video body highlighted only Video, without changing the revision or seeking. |
| CC-82 | [Move clip](move.png). A release over Audio after a horizontal move kept the picture on Video. Linked occurrences 2 and 4 moved from 997709 to 1121018 ticks. Followers 5 and 6 retained 707091 ticks each. Undo returned to the initial positions. |
| CC-83 | A roll moved the boundary from 872800 to 873600 with total length unchanged at 2521584. Slip past the end was rejected without advancing revision 4. Slip changed a middle cut's offset by 800 ticks, slide moved its start and both adjacent boundaries by 800 ticks. After unlinking, sound started at 1008149 while picture stayed at 874400. Relink succeeded after undo. An overwrite from 2000 to 6000 ms with source in 20000 showed source out 24000 and inserted 192000 ticks on picture and sound. |

## Save and recovery

Two moves produced working revisions 26 and 27. The packet stayed unchanged
between drops and contained 27 after one batch. A manual Save after a move
produced revision 28. After Open Recent, Undo restored the linked start from
1150829 to 1037942 ticks, and Redo returned it to 1150829. An interrupted
session recovered working revision 31 ahead of the packet.

## Verification limits

These were Linux interaction and storage checks. They do not establish
input latency or throughput. No new tests were authored. Windows, Apple
Silicon, monitor removal, 200% assistive input, IME, fault injection and
the full caption/camera/pointer fixture still require qualification.
Standalone legacy clip graphs remain separate from desktop splices.
The portable packet carries the most recent applicable timeline inverse,
not the complete local Undo stack. Other feature owners provide actual
title authoring, generated captions, camera effects, transforms and the
platform accessibility bridge.

### Concurrent save observation

The final preview executable had SHA-256
`25c020d26669ef8fcf89dbadff9d58a4addee63459ec4f15ddc3b651d40598bb`.
After the display session ended, a private copy of this executable
recovered revision 32. The optional analysis worker was unavailable in
that isolated directory. The packet writer and timeline were active.
While the private staging directory existed, a horizontal drag changed
the linked start from 1357692 to 1468839 ticks. Read-only SQLite inspection
showed packet 32 and working head 33. With no further edits the next batch
published 33. Packet modification times were 22:16:50 and 22:17:51 local.
These are observed publication timestamps, not an input-latency benchmark.

### Register changes

| Ticket | Previous | Current | Code-complete count change |
| --- | --- | --- | ---: |
| CC-49 | Partial | CodeComplete | +1 |
| CC-51 | Partial | Partial | 0 |
| CC-53 | Partial | Partial | 0 |
| CC-55 | Partial | Partial | 0 |
| CC-81 | Partial | CodeComplete | +1 |
| CC-82 | Partial | Partial | 0 |
| CC-83 | Remaining | CodeComplete | +1 |

No comparable runtime benchmark was run for any of these tickets.
