# BB Save Manager + Editor

> This is the **editor edition**: the save manager plus a built-in save editor. The manager on its own lives on the [`main`](../../tree/main) branch.

A save manager for Bloodborne on PC through [shadPS4](https://github.com/shadps4-emu/shadPS4), bbport, or anything else that keeps decrypted PS4 saves on disk. Store save states, sort them into groups and load any of them back in one click. Useful for boss practice, no-hit attempts and speedrun routing.

Works on **Linux** and **Windows**.

![BB Save Manager](docs/screenshot.png)

## Features

- **Import** the game's current save into your library under any name.
- **Drop** a save folder (one with `userdata0000` in it) from your file manager onto the saves list or a group to add it. The original folder is left alone.
- **Load** a stored save back into the game. Double-click, press Enter, or use **Reload** (Ctrl+R) to reload the last one.
- **Groups** keep different runs apart, e.g. *No-hit*, *Any% Speedrun*, *Boss practice*. Drag a save onto a group to move it.
- Saves are listed by name, with numbers in order (*2 - Gascoigne* comes before *10 - Orphan*).
- **Notes** on each save, plus search across names and notes.
- **Replace** a stored save with your current progress.
- **Auto-backups**: before every load, the current game save is backed up. The last 10 are kept.
- Deleted saves and groups go to your system trash, not straight to oblivion.
- Finds shadPS4 and bbport save folders on its own (also the shadPS4 Flatpak).

## Editing saves

Select a save in your library and press **Edit** (or `E`). If the save holds more than one character, pick one. The editor opens with the game's look:

- inventory and storage: add, remove or transform items, set quantities, upgrade weapons, edit gems and runes
- stats, echoes, insight, name, appearance and playtime
- bosses (kill or revive), flags, and teleporting to any lantern

![The save editor](docs/editor.png)

**Save** writes the changes back to that library save, and **Back** returns to the manager. A copy of the save goes to Auto-backups every time you open it in the editor, so you can always undo. Then **Load** it like any other save.

The editor only changes saves in your library, never the game's live save, so you can edit while the game is running. Loading the edited save follows the usual rule below: title screen or game closed. Opening the editor takes a few seconds the first time while it loads the item artwork.

The editor comes from [Noxde/Bloodborne-save-editor](https://github.com/Noxde/Bloodborne-save-editor). All the save-reading and editing work is theirs.

## Install

Grab the latest **BB Save Manager + Editor** build from the [Releases](../../releases) page (the ones without *+ Editor* are the plain manager). Both editions can be installed side by side.

| System  | File | How |
|---------|------|-----|
| Windows | `*-setup.exe` or `*.msi` | Run the installer. Windows may show a SmartScreen warning because the app isn't signed: *More info → Run anyway*. |
| Linux   | `*.AppImage` | `chmod +x` it and run it. |
| Debian / Ubuntu | `*.deb` | `sudo apt install ./BB*.deb` |

## Usage

1. **Game saves**: press **Detect** and choose your save folder, or use **Change** to pick it yourself. It's the `SPRJ0005` folder, usually at:
   - shadPS4 (Linux): `~/.local/share/shadPS4/savedata/1/CUSA00207/SPRJ0005`
   - shadPS4 (Windows): `%APPDATA%\shadPS4\savedata\1\CUSA00207\SPRJ0005`, or the `user\savedata` folder next to `shadPS4.exe` on portable installs
   - bbport: `~/.local/share/bbport/user/savedata/1/CUSA00207/SPRJ0005`

   The `CUSA` number depends on your game's region. If bbport links its save folder to shadPS4's, either path works; the link is left as is.

   Using something else? Any folder with decrypted PS4 saves (`userdata0000`, `userdata0001`, …) works: pick it with **Change**. Saves copied off a real PS4 are encrypted and need decrypting first (e.g. with Apollo Save Tool).
2. **Library**: where your stored saves live. It defaults to `Documents/BB Save Manager`.
3. Pick a group (or create one with **+**), then use **Import current** to store the save you're on.
4. Select a save and **Load save**.

> **Load only from the title screen, or with the game closed.** Bloodborne keeps your save in memory and will overwrite the file the moment it saves again. The usual practice loop is: quit to the title screen → load → continue.

### Keyboard shortcuts

| Key | Action |
|-----|--------|
| Enter / double-click | Load selected save |
| Ctrl+R | Reload last loaded save |
| Ctrl+S | Import current save |
| Ctrl+N | New group |
| Ctrl+F | Search |
| F5 | Refresh groups and saves (also happens when the window regains focus) |
| ↑ / ↓ | Select save |
| E | Edit save |
| F2 | Rename save |
| Delete | Delete save |

### Library layout

Plain folders, so you can back them up or share them:

```
BB Save Manager/
├── No-hit/
│   └── Pre Orphan/        ← copy of SPRJ0005 (+ a small .bbsm.json with the note)
├── Any% Speedrun/
└── .backups/              ← auto-backups
```

To use saves someone shared with you, drop their folders into a group folder.

## Building from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run dev      # run in development mode
npm run build    # build installers into src-tauri/target/release/bundle
cargo test --manifest-path src-tauri/Cargo.toml
```

Pushing a `v*-editor` tag (e.g. `v0.1.0-editor`) on this branch builds the Linux and Windows releases of the editor edition as a draft release.

## Credits

Save editor: [Noxde/Bloodborne-save-editor](https://github.com/Noxde/Bloodborne-save-editor) by Noxde and Valentino Amato (GPL-3.0). Item artwork comes from the game via that project.

Fonts: [Tenor Sans](https://fonts.google.com/specimen/Tenor+Sans) by Denis Masharov and [Source Sans 3](https://github.com/adobe-fonts/source-sans) by Adobe, both under the SIL Open Font License.

This is a fan project. It is not affiliated with Sony Interactive Entertainment or FromSoftware.

## License

[GPL-3.0](LICENSE).
