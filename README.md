# SysPrint

*Read in Russian language:* **[READMEru.md](./READMEru.md)**

A fast, lightweight, and customizable system information fetch tool written in Rust. Inspired by `neofetch` and `fastfetch`.

---
## 🎨 Logo Gallery & Customization

Check out [LOGOS.md](./LOGOS.md) to see all supported OS logos, mini-modes, and custom ASCII examples.

> 🐧 **Supported Logos:** Alpine, Android, MacOS, Arch, Artix, Astra Linux, EndeavourOS, CachyOS, Debian, Fedora, FreeBSD, NetBSD, OpenBSD, OpenSUSE, Gentoo, Kali Linux, Manjaro, Linux Mint, NixOS, Pop!OS, Ubuntu, Void Linux, Zorin OS, Lubuntu, Xubuntu, Kubuntu, Red Hat, Bazzite, AlmaLinux, SteamOS, Nobara, Rocky Linux, Chimera Linux and Windows. More coming soon!  
> *If your distro isn't explicitly supported yet, SysPrint will fall back to the standard GNU/Linux penguin Tux logo.*

---
## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull request (zero new crates, clean builds, and `hyperfine` benchmarks for runtime changes). Thanks

---
### Config

* **Linux / BSD:** `~/.config/sysprint/config.lua`
* **Windows:** `%APPDATA%\sysprint\config.lua` *(usually `C:\Users\Name\AppData\Roaming\sysprint\config.lua`)*

Run `sysprint --generate-config` to write a default config. The legacy `config.toml` is still read when `config.lua` is absent.

On load the file is kept up to date: fields added in newer versions get their defaults automatically, while your values are preserved. Custom comments may be lost when the file is rewritten.

### Example `~/.config/sysprint/config.lua`

```lua
-- SysPrint configuration
-- When a CLI flag contradicts the config, `config_stronger = true` makes the config win.
-- Fast-mode disables GPU Vram and Temp info.
-- `order` is a list with the block order; an empty list falls back to the default.
-- logo_color sets the color of the info labels (OS:, CPU name:, ...).
-- Logos that contain color flags keep their own colors, so changing logo_color will not repaint them.
-- Use the {d} flag in a logo file to make that part follow logo_color.
-- `snake_case` and `kebab-case` keys are both accepted; the legacy `config.toml` is still read.
-- The file is kept up to date on load: new fields are added automatically. Custom comments may be lost.

logo = "default"
logo_color = "purple"
custom_logo_path = "~/FemboyLogo.txt"
config_stronger = false
fast_mode = false
show_sysprint_start_time = true
logo_gap = 3

order = { "system", "cpu", "gpu", "memory", "other", "disks" }

system = {
    enabled = true,
    header_color_system = "cyan",
    header_name_system = "--- System info ---",
    header_enabled_system = true,
    os_name = true,
    kernel = true,
    arch = false,
    os_version = false,
    init = false,
    host = false,
    user = true,
    uptime = true,
    order_system = { "os-name", "kernel", "os-version", "init", "host", "user", "uptime" },
    naming_system_opts = {
        arch = "Architecture",
        host = "Host",
        init = "Init",
        kernel = "Kernel",
        os_name = "OS",
        os_version = "OS Version",
        uptime = "Uptime",
        user = "User",
    },
}

cpu = {
    enabled = true,
    header_color_cpu = "cyan",
    header_name_cpu = "--- CPU info ---",
    header_enabled_cpu = true,
    name = true,
    ghz = false,
    usage = true,
    temp = true,
    cores = false,
    threads = false,
    order_cpu = { "cpu-name", "cpu-ghz", "cpu-usage", "cpu-temp", "cpu-cores", "cpu-threads" },
    naming_cpu_opts = {
        cpu_cores = "Cores",
        cpu_ghz = "GHz",
        cpu_name = "CPU name",
        cpu_temp = "CPU Temp",
        cpu_threads = "Threads",
        cpu_usage = "CPU Usage",
    },
}

gpu = {
    enabled = true,
    header_color_gpu = "cyan",
    header_name_gpu = "--- GPU info ---",
    header_enabled_gpu = true,
    name = true,
    vram = true,
    temp = true,
    order_gpu = { "gpu-name", "gpu-vram", "gpu-temp" },
    naming_gpu_opts = {
        gpu_name = "GPU",
        gpu_temp = "GPU Temp",
        gpu_vram = "VRAM",
    },
}

memory = {
    enabled = true,
    header_color_memory = "cyan",
    header_name_memory = "--- Memory info ---",
    header_enabled_memory = true,
    ram = true,
    ram_used = true,
    ram_total = true,
    swap_used = true,
    swap_total = true,
    swap = false,
    order_memory = { "ram", "swap" },
    naming_memory_opts = {
        ram = "RAM",
        swap = "Swap",
    },
}

other = {
    enabled = true,
    header_color_other = "cyan",
    header_name_other = "--- Other info ---",
    header_enabled_other = true,
    de = true,
    fetch_info = true,
    wm = false,
    terminal = true,
    shell = true,
    battery = false,
    battery_status = false,
    local_time = true,
    order_other = { "de", "fetch-info", "wm", "terminal", "shell", "battery", "locale-time" },
    naming_other_opts = {
        battery = "Battery",
        de = "DE",
        fetch_info = "Fetch",
        local_time = "Local Time",
        shell = "Shell",
        terminal = "Terminal",
        wm = "WM",
    },
}

disks = {
    enabled = true,
    header_color_disk = "cyan",
    header_name_disk = "--- Disks info ---",
    header_enabled_disk = true,
    list = true,
}
```
Example configuration via Nix - [NixConfig](nix/example_configuration.nix)



## Features
- 🚀 Blazing fast performance thanks to Rust
- 🎨 Beautiful ASCII art logos and colored CLI output
- 💻 Displays CPU, RAM, OS, Kernel, info using the `sysinfo` crate

---

## Installation

### Linux

#### Option 1: Fast Install (Precompiled Binary)
Download the latest binary from the [releases page](https://github.com/MBKCHEL/SysPrint/releases/latest) and install to download folder:
```bash
chmod +x ~/Downloads/sysprint-linux
sudo mv ~/Downloads/sysprint-linux /usr/local/bin/sysprint
```
To run:
``` bash
sysprint
```

*Или Если у вас русский интерфейс:*
```bash
chmod +x ~/Загрузки/sysprint-linux
sudo mv ~/Загрузки/sysprint-linux /usr/local/bin/sysprint
```

#### Option 2: Build from Source
```bash
git clone https://github.com/MBKCHEL/SysPrint.git
cd SysPrint
make install
```
Dependencies: cargo, gnumake. Check [Makefile](Makefile)


##### Nix / NixOS
For Nix or NixOS, you can install the program as follows:

###### non-Flake

1. Installing to profile
```Bash
nix-env -f . -i
```

2. via NixOS configuration
```nix
environment.systemPackages = [
  (pkgs.callPackage /path/to/SysPrint/nix/package.nix { })
];
```

3. Home-manager module
```nix
{
  imports = [
      "${binutils.fetchTarball "https://github.com/MBKCHEL/SysPrint/archive/main.tar.gz"}/nix/hm-module.nix"
  ];
  programs.sysprint.enable = true;
}
```

###### Flake

1. Quick start
```bash
nix run github:MBKCHEL/SysPrint
```

2. Via flake
```nix
inputs = {
  nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  sysprint = {
    url = github:MBKCHEL/SysPrint;
  };
};
```

#### Auto-run on Terminal Startup (Optional)
```bash
# For Bash
echo "sysprint" >> ~/.bashrc

# For Zsh
echo "sysprint" >> ~/.zshrc

# For Fish
echo "sysprint" >> ~/.config/fish/config.fish
```
### FreeBSD / OpenBSD / NetBSD
Option 1: Fast Install (Precompiled Binary)
Download the sysprint-freebsd binary from the Releases page
``` bash
chmod +x ~/Downloads/sysprint-freebsd
sudo mv ~/Downloads/sysprint-freebsd /usr/local/bin/sysprint
```
To run:
``` bash
sysprint
```

### Windows
Download the `.exe` from the Releases page and run it.

## Uninstallation
## Linux & BSD(FreeBSD, OpenBSD, NetBSD)
1. Remove binary:
   ``` bash
   sudo rm /usr/local/bin/sysprint
   ```
   
    On NixOS (if you installed to profile)
    ```Bash
    nix-env -e sysprint
    ```
    
2. Remove from terminal auto-run (if added):
   ``` bash
   # Bash
   sed -i '/sysprint/d' ~/.bashrc

   # Zsh
   sed -i '/sysprint/d' ~/.zshrc

   # Fish
   fish -c "sed -i '/sysprint/d' ~/.config/fish/config.fish"
   ```


## Windows 
1. Delete the downloaded sysprint.exe file.
2. If added to startup, press Win + R, type shell:startup, and delete the sysprint shortcut.
    
