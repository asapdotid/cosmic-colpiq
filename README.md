# Colpiq

Colpiq is a PowerToys-style toolbox for the COSMIC desktop, forked from [cosmic-toys](https://github.com/Pyxyll/cosmic-toys). It includes a color picker, Find Mouse, a screen ruler, and OCR, with a settings GUI and a configurable panel applet.

Tools run as native Wayland overlays and can be launched from the GUI, the applet, or a keyboard shortcut. They run directly, without a separate daemon.

![demo](demo.gif)

## Tools

| Tool                | What it does                                                                                                                             |
| ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| **Color Picker**    | Magnifier-on-cursor overlay, pixel-precision sampling, clipboard delivery, HEX/RGB/HSL/HSV/OKLCH readouts, recents history.              |
| **Find Mouse**      | Lost-cursor spotlight — a brief dimmed overlay with a bright ring around the pointer. Fully configurable radius, ring, dim, and feather. |
| **Screen Ruler**    | Measure pixel distances with a line or Ctrl-drag a rectangle. Shift snaps lines to configured angles; M toggles the magnifier. |
| **OCR (Live Text)** | **alpha** — drag over on-screen text to copy it, via the system `tesseract` binary (English only for now). Recognition quality varies.   |

## What's in the box

| Binary | Job |
|---|---|
| `colpiq` | Opens the settings GUI or runs a tool directly with `colpiq run <tool>`. |
| `colpiq-applet` | Panel applet for launching tools and viewing recent colors. |

The GUI and applet share configuration and color history through COSMIC config.

## Requirements

- COSMIC desktop on Wayland.
- Rust 1.95 or newer, Cargo, and `just` to build and install.
- `grim` 1.5.0 or newer for screen capture; older versions do not support COSMIC's capture protocol.
- `wl-clipboard` for copying results and `libnotify` for notifications.
- `tesseract` and its English language data for OCR.

## Install

Clone the fork and install both binaries and their desktop resources to `/usr`:

```sh
git clone https://github.com/asapdotid/colpiq.git
cd colpiq
sudo just install
```

The install recipe builds the workspace in release mode. Open **Colpiq** from the application launcher, or add **Colpiq Applet** through **COSMIC Settings → Panel → Configure panel applets**. No daemon or systemd service is required.

## Uninstall

From the project directory, remove the installed binaries and desktop resources:

```sh
sudo just uninstall
```

This leaves user configuration, color history, and keyboard shortcuts in place.

## Usage

Open Colpiq to configure tools and keyboard shortcuts. Launch tools from the GUI, panel applet, or a shortcut. They can also be run directly:

```sh
colpiq run color_picker
colpiq run find_mouse
colpiq run screen_ruler
colpiq run ocr
```

`colpiq --quiet` runs the color picker and prints the hex value without copying it or sending a notification.

## Caveats

- Screen capture uses a frozen screenshot via `grim`, not live frames.
- The magnifier may not appear until the pointer moves after the overlay opens.
- OCR is alpha and currently recognizes English only; recognition quality varies.
- The applet does not automatically reopen after a pick.

## Project structure

```text
colpiq/
├── src/        GUI, tool overlays, capture, configuration, and shortcuts
├── applet/     COSMIC panel applet
├── i18n/       GUI translations
├── resources/  Desktop entry, icon, and app metadata
├── dist/aur/   Arch Linux packaging files
├── Cargo.toml  Rust workspace and package metadata
└── justfile    Build, install, and uninstall recipes
```

## Development

Build both workspace binaries without installing them:

```sh
just build-release
```

## License

MIT.
