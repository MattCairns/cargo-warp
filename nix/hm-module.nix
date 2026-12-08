self: {
  config,
  lib,
  pkgs,
  ...
}: let
  inherit (lib) mkEnableOption mkOption mkIf types;

  cfg = config.programs.cargo-warp;

  tomlFormat = pkgs.formats.toml {};

  boolOption = description:
    mkOption {
      type = types.nullOr types.bool;
      default = null;
      inherit description;
    };

  strOption = description:
    mkOption {
      type = types.nullOr types.str;
      default = null;
      inherit description;
    };

  hostSettingsModule = types.submodule {
    freeformType = tomlFormat.type;

    options = {
      cross = boolOption "Whether to build with cross instead of cargo.";
      zigbuild = boolOption "Whether to build with cargo-zigbuild instead of cargo.";
      release = boolOption "Whether to build in release mode.";
      package = strOption "Package name to build in a workspace.";
      target = strOption ''
        Rust target triple (e.g. aarch64-unknown-linux-gnu). With zigbuild, a
        glibc suffix such as aarch64-unknown-linux-gnu.2.31 is allowed.
      '';
    };
  };

  filterNulls = lib.filterAttrs (_: v: v != null);

  defaults = filterNulls cfg.settings.defaults;
  hosts = lib.filterAttrs (_: v: v != {}) (lib.mapAttrs (_: filterNulls) cfg.settings.hosts);

  configAttrs =
    lib.optionalAttrs (defaults != {}) {inherit defaults;}
    // lib.optionalAttrs (hosts != {}) {inherit hosts;};
in {
  options.programs.cargo-warp = {
    enable = mkEnableOption "cargo-warp, a cargo subcommand to build and transfer binaries to remote hosts";

    package = lib.mkPackageOption self.packages.${pkgs.stdenv.hostPlatform.system} "cargo-warp" {
      default = "default";
    };

    settings = {
      defaults = mkOption {
        type = hostSettingsModule;
        default = {};
        example = lib.literalExpression ''
          {
            release = true;
          }
        '';
        description = ''
          Default build settings applied to all destinations.
          These can be overridden by host-specific settings or CLI flags.
        '';
      };

      hosts = mkOption {
        type = types.attrsOf hostSettingsModule;
        default = {};
        example = lib.literalExpression ''
          {
            "mypc" = {
              cross = true;
              target = "aarch64-unknown-linux-gnu";
            };
            "dx13" = {
              zigbuild = true;
              target = "aarch64-unknown-linux-gnu.2.31";
            };
            "*.lab.local" = {
              release = true;
            };
          }
        '';
        description = ''
          Per-host build settings. Keys can be exact hostnames, SSH aliases,
          or wildcard patterns (using * and ?).

          Settings are resolved with the following precedence:
          CLI flags > host-specific config > defaults.
        '';
      };
    };
  };

  config = mkIf cfg.enable {
    home.packages = [cfg.package];

    xdg.configFile."cargo-warp/config.toml" = mkIf (configAttrs != {}) {
      source = tomlFormat.generate "cargo-warp-config.toml" configAttrs;
    };
  };
}
