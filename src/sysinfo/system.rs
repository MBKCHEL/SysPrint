use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use sysinfo::System;

// Uptime functions
fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else if hours > 0 {
        format!("{}h {}m", hours, minutes)
    } else {
        format!("{}m", minutes)
    }
}

// --- SYSTEM INFO ---
pub fn system_info(opts: &DisplayOptions, buf: &mut String, c: &str) {
    if !opts.system.enabled {
        return;
    }

    if opts.system.header_enabled_system {
        let _ = writeln!(buf, "{}", parse_color(&opts.system.header_name_system, &opts.system.header_color_system));
    }

    for item in &opts.system.order_system {
        match item.as_str() {
            "os-name" => {
                if opts.system.os_name {
                    os_name(buf, c, opts);
                }
            }
            "os-version" => {
                if opts.system.os_version {
                    os_version(buf, c, opts);
                }
            }
            "kernel" => {
                if opts.system.kernel {
                    check_kernel_and_arch(buf, c, opts);
                }
            }
            "init" => {
                if opts.system.init {
                    init_info(buf, c, opts);
                }
            }
            "host" => {
                if opts.system.host {
                    host(buf, c, opts);
                }
            }
            "user" => {
                if opts.system.user {
                    user_info(buf, c, opts);
                }
            }
            "uptime" => {
                if opts.system.uptime {
                    uptime(buf, c, opts);
                }
            }
            _ => {}
        }
    }

    if !opts.system.kernel && opts.system.arch {
        let _ = writeln!(buf, "{}{} {}", parse_color(opts.system.naming_system_opts.get("arch").map_or("Architecture", String::as_str), c),  opts.system.custom_separator_system
            .get("os_name").map_or(":", String::as_str),env::consts::ARCH);
    }
}

// OS_name
fn os_name(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let os_name = System::name().unwrap_or_default();
    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(
            opts.system.naming_system_opts.get("os_name").map_or("OS", String::as_str),
            c
        ),
        opts.system.custom_separator_system
            .get("os_name").map_or(":", String::as_str), os_name);
}

// OS_version
fn os_version(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(opts.system.naming_system_opts.get("os_version").map_or("OS Version", String::as_str), c), opts.system.custom_separator_system
            .get("os_version").map_or(":", String::as_str),
        System::os_version().unwrap_or_default()
    );
}

// Host name
fn host(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let _ = writeln!(buf, "{}{} {}",  parse_color(opts.system.naming_system_opts.get("host").map_or("Host", String::as_str), c), opts.system.custom_separator_system
            .get("host").map_or(":", String::as_str),System::host_name().unwrap_or_default());
}

fn check_kernel_and_arch(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let kernel = System::kernel_version().unwrap_or_else(|_| "Unknown".to_string());
    if !opts.system.arch {
        let _ = writeln!(buf, "{}{} {}", parse_color(opts.system.naming_system_opts.get("kernel").map_or("Kernel", String::as_str), c), opts.system.custom_separator_system
            .get("kernel").map_or(":", String::as_str), kernel);
        return;
    }
    let arch = env::consts::ARCH;
    let format_kernel = format!("{} ({})", kernel, arch);
    let _ = writeln!(buf, "{}{} {}", parse_color(opts.system.naming_system_opts.get("kernel").map_or("Kernel", String::as_str), c), opts.system.custom_separator_system
        .get("kernel").map_or(":", String::as_str), format_kernel);
}

pub fn get_init_system() -> String {
    if let Ok(comm) = fs::read_to_string("/proc/1/comm") {
        let name = comm.trim();
        return match name {
            "systemd" => "systemd".to_string(),
            "init" | "sysvinit" => {
                if Path::new("/run/openrc").exists() || Path::new("/etc/openrc").exists() {
                    "OpenRC".to_string()
                } else if Path::new("/etc/runit").exists() || Path::new("/run/runit").exists() {
                    "runit".to_string()
                } else {
                    "SysVinit".to_string()
                }
            }
            "runit" | "runit-init" => "runit".to_string(),
            "dinit" => "dinit".to_string(),
            "s6-svscan" => "s6".to_string(),
            _ => name.to_string(),
        };
    }

    if Path::new("/run/systemd/system").exists() {
        "systemd".to_string()
    } else if Path::new("/run/openrc").exists() || Path::new("/etc/openrc").exists() {
        "OpenRC".to_string()
    } else if Path::new("/etc/runit").exists() || Path::new("/run/runit").exists() {
        "runit".to_string()
    } else if Path::new("/sbin/dinit").exists() {
        "dinit".to_string()
    } else if cfg!(target_os = "freebsd")
        || cfg!(target_os = "openbsd")
        || cfg!(target_os = "netbsd")
    {
        "BSD init".to_string()
    } else if cfg!(target_os = "macos") {
        "launchd".to_string()
    } else if cfg!(windows) {
        "SMSS".to_string()
    } else {
        "Unknown".to_string()
    }
}

pub fn init_info(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let init = get_init_system();
    let _ = writeln!(buf, "{}{} {}", parse_color(opts.system.naming_system_opts.get("init").map_or("Init", String::as_str), c), opts.system.custom_separator_system
        .get("init").map_or(":", String::as_str),init);
}

pub fn user_info(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let username = env::var("USER")
        .or_else(|_| env::var("USERNAME"))
        .unwrap_or_else(|_| "unknown".to_string());

    let _ = writeln!(buf, "{}{} {}", parse_color(opts.system.naming_system_opts.get("user").map_or("User", String::as_str), c), opts.system.custom_separator_system
        .get("kernel").map_or(":", String::as_str), username);
}

pub fn uptime(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let uptime_str = format_uptime(System::uptime().expect("Error getting uptime"));
    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(
            opts.system.naming_system_opts.get("uptime").map_or("Uptime", String::as_str),
            c
        ),
        opts.system.custom_separator_system
            .get("uptime")
            .or_else(|| opts.system.custom_separator_system.get("global_system"))
            .map_or(":", String::as_str),
        uptime_str
    );
}
