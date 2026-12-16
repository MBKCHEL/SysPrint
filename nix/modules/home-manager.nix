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

  colorType = types.enum [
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

  toLua =
    attrs:
    let
      key = builtins.replaceStrings [ "-" ] [ "_" ];
      str = s: "\"" + builtins.replaceStrings [ "\\" "\"" "\n" ] [ "\\\\" "\\\"" "\\n" ] s + "\"";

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
        builtins.concatStringsSep "" (
          map (k: "${indent}${key k} = ${value indent attrs.${k}}${sep}\n") (builtins.attrNames attrs)
        );
    in
    fields "" "" attrs;

  # config keys are case-sensitive nix attributes but sysprint treats
  # `foo-bar` and `foo_bar` as the same key, so unify them before merging
  normalizeKeys =
    attrs:
    lib.mapAttrs' (
      n: v:
      lib.nameValuePair (builtins.replaceStrings [ "-" ] [ "_" ] n) (
        if builtins.isAttrs v then normalizeKeys v else v
      )
    ) attrs;

  mkSection =
    name: suffix: title: fields:
    mkOption {
      type = types.submodule {
        options = {
          enabled = mkOption {
            type = types.bool;
            default = true;
            description = "Show the ${name} block";
          };
          "header-enabled-${suffix}" = mkOption {
            type = types.bool;
            default = true;
            description = "Show the header above the ${name} block";
          };
          "header-name-${suffix}" = mkOption {
            type = types.str;
            default = title;
            example = "── ${name} ──";
            description = "Header text of the ${name} block";
          };
          "header-color-${suffix}" = mkOption {
            type = colorType;
            default = "cyan";
            description = "Header color of the ${name} block";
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
      defaultText = lib.literalExpression "pkgs.callPackage ./nix/package.nix { }";
      description = "The sysprint package to use";
    };

    settings = {
      logo = mkOption {
        type = types.str;
        default = "default";
        description = "Logo to display";
      };
      logo-color = mkOption {
        type = colorType;
        default = "default";
        description = "Logo color";
      };
      custom-logo-path = mkOption {
        type = types.str;
        default = "none";
        example = "/home/user/custom_logo.txt";
        description = "Path to a custom ASCII logo file";
      };

      fast-mode = mkOption {
        type = types.bool;
        default = false;
        description = "Fast mode";
      };

      config-stronger = mkOption {
        type = types.bool;
        default = false;
      };
      show-sysprint-start-time = mkOption {
        type = types.bool;
        default = true;
      };

      system = mkSection "system" "system" "--- System info ---" [
        "os-name"
        "kernel"
        "arch"
        "os-version"
        "init"
        "host"
        "user"
        "uptime"
      ];
      cpu = mkSection "cpu" "cpu" "--- CPU info ---" [
        "name"
        "ghz"
        "usage"
        "temp"
        "cores"
        "threads"
      ];
      gpu = mkSection "gpu" "gpu" "--- GPU info ---" [
        "name"
        "vram"
        "temp"
      ];
      memory = mkSection "memory" "memory" "--- Memory info ---" [
        "ram"
        "ram-used"
        "ram-total"
        "swap-used"
        "swap-total"
        "swap"
      ];
      other = mkSection "other" "other" "--- Other info ---" [
        "de"
        "fetch-info"
        "wm"
        "terminal"
        "shell"
        "battery"
        "locale-time"
      ];
      disks = mkSection "disks" "disk" "--- Disks info ---" [ "list" ];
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
        Merged recursively over `settings`; `kebab-case` and `snake_case` keys are
        treated as the same key.'';
    };
  };
  config = mkIf cfg.enable {
    home.packages = [ cfg.package ];
    xdg.configFile."sysprint/config.lua".text =
      "-- Generated by home-manager (programs.sysprint), do not edit\n"
      + toLua (lib.recursiveUpdate (normalizeKeys cfg.settings) (normalizeKeys cfg.extraSettings));
  };
}
