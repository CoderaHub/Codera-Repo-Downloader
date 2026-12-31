# Codera Repo Downloader

**Windows desktop application** · v0.0.4 · Build 26123103 · English, Arabic and Russian

[Download for Windows](https://github.com/CoderaHub/Codera-Repo-Downloader/releases/latest) · [Get started](#get-started) · [Build from source](#build-from-source) · [Documentation](Docs/README.md) · [User Guide (AR/EN/RU)](Docs/User-Guide/README.md) · [Account setup](Docs/OAuth-Configuration.md) · [Security](SECURITY.md) · [الدليل العربي](Docs/README.ar.md)

Download GitHub releases, source snapshots and selected Hugging Face files from one Windows workspace. Both services share a queue and a searchable library. Credentials and network requests stay separate.

![Codera Repo Downloader v0.0.4 on Windows](Frontend/cover.png)

## Choose a source

**New download** detects the service from a full URL. For a short name, choose the service explicitly. Queue projects in order, move one to the front or schedule it for local time. Scheduling runs inside the application. An overdue job becomes eligible when you reopen it. Paused jobs still require a resume.

**Hub Explorer** searches models, datasets and Spaces. Analyze a revision to see sizes, the repository card and the exact commit. Check individual files or choose **Only matching** after filtering. Review the selected total before adding a job. Hidden selections must be cleared or brought back into view.

- New Hugging Face downloads default to **Project Folder** (`<dir>/<project>/`), with optional **Owner / Project**, **Separate Revisions** (full commit ID, 12-character short ID, or branch/tag + short ID with automatic collision extension), and **Legacy Layout** modes. Enable **Use selected folder directly** to avoid adding any wrapper folder. Operational bindings are stored in SQLite (`hub_roots`) rather than writing marker files into direct project roots. Optional Zip output is a separate copy.
- From **Library**, use **Import / Link Folder**, **Verify** (read-only), **Update** (smart diff across matched, new, missing, corrupted, changed, modified, conflicted, extra, removed, and unverifiable files), **Repair** (pinned revision), **Open Folder**, and **Organize Existing Repository** (safe crash-recoverable wrapper flattening with streaming SHA-256 verification and zero bytes re-downloaded). All four sidebar sections start collapsed by default and remember the user's last expanded/collapsed selection.
- To index a local snapshot, choose its exact directory and revision, select files and enable **Verify and import destination**. No missing files are downloaded in this mode.
- Choose **Update** in Library to review the last selection. Matching content can be reused after verification. Previous snapshots are preserved. The watchlist checks branches while the application is running.
- Public access requires no token. For gated repositories obtain permission from the publisher and use a read token in **Settings → Accounts**. Windows protection is used for saved tokens. The optional hf command line client requires a separate installation, compatible layout (not direct/short/ref modes), full commit ID and unlimited speed.

**Activity** groups history, statistics, logs and reports. **GitHub** groups Repositories, Watchlist and Developer Tools. **Preferences** groups Presets and Settings. The **Toggle Sidebar** button sits next to **Menu** in the toolbar row. Projects show platform icons and localized type badges (Repository, Model, Dataset, Space) without internal prefixes. Binary sizes use unified base-1024 units (B, KiB, MiB, GiB, TiB) with two decimal places above bytes. GitHub repositories without published releases default to `{ProjectName} - Source`. Multi-file transfers display a collapsible folder tree, pinned active files, stabilized ETA, live project tab progress across pages, and persisted post-download summaries (start/end time, total and active transfer duration, average speed).

## Get started

1. Open **New download** and paste a GitHub repository, release page or public release file URL.
2. Pick a destination and a download profile. Choose the latest stable version, a specific tag or a range of releases.
3. Select the platforms and file types you need. Set separate rules for stable versions and pre-releases.
4. Select **Analyze**. Review the matching files, available space and known sizes. Source archives may have an unknown size until transfer begins.
5. Start the download. Open **Queue** to follow each project and **Library** to inspect the completed archives.

**Example** · Keep Windows builds and source code for stable releases, but only source snapshots for pre-releases. Enable a separate folder per version to keep the release link and notes alongside its files.

## Smart Archive Update

Open **Library → Update** for a saved project or **Smart Archive Update** for a folder you assembled manually. Choose the project folder itself. The scanner reads the repository shortcut when available. Otherwise paste the repository URL, then choose **Scan and verify**.

- Review missing releases, missing assets and repair candidates separately. Select individual rows or filter first and choose **Select visible**. **Windows x64 + source** targets stable Windows x64 setup and portable ZIP names plus source snapshots. It selects only source for pre-releases.
- **Verified** means the SHA-256 digest matches GitHub. **Local check only** indicates weaker evidence, such as file size or ZIP structure. Review skipped items before proceeding. The scanner ignores hidden dot paths and reparse points and walks up to five subfolder levels.
- Choose ZIP or folder output. Preview the selected downloads before confirming. Each changed version gets a new sibling copy. ZIP updates can reuse matching release files from loose files and existing ZIPs. Extra files stay in the original. Recognized 7z and tar archives can be checked but are not rewritten or merged in place.
- In the portable app, **Create folder shortcut** adds a Windows shortcut pointing to the current executable. Opening it loads the folder for review without starting a download. If you move the executable, recreate the shortcut.

## Inside the workspace

![The in-app guide connects fifteen topics in the Windows workspace](Frontend/guide.png)

| Area | What you can do |
|:---:|:---:|
| Queue | Run projects in parallel or in sequence. Pause and resume individual jobs, review transfer speed and retry interrupted downloads. |
| Library | Browse one entry per project, inspect versions, audit archives, restore an index from disk and export a project report. |
| History | Review earlier operations, clear records with confirmation and undo the change without deleting the files. |
| Statistics | Filter transfer volume, activity and outcomes by project and time period. |
| User guide | Open the book icon beside Information, search topics and jump directly to a tool. |

## Archive and verify

Keep folders uncompressed or package them using an available archive engine. The application avoids redundant compression for common packaged formats. It calculates SHA-256 checksums and can audit stored files against recorded values. A local checksum detects changes since archiving. Verify publisher signatures separately before running downloaded software.

For repository backups, select a branch or commit and the paths you want to preserve. Optional Git mirrors require Git for Windows. Use the watchlist to check for new releases while the application is running.

## Accounts and request limits

Public downloads work without signing in. For private repositories, open **Accounts**, request a device code and enter it directly on [GitHub](https://github.com/login/device). Review the requested permissions before authorizing. The desktop client uses the **Codera Repo Downloader** registration with public client ID `Ov23lik3vMPI99nWvsDM`.

Windows protects stored credentials with DPAPI. The app supports multiple accounts, personal access tokens and automatic renewal of eligible OAuth sessions. See [OAuth configuration](Docs/OAuth-Configuration.md) for fork registration and [Security](SECURITY.md) for revocation and reporting.

Release previews reuse recent metadata for up to a minute within the same account and scope. If a quota runs out, the preview shows when to retry. Background requests can wait for the reset.

## Build from source

Use Windows with Git, Node.js and npm, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, a Windows SDK and WebView2. Prepare a shared development cache with a populated `rust\cargo` directory. The launcher uses Cargo in offline mode.

```powershell
git clone https://github.com/CoderaHub/Codera-Repo-Downloader.git
Set-Location Codera-Repo-Downloader
$env:DEV_CACHE = Read-Host "Shared development cache path"
.\Run-Dev.cmd dev
```

| Command | Purpose |
|:---:|:---:|
| `Run-Dev.cmd dev` | Start the Tauri development window. |
| `Run-Dev.cmd test-local` | Check TypeScript, build the frontend and run offline Rust tests. |
| `Run-Dev.cmd test` | Include live public GitHub and Hugging Face integration tests. These consume API quota. |

The launcher stages a disposable workspace outside the source tree. Shared Node dependencies and Cargo outputs stay in the development cache. The fixed WebView2 distribution runtime is excluded from Git. See [distribution requirements](AGENTS.md) before packaging.

## Project structure

- [Rust backend](Backend/src) handles GitHub and Hugging Face requests, credentials, transfers, storage and archive verification.
- [React frontend](Frontend/src) provides the multilingual TypeScript interface hosted by Tauri v2.
- [Versioning](Versioning) contains the build launcher, manifests, [change history](Versioning/Changelog.md) and [verification notes](Versioning/Verification.ar.md).

Codera Repo Downloader is an independent desktop project with no affiliation to GitHub or Hugging Face.

## License and checks

Original code is dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
See [dependency and brand review](Docs/THIRD-PARTY-NOTICES.md) and [contributing](CONTRIBUTING.md).

## Single-file portable build

Copy the Windows x64 EXE alone. First launch extracts the embedded runtime to
`%LOCALAPPDATA%\GitHubReleaseArchivist\Runtime`. Allow 1.1 GiB of free space.
Startup works offline, checks file hashes and repairs damage using the EXE.
User data remains separate. Online transfers require network access.

For an explicitly requested build, place the complete Microsoft Fixed Version
x64 runtime in webview2/ and run `Versioning\Build.ps1 -Mode Portable`.
The script checks isolated launch, reuse and repair before replacing the EXE.
Rebuild to update WebView2. The adjacent .exe.sha256 file is optional.
Compare the digest with Get-FileHash -Algorithm SHA256 in PowerShell using a trusted reference.
A matching digest does not authenticate the publisher.
