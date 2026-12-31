![GitHub Release Archivist — Download releases. Verify files. Keep a local archive.](Frontend/cover.png)

# GitHub Release Archivist

**Windows desktop application** · v0.0.2 · Build 26123001 · English, Arabic and Russian

[Get started](#get-started) · [Build from source](#build-from-source) · [Account setup](OAuth-Configuration.md) · [Security](SECURITY.md) · [الدليل العربي](README.ar.md)

Keep the releases you depend on, even when a project ships hundreds of files. GitHub Release Archivist turns a repository link into a local collection of selected binaries, source snapshots, release notes and verification reports.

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

![The in-app guide connects eleven tools in the Windows workspace](Frontend/guide.png)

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

Public downloads work without signing in. For private repositories, open **Accounts**, request a device code and enter it directly on [GitHub](https://github.com/login/device). Review the requested permissions before authorizing. The desktop client uses the **CoderaHub Release Archivist** registration with public client ID `Ov23lik3vMPI99nWvsDM`.

Windows protects stored credentials with DPAPI. The app supports multiple accounts, personal access tokens and automatic renewal of eligible OAuth sessions. See [OAuth configuration](OAuth-Configuration.md) for fork registration and [Security](SECURITY.md) for revocation and reporting.

Release previews reuse recent metadata for up to a minute within the same account and scope. If a quota runs out, the preview shows when to retry. Background requests can wait for the reset.

## Build from source

Use Windows with Git, Node.js and npm, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools, a Windows SDK and WebView2. Prepare a shared development cache with a populated `rust\cargo` directory. The launcher uses Cargo in offline mode.

```powershell
git clone https://github.com/Abdulrahman3M/GitHub-Release-Archivist.git
Set-Location GitHub-Release-Archivist
$env:DEV_CACHE = Read-Host "Shared development cache path"
.\Run-Dev.cmd dev
```

| Command | Purpose |
|:---:|:---:|
| `Run-Dev.cmd dev` | Start the Tauri development window. |
| `Run-Dev.cmd test-local` | Check TypeScript, build the frontend and run offline Rust tests. |
| `Run-Dev.cmd test` | Include live public GitHub integration tests. These consume API quota. |

The launcher stages a disposable workspace outside the source tree. Shared Node dependencies and Cargo outputs stay in the development cache. The fixed WebView2 distribution runtime is excluded from Git. See [distribution requirements](AGENTS.md) before packaging.

## Project structure

- [Rust backend](Backend/src) handles GitHub requests, credentials, transfers, storage and archive verification.
- [React frontend](Frontend/src) provides the multilingual TypeScript interface hosted by Tauri v2.
- [Versioning](Versioning) contains the build launcher, manifests, [change history](Versioning/Changelog.md) and [verification notes](Versioning/Verification.ar.md).

GitHub Release Archivist is an independent desktop project. It is not affiliated with or endorsed by GitHub.

## License and checks

Original code is dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
See [dependency and brand review](THIRD-PARTY-NOTICES.md) and [contributing](CONTRIBUTING.md).
This independent application is not affiliated with GitHub.

## Single-file portable build

Copy the Windows x64 EXE alone. First launch extracts the embedded runtime to
`%LOCALAPPDATA%\GitHubReleaseArchivist\Runtime`. Allow 1.1 GiB of free space.
Startup works offline, checks file hashes and repairs damage using the EXE.
User data remains separate. GitHub transfers require network access.

For an explicitly requested build, place the complete Microsoft Fixed Version
x64 runtime in webview2/ and run `Versioning\Build.ps1 -Mode Portable`.
The script checks isolated launch, reuse and repair before replacing the EXE.
Rebuild to update WebView2. The adjacent .exe.sha256 file is optional.
Compare the digest with Get-FileHash -Algorithm SHA256 in PowerShell using a trusted reference.
A matching digest does not authenticate the publisher.
