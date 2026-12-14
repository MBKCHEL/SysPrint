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
                    cpu_name(buf, sys, c);
                }
            }
            "cpu-ghz" => {
                if opts.cpu.ghz {
                    ggz_cpu(buf, sys, c);
                }
            }
            "cpu-usage" => {
                if opts.cpu.usage {
                    cpu_usage(buf, sys, c);
                }
            }
            "cpu-temp" => {
                if opts.cpu.temp {
                    cpu_temperature(buf, c);
                }
            }
            "cpu-cores" => {
                if opts.cpu.cores {
                    cpu_cores(buf, c);
                }
            }
            "cpu-threads" => {
                if opts.cpu.threads {
                    cpu_threads(buf, sys, c);
                }
            }
            _ => {}
        }
    }
}

fn cpu_name(buf: &mut String, sys: &System, c: &str) {
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        let _ = writeln!(buf, "{}: {}", parse_color("CPU name", c), cpu.brand().trim());
    } else {
        let _ = writeln!(buf, "CPU: Unknown");
    }
}

fn ggz_cpu(buf: &mut String, sys: &System, c: &str) {
    let cpus = sys.cpus();
    if let Some(cpu) = cpus.first() {
        let freq_ghz = cpu.frequency() as f64 / 1000.0;
        let _ = writeln!(buf, "{}: {:.2} GHz", parse_color("GHz", c), freq_ghz);
    }
}

fn cpu_usage(buf: &mut String, sys: &System, c: &str) {
    let usage = sys.global_cpu_usage();
    if usage > 99.9 && cfg!(target_os = "windows") {
        let _ = writeln!(buf, "{}: N/A", parse_color("CPU Usage", c));
    } else {
        let _ = writeln!(buf, "{}: {:.1}%", parse_color("CPU Usage", c), usage);
    }
}

fn cpu_temperature(buf: &mut String, c: &str) {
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
        let _ = writeln!(buf, "{}: {:.1}°C", parse_color("CPU Temp", c), temp);
    }
}

fn cpu_threads(buf: &mut String, sys: &System, c: &str) {
    let cpus = sys.cpus();
    let _ = writeln!(buf, "{}: {}", parse_color("Threads", c), cpus.len());
}

fn cpu_cores(buf: &mut String, c: &str) {
    let _ = writeln!(
        buf,
        "{}: {}",
        parse_color("Cores", c),
        System::physical_core_count().unwrap_or(0)
    );
}
