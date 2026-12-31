# Queue

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Download](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/01-Download/04-Queue.md) · [Русский](../../ru/01-Download/04-Queue.md) |

## Overview

Parallel/sequential modes, collapsible file tree, binary units, ETA, summaries, and safe removal.

## How It Works

1. Switch between **Sequential** and **Parallel** modes. Multi-file transfers organize items into a collapsible folder tree with active files pinned at the top, and project tabs show live batch progress even while browsing other pages.
2. Sizes and speeds use unified binary units (`B`, `KiB`, `MiB`, `GiB`, `TiB`) with two decimal places above bytes. ETA uses a stabilized `dual-EMA` estimator that resets after pauses or disconnects.
3. Completed cards record start time, finish time, total duration, active transfer duration, and average speed while excluding reused or imported bytes from network speed. Right-click a project tab or sidebar item for quick actions.
4. Pause individual jobs or the whole queue; keep partial files on disk for safe range resume. Use **Recover interrupted downloads** after restart. Removal lets you keep files (list only) or delete only app-owned files while protecting siblings and untracked files.

> [!WARNING]
> Save any open work in other applications before enabling shutdown after the queue finishes.

---

[Previous: Presets](03-Presets.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Library](../02-Manage/01-Library.md)
