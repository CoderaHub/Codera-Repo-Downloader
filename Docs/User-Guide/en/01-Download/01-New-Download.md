# New Download

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Download](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/01-Download/01-New-Download.md) · [Русский](../../ru/01-Download/01-New-Download.md) |

## Overview

Automatic platform detection, scheduling, selective rules, batch import, and compression.

## How It Works

1. Automatic mode detects GitHub or Hugging Face from a pasted URL; for short names select the platform manually. Choose **In queue order**, **Prioritize now**, or local **Schedule** (runs while the app is open).
2. Paste `owner/repo`, a GitHub releases URL, or a permanent public release asset link, then select **Analyze**. Use **Import** to queue a saved `TXT`, `CSV`, or `JSON` list of repositories.
3. Pick a download profile such as **All releases · selective** to apply separate platform and file-category rules for stable releases and pre-releases. Review the selected files and available space before starting.
4. Repositories without published releases default to `{ProjectName} - Source` (for example `Project - Source.zip`). Choose one folder per release or a flat layout, and pick **None** or `Zip`, `7z`, `tar.gz`, `tar.xz` (or external `WinRAR` / `7-Zip` for `Zip`).
5. Press `+` in the top tab bar to analyze another project without interrupting running jobs. When GitHub API quota is exhausted, a permanent public release asset URL can still download with local hash checks.

> [!TIP]
> Use the `+` button in the top tab bar to analyze multiple projects concurrently without pausing active downloads.

---

[Section Index](README.md) · [Guide Index](../README.md) · [Next: Hub Explorer](02-Hub-Explorer.md)
