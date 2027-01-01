# SysPrint

Быстрый, легковесный и настраиваемый инструмент для вывода системной информации, написанный на Rust. Создан под вдохновением от `neofetch` и `fastfetch`.

## 🎨 Галерея логотипов и кастомизация

Посмотрите файл [LOGOS.md](./LOGOS.md), чтобы увидеть все поддерживаемые логотипы операционных систем, мини-режимы и примеры пользовательского ASCII-арта.

> 🐧 **Поддерживаемые логотипы:** Alpine, Android, MacOS, Arch, Artix, Astra Linux, EndeavourOS, CachyOS, Debian, Fedora, FreeBSD, NetBSD, OpenBSD, OpenSUSE, Gentoo, Kali Linux, Manjaro, Linux Mint, NixOS, Pop!OS, Ubuntu, Void Linux, Zorin OS, Lubuntu, Xubuntu, Kubuntu, Red Hat, Bazzite, AlmaLinux, SteamOS, Nobara, Rocky Linux, Chimera Linux и Windows. Скоро появится еще больше!
> _Если ваш дистрибутив пока не поддерживается явно, SysPrint переключится на стандартный логотип пингвина Такса (GNU/Linux)._

---
## Содействие

Содействие приветствуется! Пожалуйста читайте [CONTRIBUTING.md](CONTRIBUTING.md) перед открытием ишью или пулл реквеста (НЕ добавляйте новый крейтов, чистый билд, и `hyperfine` бенчмарк для рантайм изменений). Спасибо

---
### Конфигурация

- **Linux / BSD:** `~/.config/sysprint/config.lua`
- **Windows:** `%APPDATA%\sysprint\config.lua` _(обычно `C:\Users\Имя\AppData\Roaming\sysprint\config.lua`)_

Запустите `sysprint --generate-config`, чтобы создать конфиг по умолчанию. Старый `config.toml` по-прежнему читается, если `config.lua` отсутствует.

При загрузке файл поддерживается в актуальном виде: поля, добавленные в новых версиях, получают значения по умолчанию, а ваши настройки сохраняются. Пользовательские комментарии при перезаписи могут потеряться.

### Пример `~/.config/sysprint/config.lua`

```lua
-- Конфигурация SysPrint
-- Если флаг CLI противоречит конфигу, `config_stronger = true` делает приоритетным конфиг.
-- Fast-mode отключает информацию о VRAM и температуре GPU.
-- `order` — список порядка блоков. Пустой список печатает в порядке по умолчанию.
-- Ключи можно писать как `snake_case`, так и `kebab-case`.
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
    arch = true,
    os_version = false,
    init = false,
    host = false,
    user = false,
    uptime = true,
    order_system = { "os-name", "kernel", "os-version", "init", "host", "user", "uptime" },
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
}

gpu = {
    enabled = true,
    header_color_gpu = "cyan",
    header_name_gpu = "--- GPU info ---",
    header_enabled_gpu = true,
    name = true,
    vram = true,
    temp = true,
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
    battery = true,
    battery_status = false,
    locale_time = false,
    order_other = { "de", "fetch-info", "wm", "terminal", "shell", "battery", "locale-time" },
}

disks = {
    enabled = true,
    header_color_disk = "cyan",
    header_name_disk = "--- Disks info ---",
    header_enabled_disk = true,
    list = true,
}
```
Пример конфигурации через Nix - [NixConfig](nix/example_configuration.nix)

## Возможности

- 🚀 Потрясающая производительность благодаря Rust
    
- 🎨 Красивые логотипы из ASCII-арта и цветной вывод в командной строке
    
- 💻 Отображение информации о процессоре (CPU), оперативной памяти (RAM), ОС и ядре с помощью крейта `sysinfo`
    
## Установка

### Linux

#### Вариант 1: Быстрая установка (предкомпилированный бинарный файл)

Загрузите последнюю версию бинарного файла со [страницы релизов](https://github.com/MBKCHEL/SysPrint/releases/latest) и установите в папку загрузок:

```Bash
chmod +x ~/Downloads/sysprint-linux
sudo mv ~/Downloads/sysprint-linux /usr/local/bin/sysprint
```

Для запуска:

```Bash
sysprint
```

_Или если у вас русская локаль (папка загрузок называется «Загрузки»):_

```Bash
chmod +x ~/Загрузки/sysprint-linux
sudo mv ~/Загрузки/sysprint-linux /usr/local/bin/sysprint
```

#### Вариант 2: Сборка из исходного кода

```Bash
git clone https://github.com/MBKCHEL/SysPrint.git
cd SysPrint
make install
```
Зависимости: cargo, gnumake. См. [Makefile](Makefile)

##### Nix / NixOS

Для Nix или NixOS вы можете установить программу следующим образом:

###### non-Flake

1. Установка в профиль
```Bash
nix-env -f . -i
```

2. Через NixOS конфигурацию
```nix
environment.systemPackages = [
  (pkgs.callPackage /path/to/SysPrint/nix/package.nix { })
];
```

3. Home-manager
```nix
{
  imports = [
      "${binutils.fetchTarball "https://github.com/MBKCHEL/SysPrint/archive/main.tar.gz"}/nix/hm-module.nix"
  ];
  programs.sysprint.enable = true;
}
```

###### Flake

1. Быстрый запуск

```Bash
nix run github:MBKCHEL/SysPrint
```

2. Через flake.nix

```Nix
inputs = {
  nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  sysprint = {
    url = github:MBKCHEL/SysPrint;
  };
};
```

#### Автозапуск при старте терминала (опционально)

```Bash
# Для Bash
echo "sysprint" >> ~/.bashrc

# Для Zsh
echo "sysprint" >> ~/.zshrc

# Для Fish
echo "sysprint" >> ~/.config/fish/config.fish
```

### FreeBSD / OpenBSD / NetBSD

Вариант 1: Быстрая установка (предкомпилированный бинарный файл)

Скачайте бинарный файл `sysprint-freebsd` со страницы релизов:

```Bash
chmod +x ~/Downloads/sysprint-freebsd
sudo mv ~/Downloads/sysprint-freebsd /usr/local/bin/sysprint
```

Для запуска:

```Bash
sysprint
```

### Windows

Скачайте файл `.exe` со страницы релизов и запустите его.

## Удаление

### Linux и BSD (FreeBSD, OpenBSD, NetBSD)

1. Удалите бинарный файл:
    ```Bash
    sudo rm /usr/local/bin/sysprint
    ```
    
    На NixOS (если вы ставили в профиль)
    ```Bash
    nix-env -e sysprint
    ```
    
2. Удалите автозапуск из терминала (если он был добавлен):
    ```Bash
    # Bash
    sed -i '/sysprint/d' ~/.bashrc
    
    # Zsh
    sed -i '/sysprint/d' ~/.zshrc
    
    # Fish
    fish -c "sed -i '/sysprint/d' ~/.config/fish/config.fish"
    ```
    

### Windows

1. Удалите скачанный файл `sysprint.exe`.
    
2. Если программа была добавлена в автозагрузку, нажмите **Win + R**, введите `shell:startup` и удалите ярлык `sysprint`.
