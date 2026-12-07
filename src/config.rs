//! Configuration file handling (`config.lua`; the legacy `config.toml` is still read).
use crate::luacfg::{self, Table};
use std::env;
use std::fs;
use std::path::PathBuf;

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
    pub compact_mode: bool,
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

impl Default for OrderConfig {
    fn default() -> Self {
        Self {
            order: vec![
                "system".to_string(),
                "cpu".to_string(),
                "gpu".to_string(),
                "memory".to_string(),
                "other".to_string(),
                "disks".to_string(),
            ],
        }
    }
}

macro_rules! field_type {
    (bool) => { bool };
    (str) => { String };
    (list) => { Vec<String> };
}

macro_rules! default_value {
    (bool, $value:tt) => { $value };
    (str, $value:tt) => { String::from($value) };
    (list, [$($item:expr),* $(,)?]) => { vec![$($item.to_string()),*] };
}

macro_rules! read_field {
    ($t:expr, bool, $key:ident, $default:expr) => {
        $t.get_bool(stringify!($key), $default)
    };
    ($t:expr, str, $key:ident, $default:expr) => {
        $t.get_str(stringify!($key), &$default)
    };
    ($t:expr, list, $key:ident, $default:expr) => {
        $t.get_strs(stringify!($key), $default)
    };
}

macro_rules! render_field {
    ($out:expr, $level:expr, bool, $key:ident, $value:expr) => {
        line_bool($out, $level, stringify!($key), $value)
    };
    ($out:expr, $level:expr, str, $key:ident, $value:expr) => {
        line_str($out, $level, stringify!($key), &$value)
    };
    ($out:expr, $level:expr, list, $key:ident, $value:expr) => {
        line_list($out, $level, stringify!($key), &$value)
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
            fn from_table(t: Option<&Table>) -> Self {
                let d = Self::default();
                let Some(t) = t else { return d };
                Self {
                    $( $field: read_field!(t, $kind, $field, d.$field), )*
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
        header_enabled_system: bool = true;
        os_name: bool = true;
        kernel: bool = true;
        arch: bool = true;
        os_version: bool = true;
        init: bool = true;
        host: bool = true;
        user: bool = true;
        uptime: bool = true;
        order_system: list = ["os-name", "kernel", "os-version", "init", "host", "user", "uptime"];
    }
}

section_config! {
    CpuConfig, cpu {
        enabled: bool = true;
        header_color_cpu: str = "cyan";
        header_enabled_cpu: bool = true;
        name: bool = true;
        ghz: bool = true;
        usage: bool = true;
        temp: bool = true;
        cores: bool = true;
        threads: bool = true;
        order_cpu: list = ["cpu-name", "cpu-ghz", "cpu-usage", "cpu-temp", "cpu-cores", "cpu-threads"];
    }
}

section_config! {
    GpuConfig, gpu {
        enabled: bool = true;
        header_color_gpu: str = "cyan";
        header_enabled_gpu: bool = true;
        name: bool = true;
        vram: bool = true;
        temp: bool = true;
    }
}

section_config! {
    MemoryConfig, memory {
        enabled: bool = true;
        header_color_memory: str = "cyan";
        header_enabled_memory: bool = true;
        ram: bool = true;
        ram_used: bool = true;
        ram_total: bool = true;
        swap_used: bool = true;
        swap_total: bool = true;
        swap: bool = true;
        order_memory: list = ["ram", "swap"];
    }
}

section_config! {
    OtherConfig, other {
        enabled: bool = true;
        header_color_other: str = "cyan";
        header_enabled_other: bool = true;
        de: bool = true;
        fetch_info: bool = true;
        wm: bool = true;
        terminal: bool = true;
        shell: bool = true;
        battery: bool = true;
        locale_time: bool = true;
        order_other: list = ["de", "fetch-info", "wm", "terminal", "shell", "battery", "locale-time"];
    }
}

section_config! {
    DisksConfig, disks {
        enabled: bool = true;
        header_color_disk: str = "cyan";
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
            compact_mode: false,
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
    fn from_table(t: &Table) -> Self {
        let d = Self::default();
        Self {
            logo: t.get_str("logo", &d.logo),
            logo_color: t.get_str("logo_color", &d.logo_color),
            custom_logo_path: t.get_str("custom_logo_path", &d.custom_logo_path),
            config_stronger: t.get_bool("config_stronger", d.config_stronger),
            fast_mode: t.get_bool("fast_mode", d.fast_mode),
            compact_mode: t.get_bool("compact_mode", d.compact_mode),
            show_sysprint_start_time: t
                .get_bool("show_sysprint_start_time", d.show_sysprint_start_time),
            order: OrderConfig::from_table(t),
            system: SystemConfig::from_table(t.get_table("system")),
            cpu: CpuConfig::from_table(t.get_table("cpu")),
            gpu: GpuConfig::from_table(t.get_table("gpu")),
            memory: MemoryConfig::from_table(t.get_table("memory")),
            other: OtherConfig::from_table(t.get_table("other")),
            disks: DisksConfig::from_table(t.get_table("disks")),
        }
    }
    fn render(&self) -> String {
        let mut out = String::with_capacity(2048);
        out.push_str(CONFIG_HEADER);

        line_str(&mut out, 0, "logo", &self.logo);
        line_str(&mut out, 0, "logo_color", &self.logo_color);
        line_str(&mut out, 0, "custom_logo_path", &self.custom_logo_path);
        line_bool(&mut out, 0, "config_stronger", self.config_stronger);
        line_bool(&mut out, 0, "fast_mode", self.fast_mode);
        line_bool(&mut out, 0, "compact_mode", self.compact_mode);
        line_bool(
            &mut out,
            0,
            "show_sysprint_start_time",
            self.show_sysprint_start_time,
        );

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
    fn from_table(t: &Table) -> Self {
        let d = Self::default();
        match t.get_table("order") {
            Some(section) => Self {
                order: section.get_strs("order", d.order),
            },
            None => Self {
                order: t.get_strs("order", d.order),
            },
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

fn end_line(out: &mut String, level: usize) {
    out.push_str(if level == 0 { "\n" } else { ",\n" });
}

fn config_base_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        // %APPDATA% -> C:\Users\<User>\AppData\Roaming
        env::var_os("APPDATA")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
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
        env::var_os("XDG_CONFIG_HOME")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                env::var_os("HOME")
                    .filter(|s| !s.is_empty())
                    .map(|h| PathBuf::from(h).join(".config"))
            })
    }
}

pub fn config_path() -> PathBuf {
    config_base_dir()
        .map(|dir| dir.join(CONFIG_DIR_NAME).join(FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(FILE_NAME))
}

fn legacy_config_path() -> PathBuf {
    config_base_dir()
        .map(|dir| dir.join(CONFIG_DIR_NAME).join(LEGACY_FILE_NAME))
        .unwrap_or_else(|| PathBuf::from(LEGACY_FILE_NAME))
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
        Ok(table) => {
            let cfg = Config::from_table(&table);
            if !is_legacy {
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
-- logo_color sets the color of the info labels (OS:, CPU name:, ...).
-- Logos that contain color flags keep their own colors, so changing logo_color will not repaint them.
-- Use the {d} flag in a logo file to make that part follow logo_color.
-- `snake_case` and `kebab-case` keys are both accepted; the legacy `config.toml` is still read.
-- The file is kept up to date on load: new fields are added automatically. Custom comments may be lost.

"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrips() {
        let rendered = Config::default().render();
        let table = luacfg::parse(&rendered).expect("default config must parse");
        assert_eq!(Config::from_table(&table), Config::default());
    }

    #[test]
    fn custom_values_survive_a_roundtrip() {
        let mut cfg = Config::default();
        cfg.logo = "tu\nx".into();
        cfg.logo_color = "purple".into();
        cfg.custom_logo_path = r#"C:\Users\me\my "logo".txt"#.into();
        cfg.system.enabled = false;
        cfg.cpu.order_cpu = vec!["cpu-temp".into(), "cpu-name".into()];
        cfg.other.shell = false;
        cfg.order.order = vec!["cpu".into(), "system".into()];

        let table = luacfg::parse(&cfg.render()).expect("rendered config must parse");
        assert_eq!(Config::from_table(&table), cfg);
    }

    #[test]
    fn lua_tables_and_semicolons() {
        let src = r#"
logo = "arch"; logo_color = 'green';
order = { "cpu", "system" }
system = { enabled = false; header_color_system = "red"; }
cpu = { enabled = true }
"#;
        let cfg = Config::from_table(&luacfg::parse(src).unwrap());
        assert_eq!(cfg.logo, "arch");
        assert_eq!(cfg.logo_color, "green");
        assert_eq!(cfg.order.order, ["cpu", "system"]);
        assert!(!cfg.system.enabled);
        assert_eq!(cfg.system.header_color_system, "red");
        assert!(cfg.cpu.enabled);
    }

    #[test]
    fn legacy_toml_syntax_is_accepted() {
        let src = r#"
# legacy config.toml
logo = 'tux'
logo-color = "purple"

[order]
order = [
    "system",
    "cpu",
]

[cpu]
enabled = false
header-color-cpu = "blue"
"#;
        let table = luacfg::parse(src).unwrap();
        let cfg = Config::from_table(&table);
        assert_eq!(cfg.logo, "tux");
        assert_eq!(cfg.logo_color, "purple");
        assert_eq!(cfg.order.order, ["system", "cpu"]);
        assert!(!cfg.cpu.enabled);
        assert_eq!(cfg.cpu.header_color_cpu, "blue");
        assert!(cfg.system.enabled);
    }
}
