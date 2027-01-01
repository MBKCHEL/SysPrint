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

  colorType = types.either
    (types.enum [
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
      "gray"
    ])
    (types.strMatching "#[0-9a-fA-F]{6}");

  toLua =
    attrs:
    let
      key = builtins.replaceStrings [ "-" ] [ "_" ];
      str =
        s:
        "\""
        + builtins.replaceStrings
          [ "\\" "\"" "\n" "\r" "\t" ]
          [ "\\\\" "\\\"" "\\n" "\\r" "\\t" ]
          s
        + "\"";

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
        if builtins.isAttrs v then
          normalizeKeys v
        else if builtins.isList v then
          map (item: if builtins.isAttrs item then normalizeKeys item else item) v
        else
          v
      )
    ) attrs;

  mkSection =
    {
      name,
      suffix,
      title,
      fields,
      separators ? null,
      order ? null,
      naming ? null,
    }:
    mkOption {
      type = types.submodule {
        options =
          {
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
          // lib.optionalAttrs (separators != null) {
            "custom-separator-${suffix}" = mkOption {
              type = types.attrsOf types.str;
              default = separators;
              description = "Separators between labels and values in the ${name} block";
            };
          }
          // lib.optionalAttrs (order != null) {
            "order-${suffix}" = mkOption {
              type = types.listOf types.str;
              default = order;
              description = "Order of fields in the ${name} block";
            };
          }
          // lib.optionalAttrs (naming != null) {
            "naming-${suffix}-opts" = mkOption {
              type = types.attrsOf types.str;
              default = naming;
              description = "Custom labels for fields in the ${name} block";
            };
          }
          // lib.mapAttrs (
            field: default:
            mkOption {
              type = types.bool;
              inherit default;
              description = "Show `${field}` in the ${name} block";
            }
          ) fields;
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

      hide-logo = mkOption {
        type = types.bool;
        default = false;
        description = "Hide the ASCII logo";
      };
      logo-gap = mkOption {
        type = types.ints.unsigned;
        default = 3;
        description = "Number of spaces between the ASCII logo and the info";
      };

      fast-mode = mkOption {
        type = types.bool;
        default = false;
        description = "Fast mode";
      };

      config-stronger = mkOption {
        type = types.bool;
        default = false;
        description = "Make config values win over conflicting CLI flags";
      };
      show-sysprint-start-time = mkOption {
        type = types.bool;
        default = true;
        description = "Show SysPrint startup time";
      };

      order = mkOption {
        type = types.listOf types.str;
        default = [
          "system"
          "cpu"
          "gpu"
          "memory"
          "other"
          "disks"
        ];
        description = "Order of the info blocks";
      };

      system = mkSection {
        name = "system";
        suffix = "system";
        title = "--- System info ---";
        fields = {
          "os-name" = true;
          kernel = true;
          arch = true;
          "os-version" = true;
          init = true;
          host = true;
          user = true;
          uptime = true;
        };
        separators = {
          os_name = ":";
          kernel = ":";
          os_version = ":";
          init = ":";
          host = ":";
          user = ":";
          uptime = ":";
        };
        order = [
          "os-name"
          "kernel"
          "os-version"
          "init"
          "host"
          "user"
          "uptime"
        ];
        naming = {
          os_name = "OS";
          kernel = "Kernel";
          arch = "Architecture";
          os_version = "OS Version";
          init = "Init";
          host = "Host";
          user = "User";
          uptime = "Uptime";
        };
      };
      cpu = mkSection {
        name = "cpu";
        suffix = "cpu";
        title = "--- CPU info ---";
        fields = {
          name = true;
          ghz = true;
          usage = true;
          temp = true;
          cores = true;
          threads = true;
        };
        separators = {
          cpu_name = ":";
          cpu_ghz = ":";
          cpu_usage = ":";
          cpu_temp = ":";
          cpu_cores = ":";
          cpu_threads = ":";
        };
        order = [
          "cpu-name"
          "cpu-ghz"
          "cpu-usage"
          "cpu-temp"
          "cpu-cores"
          "cpu-threads"
        ];
        naming = {
          cpu_name = "CPU name";
          cpu_ghz = "GHz";
          cpu_usage = "CPU Usage";
          cpu_temp = "CPU Temp";
          cpu_cores = "Cores";
          cpu_threads = "Threads";
        };
      };
      gpu = mkSection {
        name = "gpu";
        suffix = "gpu";
        title = "--- GPU info ---";
        fields = {
          name = true;
          vram = true;
          temp = true;
        };
        separators = {
          gpu_name = ":";
          gpu_vram = ":";
          gpu_temp = ":";
        };
        order = [
          "gpu-name"
          "gpu-vram"
          "gpu-temp"
        ];
        naming = {
          gpu_name = "GPU";
          gpu_vram = "VRAM";
          gpu_temp = "GPU Temp";
        };
      };
      memory = mkSection {
        name = "memory";
        suffix = "memory";
        title = "--- Memory info ---";
        fields = {
          ram = true;
          "ram-used" = true;
          "ram-total" = true;
          "swap-used" = true;
          "swap-total" = true;
          swap = true;
        };
        separators = {
          ram = ":";
          swap = ":";
        };
        order = [
          "ram"
          "swap"
        ];
        naming = {
          ram = "RAM";
          swap = "Swap";
        };
      };
      other = mkSection {
        name = "other";
        suffix = "other";
        title = "--- Other info ---";
        fields = {
          de = true;
          "fetch-info" = true;
          wm = true;
          terminal = true;
          shell = true;
          battery = true;
          "battery-status" = false;
          "local-time" = true;
        };
        separators = {
          de = ":";
          fetch_info = ":";
          wm = ":";
          terminal = ":";
          shell = ":";
          battery = ":";
          local_time = ":";
        };
        order = [
          "de"
          "fetch-info"
          "wm"
          "terminal"
          "shell"
          "battery"
          "local-time"
        ];
        naming = {
          de = "DE";
          fetch_info = "Fetch";
          wm = "WM";
          terminal = "Terminal";
          shell = "Shell";
          battery = "Battery";
          local_time = "Local Time";
        };
      };
      disks = mkSection {
        name = "disks";
        suffix = "disk";
        title = "--- Disks info ---";
        fields = {
          list = true;
        };
        separators = {
          disks = ":";
        };
      };
    };
    extraSettings = mkOption {
      type = types.attrsOf types.anything;
      default = { };
      example = lib.literalExpression ''
        {
          order = [ "system" "cpu" "memory" ];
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
