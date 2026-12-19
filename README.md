# cosmic-applet-lid-off

A small [COSMIC](https://system76.com/cosmic) panel applet in the spirit of *Caffeine*: one click on the cup icon stops the laptop from suspending.

While it is on, the applet asks `systemd-logind` for a **block** inhibitor on:

- `handle-lid-switch`: closing the lid does nothing
- `sleep`: suspend and hibernate requests are refused
- `idle`: no automatic suspend after a period of inactivity

| Icon | State |
| --- | --- |
| Full cup | Inhibitor active, the laptop stays awake |
| Empty cup | Normal behaviour |

The inhibitor is a file descriptor held by the applet process. Clicking again closes it. If the applet or the panel exits, the lock is released automatically, so no stray processes are left behind.

## Requirements

- COSMIC desktop (tested on Fedora 44, COSMIC 1.12)
- Rust toolchain (`cargo`)
- systemd-logind

## Install

```bash
git clone https://github.com/gonced8/cosmic-applet-lid-off.git
cd cosmic-applet-lid-off
./install.sh
```

Then add **Lid Off** to the panel or dock: *Settings → Desktop → Panel → Configure applets*.

Everything is installed under `~/.local`. To remove it, run `./uninstall.sh` and remove the applet from the panel.

## Check that it works

```bash
systemd-inhibit --list
```

With the cup full you should see a `lid-off applet` entry with `sleep:idle:handle-lid-switch` and mode `block`.

## Equivalent shell alias

The applet does the same as this alias, as a toggle:

```bash
alias lid-off='systemd-inhibit --what=handle-lid-switch:sleep:idle --mode=block --why="lid-suspend off" sleep infinity'
```

## License

GPL-3.0-only
