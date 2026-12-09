mkPackage:
{
  config,
  lib,
  pkgs,
  ...
}:

let
  inherit (lib)
    mkEnableOption
    mkOption
    mkIf
    types
    ;
  cfg = config.programs.sysprint;

  toLua =
    attrs:
    let
      key = builtins.replaceStrings [ "-" ] [ "_" ];
      str = s: "\"" + builtins.replaceStrings [ "\\" "\"" "\n" ] [ "\\\\" "\\\"" "\\n" ] + "\"";

      value =
        indent: v:
        if builtins.isBool v then
          (if v then "true" else "false")
        else if builtins.isInt v || builtins.isFloat v then
          toString v
        else if builtins.isString v then
          str v
        else if builtins.isList v then
          "{ ${builtins.concatStringsSep ", " (map (value indent) v)} }"
        else if builtins.isAttrs v then
          "{\n${fields "," (indent + "    ") v}${indent}}"
        else
          throw "sysprint: unsupported value in settings";

      fields =
        sep: indent: attrs:
        builtins.concatStringsSep "" (map (k: "${indent}${key k} = ${value indent attrs.${k}}${sep}\n"));
    in
    fields "" "" attrs;

  mkSection =
    name: fields:
    mkOption {
      type = types.submodule {
        options = {
          enabled = mkOption {
            type = types.bool;
            default = true;
            description = "Show the ${name} block";
          };
        }
        // lib.genAttrs fields (
          f:
          mkOption {
            type = types.bool;
            default = true;
            description = "Show `${f}` in the ${name} block";
          }
        );
      };
      default = { };
      description = "The `[${name}]` section";
    };
in
{
  options.programs.sysprint = {
    enable = mkEnableOption "SysPrint";

    package = mkOption {
      type = types.package;
      default = mkPackage pkgs;
      defaultText = lib.literalExpression "pkgs.callPackage ./nix/packages.nix { }";
      description = "The sysprint package to use";
    };

    settings = {
      logo = mkOption {
        type = types.str;
        default = "default";
        description = "Logo to display";
      };
      logo-color = mkOption {
        type = types.enum [
          "default"
          "red"
          "green"
          "blue"
          "yellow"
          "magenta"
          "purple"
          "cyan"
          "white"
          "black"
          "orange"
        ];
        default = "default";
        description = "Logo color";
      };
      custom-logo-path = mkOption {
        type = types.str;
        default = "none";
        example = "/home/user/custom_logo.txt";
        description = "Path to a custom ASCII logo file";
      };
      mini-logo-mode = mkOption {
        type = types.bool;
        default = false;
        description = "Mini logo mode";
      };

      fast-mode = mkOption {
        type = types.bool;
        default = false;
        description = "Fast mode";
      };
      compact-mode = mkOption {
        type = types.bool;
        default = false;
        description = "Compact mode";
      };

      hide-fetch-info = mkOption {
        type = types.bool;
        default = false;
        description = "Hide 'Fetch: SysPrint'";
      };
      config-stronger = mkOption {
        type = types.bool;
        default = false;
      };
      show-sysprint-start-time = mkOption {
        type = types.bool;
        default = true;
      };

      system = mkSection "system" [
        "os-name"
        "kernel"
        "os-version"
        "init"
        "host"
        "user"
        "uptime"
      ];
      cpu = mkSection "cpu" [
        "name"
        "ghz"
        "usage"
        "temp"
        "cores"
        "threads"
        "architecture"
      ];
      gpu = mkSection "gpu" [
        "name"
        "vram"
        "temp"
      ];
      memory = mkSection "memory" [ "ram" ];
      other = mkSection "other" [
        "de"
        "wm"
        "terminal"
        "shell"
        "battery"
        "locale-time"
      ];
      disks = mkSection "disks" [ "list" ];
    };
    extraSettings = mkOption {
      type = types.attrsOf types.anything;
      default = { };
      example = lib.literalExpression ''
        {
          order = [ "syste" "cpu" "memory" ];
          cpu.header_color_cpu = "red";
        }
      '';
      description = ''
        Extra config.lua keys not covered by `settings` (block order, header, colors, ...).
        Merged recursively over `settings`.
      '';
    };
  };
  config = mkIf cfg.enable {
    home.packages = [ cfg.package ];
    xdg.configFile."sysprint/config.lua".source = toLua (
      lib.recursiveUpdate cfg.settings cfg.extraSettings
    );
  };
}
