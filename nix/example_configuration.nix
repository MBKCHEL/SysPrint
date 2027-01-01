# Example home-manager configuration for SysPrint.
# Values shown are the defaults unless marked otherwise.
{ inputs, ... }:
{
  imports = [ inputs.sysprint.homeManagerModules.default ];

  programs.sysprint = {
    enable = true;

    settings = {
      # Logo
      logo = "default"; # or a distro name, e.g. "nixos", "arch"
      logo-color = "default"; # or red, green, blue, #rrggbb, ...
      custom-logo-path = "none"; # e.g. "~/my_logo.txt"
      hide-logo = false;
      logo-gap = 3;

      # Behaviour
      config-stronger = false;
      fast-mode = false; # disables GPU VRAM and temperature info
      show-sysprint-start-time = true;

      # Block order
      order = [
        "system"
        "cpu"
        "gpu"
        "memory"
        "other"
        "disks"
      ];

      # Blocks: turn off a whole block or single fields
      system.enabled = true;
      cpu.temp = false; # example override
      gpu = {
        enabled = true;
        vram = false; # example override
      };
      memory = {
        enabled = true;
        swap = true;
      };
      other = {
        enabled = true;
        battery = false; # handy on a desktop PC
        battery-status = false;
        local-time = true;
      };
      disks.enabled = true;

      # Headers: rename/recolor/hide the line above a block
      system.header-name-system = "── System ──"; # example override
      cpu.header-color-cpu = "purple"; # example override
      gpu.header-enabled-gpu = true;
      disks.header-name-disk = "── Disks ──"; # example override

      # Per-section field order, labels and separators
      cpu.order-cpu = [
        "cpu-name"
        "cpu-usage"
        "cpu-temp"
      ];
      system.naming-system-opts = {
        os_name = "OS";
        kernel = "Kernel";
        arch = "Architecture";
        os_version = "OS Version";
        init = "Init";
        host = "Host";
        user = "User";
        uptime = "Uptime";
      };
      memory.custom-separator-memory = {
        ram = ":";
        swap = ":";
      };
    };

    # Escape hatch for brand-new config.lua keys not exposed in `settings` yet.
    extraSettings = {
      # example_new_key = true;
    };
  };
}
