//! Configuration file handling (`config.lua`; the legacy `config.toml` is still read).
use crate::luacfg::{self, Table, Val};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::collections::HashMap;

const CONFIG_DIR_NAME: &str = "sysprint";
const FILE_NAME: &str = "config.lua";
const LEGACY_FILE_NAME: &str = "config.toml";

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub logo: String,
    pub logo_color: String,
    pub custom_logo_path: String,
    pub config_stronger: bool,
    pub fast_mode: bool,
    pub hide_logo: bool,
    pub logo_gap: usize,
    pub unit_of_memory: String,
    pub show_sysprint_start_time: bool,

    pub order: OrderConfig,
    pub system: SystemConfig,
    pub cpu: CpuConfig,
    pub gpu: GpuConfig,
    pub memory: MemoryConfig,
    pub other: OtherConfig,
    pub disks: DisksConfig,
}

// Order
#[derive(Debug, Clone, PartialEq)]
pub struct OrderConfig {
    pub order: Vec<String>,
}

fn default_order() -> Vec<String> {
    ["system", "cpu", "gpu", "memory", "other", "disks"]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

impl Default for OrderConfig {
    fn default() -> Self {
        Self { order: default_order() }
    }
}

macro_rules! field_type {
    (bool) => { bool };
    (str) => { String };
    (num) => { usize };
    (list) => { Vec<String> };
    (map) => { HashMap<String, String> };
}

macro_rules! default_value {
    (bool, $value:tt) => { $value };
    (str, $value:tt) => { String::from($value) };
    (num, $value:tt) => { $value };
    (list, [$($item:expr),* $(,)?]) => { vec![$($item.to_string()),*] };
    (map, { $($k:ident = $v:expr),* $(,)? }) => { HashMap::from([$((stringify!($k).to_string(), $v.to_string())),*]) }
}

macro_rules! read_field {
    ($t:expr, bool, $key:ident, $default:tt, $dirty:expr) => {
        $t.get_bool_tracked(stringify!($key), $default, $dirty)
    };
    ($t:expr, str, $key:ident, $default:tt, $dirty:expr) => {
        $t.take_str(stringify!($key)).unwrap_or_else(|| {
            *$dirty = true;
            String::from($default)
        })
    };
    ($t:expr, num, $key:ident, $default:tt, $dirty:expr) => {
        $t.take_usize(stringify!($key)).unwrap_or_else(|| {
            *$dirty = true;
            $default
        })
    };
    ($t:expr, list, $key:ident, [$($item:expr),* $(,)?], $dirty:expr) => {
        $t.take_strs(stringify!($key)).unwrap_or_else(|| {
            *$dirty = true;
            vec![$($item.to_string()),*]
        })
    };
    ($t:expr, map, $key:ident, { $($k:ident = $v:expr),* $(,)? }, $dirty:expr) => {
        $t.get_map_tracked(
            stringify!($key),
            HashMap::from([$((stringify!($k).to_string(), $v.to_string())),*]),
            $dirty,
        )
    };
}

macro_rules! render_field {
    ($out:expr, $level:expr, bool, $key:ident, $value:expr) => {
        line_bool($out, $level, stringify!($key), $value)
    };
    ($out:expr, $level:expr, str, $key:ident, $value:expr) => {
        line_str($out, $level, stringify!($key), &$value)
    };
    ($out:expr, $level:expr, num, $key:ident, $value:expr) => {
        line_num($out, $level, stringify!($key), $value)
    };
    ($out:expr, $level:expr, list, $key:ident, $value:expr) => {
        line_list($out, $level, stringify!($key), &$value)
    };
    ($out:expr, $level:expr, map, $key:ident, $value:expr) => {
        line_map($out, $level, stringify!($key), &$value)
    };
}

macro_rules! section_config {
    (
        $name:ident, $section:ident {
            $( $field:ident : $kind:ident = $default:tt ; )*
        }
    ) => {
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            $( pub $field: field_type!($kind), )*
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    $( $field: default_value!($kind, $default), )*
                }
            }
        }

        impl $name {
            fn from_table(t: Option<&mut Table>, needs_rewrite: &mut bool) -> Self {
                let Some(t) = t else {
                    *needs_rewrite = true;
                    return Self::default();
                };
                Self {
                    $( $field: read_field!(t, $kind, $field, $default, needs_rewrite), )*
                }
            }

            fn render(&self, out: &mut String) {
                out.push_str(concat!(stringify!($section), " = {\n"));
                $( render_field!(out, 1, $kind, $field, self.$field); )*
                out.push_str("}\n\n");
            }
        }
    };
}

section_config! {
    SystemConfig, system {
        enabled: bool = true;
        header_color_system: str = "cyan";
        header_name_system: str = "--- System info ---";
        header_enabled_system: bool = true;
        custom_separator_system: map = {
            os_name = ":",
            kernel = ":",
            os_version = ":",
            init = ":",
            host = ":",
            user = ":",
            uptime = ":"
        };
        os_name: bool = true;
        kernel: bool = true;
        arch: bool = true;
        os_version: bool = true;
        init: bool = true;
        host: bool = true;
        user: bool = true;
        uptime: bool = true;
        order_system: list = ["os-name", "kernel", "os-version", "init", "host", "user", "uptime"];
        naming_system_opts: map = {
            os_name = "OS",
            kernel = "Kernel",
            arch = "Architecture",
            os_version = "OS Version",
            init = "Init",
            host = "Host",
            user = "User",
            uptime = "Uptime"
        };
    }
}

section_config! {
    CpuConfig, cpu {
        enabled: bool = true;
        header_color_cpu: str = "cyan";
        header_name_cpu: str = "--- CPU info ---";
        header_enabled_cpu: bool = true;
        custom_separator_cpu: map = {
            cpu_name = ":",
            cpu_ghz = ":",
            cpu_usage = ":",
            cpu_temp = ":",
            cpu_cores = ":",
            cpu_threads = ":",
        };
        name: bool = true;
        ghz: bool = true;
        usage: bool = true;
        temp: bool = true;
        cores: bool = true;
        threads: bool = true;
        order_cpu: list = ["cpu-name", "cpu-ghz", "cpu-usage", "cpu-temp", "cpu-cores", "cpu-threads"];
        naming_cpu_opts: map = {
            cpu_name = "CPU name",
            cpu_ghz = "GHz",
            cpu_usage = "CPU Usage",
            cpu_temp = "CPU Temp",
            cpu_cores = "Cores",
            cpu_threads = "Threads",
        };
    }
}

section_config! {
    GpuConfig, gpu {
        enabled: bool = true;
        header_color_gpu: str = "cyan";
        header_name_gpu: str = "--- GPU info ---";
        header_enabled_gpu: bool = true;
        custom_separator_gpu: map = {
            gpu_name = ":",
            gpu_vram = ":",
            gpu_temp = ":",
        };
        name: bool = true;
        vram: bool = true;
        temp: bool = true;
        order_gpu: list = ["gpu-name", "gpu-vram", "gpu-temp"];
        naming_gpu_opts: map = {
            gpu_name = "GPU",
            gpu_vram = "VRAM",
            gpu_temp = "GPU Temp",
        };
    }
}

section_config! {
    MemoryConfig, memory {
        enabled: bool = true;
        header_color_memory: str = "cyan";
        header_name_memory: str = "--- Memory info ---";
        header_enabled_memory: bool = true;
        custom_separator_memory: map = {
            ram = ":",
            swap = ":"
        };
        ram: bool = true;
        ram_used: bool = true;
        ram_total: bool = true;
        swap_used: bool = true;
        swap_total: bool = true;
        swap: bool = true;
        order_memory: list = ["ram", "swap"];
        naming_memory_opts: map = {
            ram = "RAM",
            swap = "Swap",
        };
    }
}

section_config! {
    OtherConfig, other {
        enabled: bool = true;
        header_color_other: str = "cyan";
        header_name_other: str = "--- Other info ---";
        header_enabled_other: bool = true;
        custom_separator_other: map = {
            de = ":",
            fetch_info = ":",
            wm = ":",
            terminal = ":",
            shell = ":",
            battery = ":",
            local_time = ":"
        };
        de: bool = true;
        fetch_info: bool = true;
        wm: bool = true;
        terminal: bool = true;
        shell: bool = true;
        battery: bool = true;
        battery_status: bool = false;
        local_time: bool = true;
        order_other: list = ["de", "fetch-info", "wm", "terminal", "shell", "battery", "local-time"];
        naming_other_opts: map = {
            de = "DE",
            fetch_info = "Fetch",
            wm = "WM",
            terminal = "Terminal",
            shell = "Shell",
            battery = "Battery",
            local_time = "Local Time"
        };
    }
}

section_config! {
    DisksConfig, disks {
        enabled: bool = true;
        header_color_disk: str = "cyan";
        header_name_disk: str = "--- Disks info ---";
        custom_separator_disk: map = {
            disks = ":"
        };
        header_enabled_disk: bool = true;
        list: bool = true;
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            logo: String::from("default"),
            logo_color: String::from("default"),
            custom_logo_path: String::from("none"),
            config_stronger: false,
            fast_mode: false,
            hide_logo: false,
            logo_gap: 3,
            unit_of_memory: String::from("GiB"),
            show_sysprint_start_time: true,
            order: OrderConfig::default(),
            system: SystemConfig::default(),
            cpu: CpuConfig::default(),
            gpu: GpuConfig::default(),
            memory: MemoryConfig::default(),
            other: OtherConfig::default(),
            disks: DisksConfig::default(),
        }
    }
}

impl Config {
    fn from_table(t: &mut Table, needs_rewrite: &mut bool) -> Self {
        Self {
            logo: t.take_str("logo").unwrap_or_else(|| {
                *needs_rewrite = true;
                String::from("default")
            }),
            logo_color: t.take_str("logo_color").unwrap_or_else(|| {
                *needs_rewrite = true;
                String::from("default")
            }),
            custom_logo_path: t.take_str("custom_logo_path").unwrap_or_else(|| {
                *needs_rewrite = true;
                String::from("none")
            }),
            config_stronger: t.get_bool_tracked("config_stronger", false, needs_rewrite),
            fast_mode: t.get_bool_tracked("fast_mode", false, needs_rewrite),
            hide_logo: t.get_bool_tracked("hide_logo", false, needs_rewrite),
            logo_gap: t.take_usize("logo_gap").unwrap_or_else(|| {
                *needs_rewrite = true;
                3
            }),
            unit_of_memory: t.take_str("unit_of_memory").unwrap_or_else(|| {
                *needs_rewrite = true;
                String::from("GiB")
            }),
            show_sysprint_start_time: t.get_bool_tracked(
                "show_sysprint_start_time",
                true,
                needs_rewrite,
            ),
            order: OrderConfig::from_table(t, needs_rewrite),
            system: SystemConfig::from_table(t.get_table_mut("system"), needs_rewrite),
            cpu: CpuConfig::from_table(t.get_table_mut("cpu"), needs_rewrite),
            gpu: GpuConfig::from_table(t.get_table_mut("gpu"), needs_rewrite),
            memory: MemoryConfig::from_table(t.get_table_mut("memory"), needs_rewrite),
            other: OtherConfig::from_table(t.get_table_mut("other"), needs_rewrite),
            disks: DisksConfig::from_table(t.get_table_mut("disks"), needs_rewrite),
        }
    }
    fn render(&self) -> String {
        let mut out = String::with_capacity(8192);
        out.push_str(CONFIG_HEADER);

        line_str(&mut out, 0, "logo", &self.logo);
        line_str(&mut out, 0, "logo_color", &self.logo_color);
        line_str(&mut out, 0, "custom_logo_path", &self.custom_logo_path);
        line_bool(&mut out, 0, "config_stronger", self.config_stronger);
        line_bool(&mut out, 0, "fast_mode", self.fast_mode);
        line_bool(&mut out, 0, "hide_logo", self.hide_logo);
        line_num(&mut out, 0, "logo_gap", self.logo_gap);
        line_str(&mut out, 0, "unit_of_memory", &self.unit_of_memory);
        line_bool(&mut out, 0, "show_sysprint_start_time", self.show_sysprint_start_time);

        out.push('\n');
        line_list(&mut out, 0, "order", &self.order.order);
        out.push('\n');

        self.system.render(&mut out);
        self.cpu.render(&mut out);
        self.gpu.render(&mut out);
        self.memory.render(&mut out);
        self.other.render(&mut out);
        self.disks.render(&mut out);
        let _ = out.pop();

        out
    }
}

impl OrderConfig {
    fn from_table(t: &mut Table, needs_rewrite: &mut bool) -> Self {
        if matches!(t.get("order"), Some(Val::Tab(_))) {
            if let Some(section) = t.get_table_mut("order") {
                return Self {
                    order: section.take_strs("order").unwrap_or_else(|| {
                        *needs_rewrite = true;
                        default_order()
                    }),
                };
            }
        }
        Self {
            order: t.take_strs("order").unwrap_or_else(|| {
                *needs_rewrite = true;
                default_order()
            }),
        }
    }
}

fn indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("    ");
    }
}

fn quoted(out: &mut String, value: &str) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn line_str(out: &mut String, level: usize, key: &str, value: &str) {
    indent(out, level);
    out.push_str(key);
    out.push_str(" = ");
    quoted(out, value);
    end_line(out, level);
}

fn line_num(out: &mut String, level: usize, key: &str, value: usize) {
    indent(out, level);
    let _ = write!(out, "{key} = {value}");
    end_line(out, level);
}

fn line_bool(out: &mut String, level: usize, key: &str, value: bool) {
    indent(out, level);
    out.push_str(key);
    out.push_str(if value { " = true" } else { " = false" });
    end_line(out, level);
}

fn line_list(out: &mut String, level: usize, key: &str, items: &[String]) {
    indent(out, level);
    out.push_str(key);
    out.push_str(" = {");
    for (i, item) in items.iter().enumerate() {
        out.push_str(if i == 0 { " " } else { ", " });
        quoted(out, item);
    }
    out.push_str(if items.is_empty() { "}" } else { " }" });
    end_line(out, level);
}

fn line_map(out: &mut String, level: usize, key: &str, items: &HashMap<String, String>) {
    indent(out, level);
    out.push_str(key);
    out.push_str(" = {\n");
    let mut last: Option<&str> = None;
    loop {
        let next = items
            .iter()
            .filter(|(k, _)| match last {
                Some(prev) => k.as_str() > prev,
                None => true,
            })
            .min_by_key(|(k, _)| k.as_str());
        let Some((k, value)) = next else { break };
        line_str(out, level + 1, k, value);
        last = Some(k);
    }
    indent(out, level);
    out.push('}');
    end_line(out, level);
}

fn end_line(out: &mut String, level: usize) {
    out.push_str(if level == 0 { "\n" } else { ",\n" });
}

fn config_base_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // %APPDATA% -> C:\Users\<User>\AppData\Roaming
        env::var_os("APPDATA").filter(|s| !s.is_empty()).map(PathBuf::from)
    }
    #[cfg(target_os = "macos")]
    {
        // ~/Library/Application Support
        env::var_os("HOME")
            .filter(|s| !s.is_empty())
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        // Linux, BSD tree
        env::var_os("XDG_CONFIG_HOME").filter(|s| !s.is_empty()).map(PathBuf::from).or_else(|| {
            env::var_os("HOME").filter(|s| !s.is_empty()).map(|h| PathBuf::from(h).join(".config"))
        })
    }
}

fn config_file_path(file_name: &str) -> PathBuf {
    match config_base_dir() {
        Some(mut dir) => {
            dir.push(CONFIG_DIR_NAME);
            dir.push(file_name);
            dir
        }
        None => PathBuf::from(file_name),
    }
}

pub fn config_path() -> PathBuf {
    config_file_path(FILE_NAME)
}

fn legacy_config_path() -> PathBuf {
    config_file_path(LEGACY_FILE_NAME)
}

pub fn load() -> Result<Option<Config>, String> {
    let path = config_path();
    let (contents, path, is_legacy) = match fs::read_to_string(&path) {
        Ok(contents) => (contents, path, false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Backward compatibility: keep reading the legacy `config.toml`.
            let legacy = legacy_config_path();
            match fs::read_to_string(&legacy) {
                Ok(contents) => (contents, legacy, true),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let _ = generate();
                    return Ok(Some(Config::default()));
                }
                Err(e) => return Err(format!("failed to read {}: {e}", legacy.display())),
            }
        }
        Err(e) => return Err(format!("failed to read {}: {e}", path.display())),
    };

    match luacfg::parse(&contents) {
        Ok(mut table) => {
            let mut needs_rewrite = false;
            let cfg = Config::from_table(&mut table, &mut needs_rewrite);
            if !is_legacy && needs_rewrite {
                let rendered = cfg.render();
                if rendered != contents {
                    let _ = fs::write(&path, rendered);
                }
            }
            Ok(Some(cfg))
        }
        Err(e) => Err(format!("cannot parse {}: {e}", path.display())),
    }
}

pub fn generate() -> Result<PathBuf, String> {
    let path = config_path();
    let legacy = legacy_config_path();

    if path.exists() {
        return Err(format!(
            "config file {} already exists, refusing to overwrite",
            path.display()
        ));
    }
    if legacy.exists() {
        return Err(format!(
            "legacy config file {} already exists, refusing to create {}; rename it to config.lua to keep using it",
            legacy.display(),
            path.display()
        ));
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
    }

    fs::write(&path, Config::default().render())
        .map_err(|e| format!("failed to write {}: {e}", path.display()))?;
    Ok(path)
}

const CONFIG_HEADER: &str = r#"-- SysPrint configuration
-- When a CLI flag contradicts the config, `config_stronger = true` makes the config win.
-- Fast-mode disables GPU Vram and Temp info.
-- `order` is a list with the block order; an empty list falls back to the default.
-- `logo_gap` sets the number of spaces between the ASCII logo and the info.
-- logo_color sets the color of the info labels (OS:, CPU name:, ...).
-- Logos that contain color flags keep their own colors, so changing logo_color will not repaint them.
-- Use the {d} flag in a logo file to make that part follow logo_color.
-- `snake_case` and `kebab-case` keys are both accepted; the legacy `config.toml` is still read.
-- The file is kept up to date on load: new fields are added automatically. Custom comments may be lost.

"#;
