# Repositories

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Configure](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/03-Configure/01-Repositories.md) · [Русский](../../ru/03-Configure/01-Repositories.md) |

## Overview

Batch archiving, full Git mirror history, selective source snapshots, and offline pages.

## How It Works

1. Enter one repository or comma-separated **Users & Organizations** to inspect and archive multiple repositories sequentially into a folder outside the app.
2. **Full Git History** uses Git for Windows (`git clone --mirror` / `git fetch`) to maintain `Repository.git`. Clone from the mirror locally to edit files; submodules and Git LFS require separate handling.
3. **Source Snapshot** downloads `Source.zip` or selective paths/globs with Git blob checks and `source.json` via the API. **Offline Pages** save local `index.html`, `releases.html`, and `pages.json`.

---

[Previous: Reports](../02-Manage/06-Reports.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Accounts](02-Accounts.md)
