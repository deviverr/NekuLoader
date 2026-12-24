# Copyleft review of the shipped application

Checked with `cargo tree --locked --target <target> -e normal,no-proc-macro` for
Windows x64 (`x86_64-pc-windows-msvc`), macOS Apple silicon
(`aarch64-apple-darwin`) and Linux x64 (`x86_64-unknown-linux-gnu`).

- **option-ext (MPL-2.0)** is part of the application on all three systems, through
  `dirs-sys -> dirs -> tauri`. It is used unmodified. Its source archive and
  licence are in this archive. MPL-2.0 permits larger proprietary works; people who
  receive the application keep their MPL rights to those files.
- **cssparser, cssparser-macros, dtoa-short, selectors (MPL-2.0)** are used while
  building (`tauri-utils -> tauri-build / tauri-codegen`) and are not in the
  dependency tree of the finished application. Their sources are included anyway.
- **r-efi** offers `MIT OR Apache-2.0 OR LGPL-2.1-or-later` and is only used on UEFI
  targets. MIT applies.
- No package is available only under GPL or LGPL.
- npm: nothing under GPL, LGPL, AGPL or MPL was found in the packages.

Linux packages (`.deb`, `.rpm`) link to the GTK 3 and WebKitGTK 4.1 libraries of the
distribution and do not contain them. An AppImage would contain them, and
therefore needs their notices and sources; none is published.

yt-dlp, FFmpeg, Deno and SpotDL are not part of the application or its installer.
The user starts their download from the projects' own releases, and they run as
separate programs. See THIRD_PARTY_NOTICES.md.
