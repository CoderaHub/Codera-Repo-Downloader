# Accounts

| Section | Language | Applies To | Other Languages |
|:---:|:---:|:---:|:---:|
| [Preferences](README.md) | English | `v0.0.4 · Build 26123102` | [العربية](../../ar/04-Preferences/03-Accounts.md) · [Русский](../../ru/04-Preferences/03-Accounts.md) |

## Overview

Isolated Hugging Face & GitHub credentials, DPAPI protection, OAuth Device Flow, and quota.

## How It Works

1. Hugging Face accounts stay strictly isolated from GitHub. Add a read token for gated repositories either for the current session only or remembered in SQLite (`hub_accounts`) protected with Windows DPAPI.
2. For GitHub, use a fine-grained read token or **OAuth Device Flow** (enter the code only at `github.com/login/device`). Advanced OAuth ID settings are for forks; the `repo` scope grants write access.
3. Eligible GitHub OAuth sessions renew automatically using DPAPI-protected storage and Windows Credential Manager. Check quota and reset timers, switch accounts for new requests, and revoke tokens remotely on the platform when needed.

---

[Previous: Settings](02-Settings.md) · [Section Index](README.md) · [Guide Index](../README.md) · [Next: Navigation](04-Navigation.md)
