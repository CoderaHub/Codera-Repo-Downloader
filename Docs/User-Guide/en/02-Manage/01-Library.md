# Library

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Manage](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/02-Manage/01-Library.md) · [Русский](../../ru/02-Manage/01-Library.md) |

## Overview

Smart Repository Update (10 diff categories), Verify, Repair, Link, Organize, and Smart Archive Update.

## How It Works

1. Library groups entries into one card per project with a platform icon and localized type badge (**Repository**, **Model**, **Dataset**, or **Space**), and asks you to select the intended root when multiple local copies exist.
2. Use **Update** (Smart Repository Update) to classify files into 10 categories respecting `all`, `rules`, and `manual` policies with `0 B` transfer when everything matches. **Verify** performs a read-only check distinguishing publisher vs local hashes.
3. **Repair** restores missing or corrupted files strictly within the pinned revision and offers a recovery backup before replacing locally modified files. **Import / Link Folder** connects a manually downloaded folder without claiming ownership of manual files, and **Open Folder** reveals the project root.
4. **Organize Existing Repository** flattens redundant wrapper folders safely using a read-only streaming `SHA-256` preview, staging rename for wrapper name collisions (such as `models/`), SQLite `organize_journal` crash recovery (resume or rollback), full post-move verification, atomic single-project DB update, and zero re-downloaded bytes.
5. **Smart Archive Update** checks GitHub release folders (and supports a portable Windows shortcut). **Audit library** detects corrupted files or duplicate hashes without deleting them, **Import / reindex** restores manifests from disk, and cleanup actions leave files and history intact with **Undo**.

## Reference Table

| Category | Meaning |
|:---|:---|
| `matched` | Matches locally and remotely (`0 B` transfer) |
| `remote_new` | New file added upstream |
| `local_missing` | Expected file missing from local folder |
| `corrupted` | File hash mismatch within the same revision |
| `remote_changed` | Changed remotely since saved baseline |
| `local_modified` | Modified locally (never overwritten silently) |
| `conflict` | Changed both locally and remotely |
| `local_extra` | Extra local file (never deleted automatically) |
| `remote_deleted` | Removed upstream (kept locally for safety) |
| `unverifiable` | No trusted digest available (never quarantined) |

> [!NOTE]
> Update and Organize never auto-delete local extra or upstream-removed files, and Organize never marks completion until full post-move SHA-256 verification succeeds.

---

[Previous: Queue](../01-Download/04-Queue.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: History](02-History.md)
