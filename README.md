# cargo-warp

## Overview

The tool allows users to build Rust projects and transfer built files to a specified destination using rsync. It supports standard Cargo builds and cross-compilation using either the `cross` tool or [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild).

## Usage
```bash
Usage:
  cargo warp [OPTIONS] <DESTINATION>
  cargo warp config init [--force]

Arguments:
  <DESTINATION>

Options:
  -c, --cross[=<CROSS>]
  -z, --zigbuild[=<ZIGBUILD>]
  -p, --package <PACKAGE>
  -t, --target <TARGET>
  -r, --release[=<RELEASE>]
  -h, --help               Print help
```

`--cross`, `--zigbuild` and `--release` can be passed as a flag (`--cross`) or with an explicit value (`--cross=false`).

`--zigbuild` builds with `cargo zigbuild` instead of `cargo build`; `cargo-zigbuild` and `zig` must be on your `PATH`.
`--cross` and `--zigbuild` are mutually exclusive: if both end up enabled (from flags or config), cargo-warp exits
with an error, and you can pass `--cross=false` or `--zigbuild=false` to override.

## Configuration

Create a starter config file:

```bash
cargo warp config init
```

By default, cargo-warp reads `config.toml` from:

- `$XDG_CONFIG_HOME/cargo-warp/config.toml`
- fallback: `~/.config/cargo-warp/config.toml`

A project can also have its own config, `cargo-warp.toml` or `.cargo-warp.toml`. cargo-warp looks for it in the
current directory and each parent directory, and uses the nearest one *instead of* the global config (the two are not
merged). cargo-warp prints the path of the config file it is using.

Example config:

```toml
[defaults]
release = true

[hosts.mypc]
cross = true
target = "aarch64-unknown-linux-gnu"

[hosts.dx13]
zigbuild = true
# The ".2.31" suffix caps the glibc version the binary requires (cargo-zigbuild only).
target = "aarch64-unknown-linux-gnu.2.31"

[hosts."*.lab.local"]
package = "deploy-agent"

[hosts."10.0.*"]
release = false
```

Host matching supports exact keys and wildcards (`*`, `?`).

When a destination is an SSH alias, cargo-warp attempts to resolve it via `ssh -G <host>` and also checks the resolved `HostName`.

Effective setting precedence:

1. CLI flags
2. Matched host config
3. `[defaults]`
4. Built-in defaults

Host match priority:

1. Exact destination host
2. Exact resolved SSH `HostName`
3. Wildcard destination host
4. Wildcard resolved SSH `HostName`

## Nix

The flake provides a package (`packages.<system>.default`) and a Home Manager
module that installs `cargo-warp` and generates `~/.config/cargo-warp/config.toml`:

```nix
{
  inputs.cargo-warp.url = "github:MattCairns/cargo-warp";

  # In your Home Manager configuration:
  imports = [ inputs.cargo-warp.homeManagerModules.default ];

  programs.cargo-warp = {
    enable = true;
    settings = {
      defaults.release = true;
      hosts = {
        mypc = {
          cross = true;
          target = "aarch64-unknown-linux-gnu";
        };
        dx13 = {
          zigbuild = true;
          target = "aarch64-unknown-linux-gnu.2.31";
        };
        "*.lab.local".release = true;
      };
    };
  };
}
```

An overlay (`overlays.default`) is also exported, providing `pkgs.cargo-warp`.

Run without installing: `nix run github:MattCairns/cargo-warp -- warp --help`.

## Examples
Building and sending the project to a remote PC called `mypc` using the `aarch64-unknown-linux-gnu` target:
```bash
cargo warp mypc:~/. --cross -t aarch64-unknown-linux-gnu -p foo
```

Building and sending the project to a remote PC called `mypc`:
```bash
cargo warp mypc:~/. -p foo
```

Building with `cargo zigbuild` for `aarch64` against glibc 2.31 and sending the `provisioner` binary to `dx13`:
```bash
cargo warp dx13:~/. --zigbuild -t aarch64-unknown-linux-gnu.2.31 -p provisioner
```
