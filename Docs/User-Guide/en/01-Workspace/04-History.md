# History (Activity)

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Workspace](README.md) | English | `v0.0.4 · Build 26123102` | [العربية](../../ar/01-Workspace/04-History.md) · [Русский](../../ru/01-Workspace/04-History.md) |

## Overview

Filter past operations, export safe JSON metadata, and clean up independently with Undo.

## How It Works

1. **History** lives inside the **Activity** page tabs. Filter by **All**, **GitHub**, or **Hugging Face**, search by repository, tag, or path, and review post-download summaries or error messages for failed jobs.
2. Export visible history records to `Archivist-history.json`; exports include only safe metadata and never include credentials, tokens, or job URLs.
3. Clean up selected rows, the current page, or all history (except queued jobs) with confirmation and **Undo**. History cleanup is independent from Library and disk files.

---

[Previous: Library](03-Library.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Statistics (Activity)](05-Statistics.md)
