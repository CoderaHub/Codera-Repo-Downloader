# Settings

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Configure](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/03-Configure/04-Settings.md) · [Русский](../../ru/03-Configure/04-Settings.md) |

## Overview

Default HF folder layout, concurrency, speed limits, theme/language, and config import/export.

## How It Works

1. Set the global **Default Hugging Face folder layout** (**Project Folder**, **Owner / Project**, **Separate Revisions**, or **Legacy Layout**) for new downloads without altering existing or in-progress jobs.
2. Configure `1–6` simultaneous downloads, `1–6` connections per release, speed cap (`0` removes the cap and enables parallel ranges for eligible large files), archive engines, low-resource compression, and periodic library/update check intervals.
3. Switch language (EN / AR / RU), light or dark mode, and custom gradients from the title bar. Export or import settings and presets (`Archivist-settings.json`); imports preserve your destination, queue, and accounts.

---

[Previous: Developer Tools](03-Developer-Tools.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Navigation](05-Navigation.md)
