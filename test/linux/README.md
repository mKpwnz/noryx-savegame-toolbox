# Linux desktop test — Uptime Tools 0.1.1

[Download the single-file AppImage](noryx-uptime-tools-linux-x64.AppImage?raw=1) · [SHA-256 checksum](SHA256SUMS.txt)

Download **noryx-uptime-tools-linux-x64.AppImage**. It contains the app and its X11, Wayland and keyboard-library dependencies. You do not need to install the previous desktop-library package list.

## Start on the desktop

Right-click the downloaded AppImage, open **Properties → Permissions**, enable **Executable as Program**, then double-click it. Browsers do not grant the execute permission automatically. No installation or administrator access is needed.

Or run from its download folder:

```sh
chmod +x noryx-uptime-tools-linux-x64.AppImage
./noryx-uptime-tools-linux-x64.AppImage
```

If the VM blocks FUSE mounting, the same file can extract and run privately:

```sh
./noryx-uptime-tools-linux-x64.AppImage --appimage-extract-and-run
```

For checksum verification, download SHA256SUMS.txt beside the AppImage and run `sha256sum -c SHA256SUMS.txt`.

## System requirements

- x86-64 Linux, glibc 2.39 or newer (Ubuntu 24.04 or newer).
- A graphical X11 or Wayland desktop and a working Vulkan driver. Graphics drivers remain part of the host system/VM.
- Native Linux Uptime and its matching SDK for game operations. Neither is included in the download.

The app prefers installed system libraries to preserve the host graphics stack; bundled copies cover missing desktop libraries. The native SDK runs with its normal host environment. System glibc and graphics drivers are not bundled. The AppImage runtime itself includes FUSE support without requiring libfuse2.

## Test scope

Headless startup is checked in a private minimal Linux filesystem containing only basic C-runtime libraries: the raw ELF fails there, while the AppImage's --verify-assets succeeds. No desktop automation is used. Linux native game integration and the rounded window appearance still need your VM review. Normal Linux windows now use rounded corners; maximized/fullscreen windows fill their work area without rounding.

The application version remains **0.1.1**. This branch is a test candidate, not a published stable release.

The Linux **Change** installation and **Add mod location** actions use an integrated folder browser, without requiring the desktop portal service. It supports editable paths, folder/parent navigation, confirmation and Escape/Cancel. Invalid or unavailable folders produce visible messages.
