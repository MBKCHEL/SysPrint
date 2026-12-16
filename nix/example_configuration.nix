# Example home-manager configuration for SysPrint.
# Every option below is shown with its default value, except where noted.
{
  imports = [ inputs.sysprint.homeManagerModules.default ];

  programs.sysprint = {
    enable = true;

    settings = {
      # Logo
      logo = "default"; # or a distro name, e.g. "nixos", "arch"
      logo-color = "default"; # or red, green, blue, ...
      custom-logo-path = "none"; # e.g. "~/my_logo.txt"

      # Behaviour
      config-stronger = false;
      fast-mode = false; # disables GPU VRAM and temperature info
      show-sysprint-start-time = true;

      # Blocks: turn off a whole block or single fields
      system.enabled = true;
      cpu.temp = false;
      gpu = {
        enabled = true;
        vram = false;
      };
      other.battery = false; # handy on a desktop PC
      disks.enabled = true;

      # Headers: rename/recolor/hide the line above a block
      system.header-name-system = "── System ──";
      cpu.header-color-cpu = "purple";
      gpu.header-enabled-gpu = true;
      disks.header-name-disk = "── Disks ──";
    };

    # Escape hatch for anything not exposed in `settings`
    # (e.g. `order`, per-block `order-*`, or brand-new config keys).
    extraSettings = {
      order = [
        "system"
        "cpu"
        "gpu"
        "memory"
        "other"
        "disks"
      ];
      cpu.order_cpu = [
        "cpu-name"
        "cpu-usage"
        "cpu-temp"
      ];
    };
  };
}
