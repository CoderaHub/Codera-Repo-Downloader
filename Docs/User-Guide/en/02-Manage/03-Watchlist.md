# Watchlist

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Manage](README.md) | English | `v0.0.3 · Build 26123101` | [العربية](../../ar/02-Manage/03-Watchlist.md) · [Русский](../../ru/02-Manage/03-Watchlist.md) |

## Overview

Track GitHub releases, HF branches/tags, and public HTTPS sites with scheduling and deduplication.

## How It Works

1. Track GitHub releases, Hugging Face branches/tags, and public HTTPS websites (`ETag` or `Last-Modified` required, optional regex filter, `2 GiB` cap, `SHA-256`, and single-file extraction from `Zip` or `tar.gz`).
2. Run manual checks or daily, weekly, or monthly schedules while the app is open (missed checks catch up on launch). Notifications are separated from opt-in per-project auto-update.
3. Deduplication prevents repeating notifications or jobs for the same revision; conflicts and local edits always require manual review. Compare commits, mark favorites, ignore tags, review retention deletions, and export `CSV`.

---

[Previous: History](02-History.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Statistics](04-Statistics.md)
