# Project instructions

## Windows runtime and distribution

- Preserve the project-local `webview2/` Fixed Version Runtime. It is intentionally excluded from Git. On fresh checkouts, obtain a complete trusted Microsoft runtime matching the target architecture before packaging. Check its version and updates before each distribution.
- Keep development dependencies in the shared DevCache. Never require DevCache, development tools, or the source tree on end-user machines. Do not create release artifacts unless requested.
- Every Windows distribution must start offline on a machine without a preinstalled WebView2 Runtime. Embed the complete Fixed Version Runtime inside a single production Portable EXE. Keep the runtime in the installed layout of every installer, including NSIS. An installer must carry the runtime payload itself. An executable without an embedded runtime, a download bootstrapper or a reference to the developer's runtime is insufficient.
- Before publishing, inspect the actual packaged files and test extraction or installation and first launch on a clean offline Windows machine without Evergreen, DevCache, or a WebView2 path override. Verify that the UI renders and the running WebView2 process comes from the distributed folder. Block publication if any check fails or is skipped.
- These are distribution requirements. Build.ps1 Portable must verify first launch, reuse and offline repair with the EXE alone. The presence of the ignored runtime in the project does not prove that a package includes it.
