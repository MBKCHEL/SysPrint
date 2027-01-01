use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::fmt::Write;
use sysinfo::System;

pub fn memory_info(opts: &DisplayOptions, buf: &mut String, sys: &System, c: &str) {
    if !opts.memory.enabled {
        return;
    }

    if opts.memory.header_enabled_memory {
        let _ = writeln!(
            buf,
            "{}",
            parse_color(&opts.memory.header_name_memory, &opts.memory.header_color_memory)
        );
    }

    for item in &opts.memory.order_memory {
        match item.as_str() {
            "ram" => {
                if opts.memory.ram {
                    ram_info(opts, sys, buf, c);
                }
            }
            "swap" => {
                if opts.memory.swap {
                    swap_info(opts, sys, buf, c);
                }
            }

            _ => {}
        }
    }
}

pub fn ram_info(opts: &DisplayOptions, sys: &System, buf: &mut String, c: &str) {
    let (divisor, unit) = match opts.unit_of_memory.as_str() {
        "GB" => (1000.0_f64.powi(3), "GB"),
        "GiB" => (1024.0_f64.powi(3), "GiB"),
        _ => {
            let _ = writeln!(buf, "Error unit");
            return;
        }
    };

    let total_ram = sys.total_memory() as f64 / divisor;
    let used_ram = sys.used_memory() as f64 / divisor;

    let (label, val_str) = match (opts.memory.ram_used, opts.memory.ram_total) {
        (true, true) => ("RAM", format!("{:.2} {unit} / {:.2} {unit}", used_ram, total_ram)),
        (true, false) => ("Used RAM", format!("{:.2} {unit}", used_ram)),
        (false, true) => ("Total RAM", format!("{:.2} {unit}", total_ram)),
        (false, false) => return,
    };

    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(opts.memory.naming_memory_opts.get("ram").map_or(label, String::as_str), c),
        opts.memory.custom_separator_memory.get("ram").map_or(":", String::as_str),
        val_str
    );
}

pub fn swap_info(opts: &DisplayOptions, sys: &System, buf: &mut String, c: &str) {
    let (divisor, unit) = match opts.unit_of_memory.as_str() {
        "GB" => (1000.0_f64.powi(3), "GB"),
        "GiB" => (1024.0_f64.powi(3), "GiB"),
        _ => {
            let _ = writeln!(buf, "Error unit");
            return;
        }
    };

    let total_swap = sys.total_swap() as f64 / divisor;
    let used_swap = sys.used_swap() as f64 / divisor;

    if total_swap <= 0.001 {
        return;
    }

    let (label, val_str) = match (opts.memory.swap_used, opts.memory.swap_total) {
        (true, true) => ("Swap", format!("{:.2} {unit} / {:.2} {unit}", used_swap, total_swap)),
        (true, false) => ("Used Swap", format!("{:.2} {unit}", used_swap)),
        (false, true) => ("Total Swap", format!("{:.2} {unit}", total_swap)),
        (false, false) => return,
    };

    let _ = writeln!(
        buf,
        "{}{} {}",
        parse_color(opts.memory.naming_memory_opts.get("swap").map_or(label, String::as_str), c),
        opts.memory.custom_separator_memory.get("swap").map_or(":", String::as_str),
        val_str
    );
}
