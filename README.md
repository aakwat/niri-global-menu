# niri-global-menu

A global application menu for [niri](https://github.com/YaLTeR/niri) and
[Waybar](https://github.com/Alexays/Waybar). The menu of the focused window
(File, Edit, View, ...) is shown in the bar, the way macOS and KDE Plasma do it.

![The bar menu follows focus from LibreWolf to LibreOffice Calc, then inserts a chart from the bar](docs/demo.gif)

- Follows niri's focused window.
- Reads both menu protocols apps use on Linux: DBusMenu (Qt, Firefox) and
  GTK menus (`org.gtk.Menus`). An app must publish its menu over one of them;
  most Qt apps do, many GTK apps do not (see [App support](#app-support)).
- Dropdowns, submenus, checkboxes, radio items, disabled items, keyboard
  shortcut hints (`⇧⌃Z`) and item icons from your icon theme.
- Clicking an item activates it in the app.
- Styled with your normal Waybar CSS.

## Requirements

- niri
- Waybar built with CFFI module support
- GTK 3
- Rust and `pkg-config` to build, or Nix

## Install

### With Nix

```sh
git clone https://github.com/aakwat/niri-global-menu
cd niri-global-menu
nix profile install ./.nix
```

The module is installed to `~/.nix-profile/lib/libniri_global_menu_waybar.so`
and the debugging tool to `~/.nix-profile/bin/niri-global-menu`.

To update later:

```sh
nix profile upgrade .nix
```

### With Cargo

```sh
cargo build --release
```

The module is `target/release/libniri_global_menu_waybar.so`.

## Add it to Waybar

In `~/.config/waybar/config.jsonc`, declare the module and place it in a bar
section. Use the absolute path of the `.so` file.

```jsonc
{
  "cffi/global-menu": {
    "module_path": "/home/you/.nix-profile/lib/libniri_global_menu_waybar.so"
  },
  "modules-left": ["niri/workspaces", "cffi/global-menu"]
}
```

Restart Waybar. Focus an app that has a menu and it appears in the bar.

## Style it

The bar entry is a GTK `menubar` and each dropdown is a GTK `menu`. Both carry
the class `global-menu`. Shortcut hints carry the class `shortcut`.

```css
menubar.global-menu {
  background: transparent;
  border: none;
  box-shadow: none;
}

menubar.global-menu > menuitem {
  padding: 0 8px;
  color: #a89984;
}

menubar.global-menu > menuitem:hover {
  color: #fbf1c7;
}

menu.global-menu {
  background-color: rgba(29, 32, 33, 0.9);
  padding: 4px 0;
}

menu.global-menu menuitem {
  padding: 4px 12px;
  color: #a89984;
}

menu.global-menu menuitem:hover {
  color: #fbf1c7;
}

menu.global-menu menuitem:disabled {
  color: #665c54;
}

menu.global-menu .shortcut {
  color: #665c54;
}
```

## App support

An app must publish its menu on D-Bus. Some do it by default, some need a
setting. If an app was already open when the bar started and shows no menu,
restart the app.

| App | Status | What it needs |
| --- | --- | --- |
| Qt apps (FeatherPad, ...) | Works | Nothing |
| Qt file managers (PCManFM-Qt) | Works | Nothing |
| GTK apps with a widget menu bar (Nemo, ...) | Not supported | They draw the menu inside the window and publish nothing |
| GNOME apps without a menu bar (Files, ...) | Not supported | They have no menu to publish |
| LibreOffice (GTK) | Works | Keep the Standard Toolbar interface. The menu also stays inside the window; the Tabbed interface hides it there and from the bar as well. |
| LibreOffice (Qt 6) | Works | Start it with `SAL_USE_VCLPLUGIN=qt6` |
| Firefox, LibreWolf | Works | See below |
| Chromium, Electron | Not supported | They publish no menu under Wayland |
| GPUI apps (Zed) | Not supported | They publish no menu and draw their own |
| X11 apps (Xwayland) | Not supported | See below |

Tray icon menus are left out on purpose; they belong to the tray.

### X11 apps

Only native Wayland windows are supported. niri runs X11 apps through
Xwayland and reports every one of them under the same process, so the menu an
X11 app publishes cannot be matched to its window. This includes Chromium and
Electron apps started with `--ozone-platform=x11`.

### Firefox and LibreWolf

Set both preferences to `true` in `about:config`, then restart the browser:

- `widget.gtk.global-menu.enabled`
- `widget.gtk.global-menu.wayland.enabled`

The browser also needs to find `libdbusmenu-gtk3` at run time. Most
distributions provide it as a package. On Nix, install `libdbusmenu-gtk3` into
your profile and start the browser with the profile's `lib` directory on
`LD_LIBRARY_PATH`:

```sh
LD_LIBRARY_PATH="$HOME/.nix-profile/lib" librewolf
```

## Troubleshooting

`niri-global-menu` is a small terminal tool that prints what the bar would
show. Stop Waybar first: only one program can own the menu registrar name, so
the tool exits with `name already taken on the bus` while the bar is running.
Then run it, focus a window, and read the output:

```sh
niri-global-menu
```

- `focused: none` — niri reports no focused window.
- `(no menu)` — the focused app is not publishing a menu. Check the table above.
- A numbered menu tree — the app is fine. Type a number and press Enter to
  activate that item. If this works but the bar shows nothing, check the
  `module_path` in your Waybar config.

The same holds the other way round: if the bar shows no menu for any app, make
sure the tool is no longer running, then restart Waybar. A bar that starts
while the name is taken prints `name already taken on the bus` to Waybar's
output and stays empty.

## Development

The workspace has three crates:

| Crate | Purpose |
| --- | --- |
| `crates/core` | Finds the focused window's menu, reads it and activates items |
| `crates/cli` | The `niri-global-menu` debugging tool |
| `crates/waybar` | The Waybar module |

```sh
nix develop ./.nix
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Licence

GPL-3.0-or-later, the same as niri. See [LICENSE](LICENSE).
