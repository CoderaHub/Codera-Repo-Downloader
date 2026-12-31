# Developer Tools

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Configure](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/03-Configure/03-Developer-Tools.md) · [Русский](../../ru/03-Configure/03-Developer-Tools.md) |

## Overview

Optional GitHub CLI integration, read-only browsing, and 2-minute confirmation for writes.

## How It Works

1. Requires **GitHub CLI** (`gh.exe`) installed in its standard location. The selected app account takes precedence over the environment token and local `gh` session.
2. Browse branches, issues, pull requests, Actions runs, and installed extensions, or send read-only API queries. Review generated automation commands before running them in PowerShell.
3. Remote write actions (create branch/issue/PR, change state, rerun or cancel Actions) modify GitHub directly and require a single-use confirmation valid for two minutes.

---

[Previous: Accounts](02-Accounts.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Settings](04-Settings.md)
