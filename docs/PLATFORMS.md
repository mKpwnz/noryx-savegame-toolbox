# Platforms

| Platform | v0.1.1 status |
| --- | --- |
| Windows x64 | App build and isolated Uptime 0.1.87 workflows tested. |
| Linux x86-64 | Native binary built on Ubuntu 24.04; 40 unit tests and synthetic-save CLI inspection passed. Requires X11 or Wayland and Vulkan. Linux GUI and native game/SDK integration are not yet tested. |
| macOS | Platform-layer preparation only. No macOS download or compatibility claim. |

Use the native game and matching SDK tools for the same operating system as the app. A Windows Uptime installation does not supply the Linux runner/validator.

The Linux binary is built against Ubuntu 24.04 system libraries. The release includes the app; game files and SDK executables are not redistributed. Runtime library details and validation scope are recorded in VALIDATION.md.

## Platform layer

Windows, Linux and macOS have separate definitions for save/cache directories, Steam locations and native game tools. Linux uses XDG directories and GPUI X11/Wayland window operations. The shared Unix window backend and macOS path definitions prepare the macOS port without treating Linux paths as macOS paths. macOS update signing, executable validation, process identity and packaging remain explicitly disabled until implemented and tested on macOS.
