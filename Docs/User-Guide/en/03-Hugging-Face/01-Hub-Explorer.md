# Hub Explorer

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Hugging Face](README.md) | English | `v0.0.4 · Build 26123103` | [العربية](../../ar/03-Hugging-Face/01-Hub-Explorer.md) · [Русский](../../ru/03-Hugging-Face/01-Hub-Explorer.md) |

## Overview

Models/Datasets/Spaces tabs, 4 folder layouts, SQLite hub_roots bindings, and hf CLI rules.

## How It Works

1. Use the three explorer tabs (**Models**, **Datasets**, **Spaces**) to search Hugging Face, then analyze a branch or tag to pin its exact commit SHA. The repository card opens as plain text. Check individual files or filter and press **Only matching**. Hidden selections must be cleared or brought back into view before queueing.
2. Choose one of four folder layouts with a live destination preview before download. Enable **Use selected folder directly** to add zero wrapper folders and prevent duplicate project nesting.
3. Operational bindings are stored in SQLite (`hub_roots`) instead of placing permanent `.codera-revision.json` markers inside direct project roots. Enable **Verify and import destination** to index matching local files without downloading missing ones. Optional `Zip` output creates a separate copy.
4. Native Rust transfers support Git blob/LFS verification, speed limits, and resume. Public access needs no token; gated repositories use a read token from **Accounts**.

## Reference Table

| Mode | Relative Path | Behavior |
|:---|:---|:---|
| **Project Folder** (default) | `<dir>/<project>/` | Places repository contents directly inside the project folder |
| **Owner / Project** | `<dir>/<owner>/<project>/` | Optional, without type or revision layers |
| **Separate Revisions** | `<dir>/<project>/<revision>/` | Full ID, 12-char short ID, or branch/tag + short ID with collision extension |
| **Legacy Layout** | `<dir>/<kind>/<owner>/<project>/<full-sha>/` | Kept for compatibility with legacy tasks and `hf CLI` |

> [!WARNING]
> The optional `hf CLI` requires a separate installation, **Legacy Layout**, no custom subfolder, `owner/repo` format, full 40-char commit ID, and unlimited speed (`0`).

---

[Previous: Developer Tools](../02-GitHub/03-Developer-Tools.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Hugging Face Watchlist](02-Hugging-Face-Watchlist.md)
