# SysPrint

*Read in Russian language:* **[READMEru.md](./READMEru.md)**

A fast, lightweight, and customizable system information fetch tool written in Rust. Inspired by `neofetch` and `fastfetch`.

---
## 🎨 Logo Gallery & Customization

Check out [LOGOS.md](./LOGOS.md) to see all supported OS logos, mini-modes, and custom ASCII examples.

> 🐧 **Supported Logos:** Alpine, Android, MacOS, Arch, Artix, Astra Linux, EndeavourOS, CachyOS, Debian, Fedora, FreeBSD,NetBSD, OpenBSD, OpenSUSE,Gentoo, Kali Linux, Manjaro, Linux Mint, NixOS, Pop!OS, Ubuntu, Void Linux, Zorin OS, Lubuntu, Xubuntu, Kubuntu, and Windows. More coming soon!  
> *If your distro isn't explicitly supported yet, SysPrint will fall back to the standard GNU/Linux penguin Tux logo.*

---
### Config

* **Linux / BSD:** `~/.config/sysprint/config.toml`
* **Windows:** `%APPDATA%\sysprint\config.toml` *(usually `C:\Users\Имя\AppData\Roaming\sysprint\config.toml`)*

### Example `~/.config/sysprint/config.toml`

```toml
# SysPrint configuration
# When a CLI flag contradicts the config, `config-stronger = true` makes the config win.
# Fast-mode disable GPU Vram and Temp info.
# [order] it`s vec with order info point. If order full empty (even quotes prints default).
logo = "default"
logo-color = "purple"
custom-logo-path = "~/FemboyLogo.txt"
config-stronger = false
mini-logo-mode = false
fast-mode = false
compact-mode = false
hide-fetch-info = false
show-sysprint-start-time = true

[order]
order = [
    "system",
    "cpu",
    "gpu",
    "memory",
    "other",
    "disks",
]

[system]
enabled = true
header-color-system = "cyan"
header-enabled-system = true
os-name = true
kernel = true
arch = true
os-version = false
init = false
host = false
user = false
uptime = true

[cpu]
enabled = true
header-color-cpu = "cyan"
header-enabled-cpu = true
name = true
ghz = false
usage = true
temp = true
cores = false
threads = false

[gpu]
enabled = true
header-color-gpu = "cyan"
header-enabled-gpu = true
name = true
vram = true
temp = true

[memory]
enabled = true
header-color-memory = "cyan"
header-enabled-memory = true
ram = true
ram-used = true
ram-total = true
swap-used = true
swap-total = true
swap = false

[other]
enabled = true
header-color-other = "cyan"
header-enabled-other = true
de = true
wm = false
terminal = true
shell = true
battery = true
locale-time = false

[disks]
enabled = true
header-color-disk = "cyan"
header-enabled-disk = true
list = true


```
Example configuration via Nix - [NixConfig](nix/example_configuration.nix)

## When a CLI flag contradicts the config, `config-stronger = true` makes the config win
config-stronger = false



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
    
