# Linux VM test — Uptime Tools 0.1.1

[Download the Linux x86-64 app](noryx-uptime-tools-linux-x64?raw=1) · [SHA-256 checksum](SHA256SUMS.txt)

This is the development candidate for VM testing. It does not replace the stable release. The application version remains **0.1.1**.

## Run

Download the app and SHA256SUMS.txt into the same folder, then run:

```sh
sha256sum -c SHA256SUMS.txt
chmod +x noryx-uptime-tools-linux-x64
./noryx-uptime-tools-linux-x64
```

Built on Ubuntu 24.04 for **x86-64**, requiring **glibc 2.39 or newer**, X11 or Wayland, and a working Vulkan driver. The VM needs a usable graphical desktop and Vulkan support; a successful build does not verify its virtual GPU. On Ubuntu, common runtime libraries can be installed with:

```sh
sudo apt install libxcb1 libxkbcommon0 libxkbcommon-x11-0 libxcb-cursor0 libvulkan1 mesa-vulkan-drivers libwayland-client0 libwayland-cursor0 libwayland-egl1
```

The app needs the **native Linux Uptime installation and matching ModSDK** for game features. Windows game executables are not a substitute. Missing game/mod/save locations can be configured in Settings. You can inspect the app without an installed game using:

```sh
./noryx-uptime-tools-linux-x64 --verify-assets
```

## Please check

- Window opening, scaling, minimize/maximize/restore and header dragging in your VM.
- Text, scrolling, dropdowns and System/Light/Dark appearance.
- Game/save/mod discovery with a native Linux Uptime installation.
- Snapshot opening: fast reads keep their progress dialog visible for at least 650 ms.
- Mod review and sandbox creation using a separate test world, followed by loading in Uptime.

Full Windows and Linux builds, strict lint checks and workspace tests passed for this candidate. Linux desktop behavior and native Linux game/SDK integration remain unverified until the VM test. No game files, SDK binaries or savegames are included.
