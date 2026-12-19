use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::fmt::Write;
use sysinfo::{Components, System};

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

fn cpu_temperature(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let components = Components::new_with_refreshed_list().unwrap();
    let cpu_temp = components.iter().find_map(|comp| {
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
    });

    if let Some(temp) = cpu_temp {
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
