use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::fmt::Write;
#[cfg(not(target_os = "linux"))]
use sysinfo::Components;
use sysinfo::System;

pub fn cpu_info(opts: &DisplayOptions, buf: &mut String, sys: &System, c: &str) {
    if !opts.cpu.enabled {
        return;
    }

    if opts.cpu.header_enabled_cpu {
        let _ = writeln!(buf, "{}", parse_color(&opts.cpu.header_name_cpu, &opts.cpu.header_color_cpu));
    }

    for item in &opts.cpu.order_cpu {
        match item.as_str() {
            "cpu-name" => {
                if opts.cpu.name {
                    cpu_name(buf, sys, c, opts);
                }
            }
            "cpu-ghz" => {
                if opts.cpu.ghz {
                    ghz_cpu(buf, sys, c, opts);
                }
            }
            "cpu-usage" => {
                if opts.cpu.usage {
                    cpu_usage(buf, sys, c, opts);
                }
            }
            "cpu-temp" => {
                if opts.cpu.temp {
                    cpu_temperature(buf, c, opts);
                }
            }
            "cpu-cores" => {
                if opts.cpu.cores {
                    cpu_cores(buf, c, opts);
                }
            }
            "cpu-threads" => {
                if opts.cpu.threads {
                    cpu_threads(buf, sys, c, opts);
                }
            }
            _ => {}
        }
    }
}

fn cpu_name(buf: &mut String, sys: &System, c: &str, opts: &DisplayOptions) {
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        let cpu_name = cpu.brand().trim();
        let _ = writeln!(buf, "{}{} {}", parse_color(opts.cpu.naming_cpu_opts.get("cpu_name").map_or("CPU name", String::as_str), c), opts.cpu.custom_separator_cpu
            .get("cpu_name").map_or(":", String::as_str),cpu_name);

    } else {
        let _ = writeln!(buf, "CPU: Unknown");
    }
}

fn ghz_cpu(buf: &mut String, sys: &System, c: &str, opts: &DisplayOptions) {
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        let freq_ghz = cpu.frequency() as f64 / 1000.0;
        let _ = writeln!(buf, "{}{} {:.2}", parse_color(opts.cpu.naming_cpu_opts.get("cpu_ghz").map_or("CPU name", String::as_str), c), opts.cpu.custom_separator_cpu
            .get("cpu_ghz").map_or(":", String::as_str),freq_ghz);
    }
}

fn cpu_usage(buf: &mut String, sys: &System, c: &str, opts: &DisplayOptions) {
    let usage = sys.global_cpu_usage();
    if cfg!(target_os = "windows") {
        let _ = writeln!(buf, "{}{} N/A", parse_color("CPU Usage", c), opts.cpu.custom_separator_cpu
            .get("cpu_usage").map_or(":", String::as_str));
    } else {
        let _ = writeln!(buf, "{}{} {:.1}%", parse_color(opts.cpu.naming_cpu_opts.get("cpu_usage").map_or("CPU Usage", String::as_str), c), opts.cpu.custom_separator_cpu
            .get("cpu_usage").map_or(":", String::as_str),usage);
    }
}

#[cfg(target_os = "linux")]
fn read_hwmon_temp(dir: &std::path::Path) -> Option<f32> {
    let mut inputs: Vec<_> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("temp") && name.ends_with("_input"))
        })
        .collect();
    inputs.sort();

    for input in inputs {
        let Ok(raw) = std::fs::read_to_string(input) else {
            continue;
        };
        if let Ok(millidegrees) = raw.trim().parse::<f64>() {
            return Some((millidegrees / 1000.0) as f32);
        }
    }

    None
}

#[cfg(target_os = "linux")]
fn linux_cpu_temperature() -> Option<f32> {
    const PREFERRED: &[&str] = &[
        "k10temp",
        "zenpower",
        "k8temp",
        "coretemp",
        "cpu_thermal",
        "soc_thermal",
    ];

    let entries = std::fs::read_dir("/sys/class/hwmon").ok()?;
    let mut candidates: Vec<(usize, std::path::PathBuf)> = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(raw_name) = std::fs::read_to_string(path.join("name")) else {
            continue;
        };
        let name = raw_name.trim().to_lowercase();
        let priority = if let Some(pos) = PREFERRED.iter().position(|known| name == *known) {
            pos
        } else if name.contains("cpu")
            || name.contains("package")
            || name.contains("k10")
            || name.contains("k8")
            || name.contains("zen")
        {
            PREFERRED.len()
        } else {
            continue;
        };
        candidates.push((priority, path));
    }

    candidates.sort_by_key(|(priority, _)| *priority);
    for (_, path) in candidates {
        if let Some(temp) = read_hwmon_temp(&path) {
            return Some(temp);
        }
    }

    None
}

#[cfg(not(target_os = "linux"))]
fn cpu_temperature_value() -> Option<f32> {
    let components = Components::new_with_refreshed_list().ok()?;
    components.iter().find_map(|comp| {
        let label = comp.label().to_lowercase();
        if label.contains("cpu")
            || label.contains("core")
            || label.contains("package")
            || label.contains("k10temp")
            || label.contains("zenpower")
        {
            comp.temperature()
        } else {
            None
        }
    })
}

#[cfg(target_os = "linux")]
fn cpu_temperature_value() -> Option<f32> {
    linux_cpu_temperature()
}

fn cpu_temperature(buf: &mut String, c: &str, opts: &DisplayOptions) {
    if let Some(temp) = cpu_temperature_value() {
        let _ = writeln!(buf, "{}{} {:.1}°C", parse_color(opts.cpu.naming_cpu_opts.get("cpu_temp").map_or("CPU Temp", String::as_str), c), opts.cpu.custom_separator_cpu
            .get("cpu_temp").map_or(":", String::as_str),temp);
    }
}

fn cpu_threads(buf: &mut String, sys: &System, c: &str, opts: &DisplayOptions) {
    let cpus = sys.cpus();
    let _ = writeln!(buf, "{}{} {}", parse_color(opts.cpu.naming_cpu_opts.get("cpu_threads").map_or("Threads", String::as_str), c), opts.cpu.custom_separator_cpu
        .get("cpu_threads").map_or(":", String::as_str),cpus.len());
}

fn cpu_cores(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let cpu_cores = System::physical_core_count().unwrap_or(0);
    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(opts.cpu.naming_cpu_opts.get("cpu_cores").map_or("Cores", String::as_str), c), opts.cpu.custom_separator_cpu
            .get("cpu_cores").map_or(":", String::as_str),cpu_cores);
}
