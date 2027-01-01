use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::fmt::Write;
use sysinfo::Disks;

// --- DISKS INFO ---
pub fn disk_info(opts: &DisplayOptions, buf: &mut String, c: &str) {
    if !opts.disks.enabled {
        return;
    }

    if opts.disks.header_enabled_disk {
        let _ = writeln!(
            buf,
            "{}",
            parse_color(&opts.disks.header_name_disk, &opts.disks.header_color_disk)
        );
    }

    let disks = Disks::new_with_refreshed_list().unwrap();
    let (divisor, unit) = match opts.unit_of_memory.as_str() {
        "GB" => (1000.0_f64.powi(3), "GB"),
        "GiB" => (1024.0_f64.powi(3), "GiB"),
        _ => {
            let _ = writeln!(buf, "Error unit");
            return;
        }
    };
    for disk in &disks {
        let total = disk.total_space() as f64 / divisor;
        let available = disk.available_space() as f64 / divisor;
        let used = total - available;

        let mount_point = disk.mount_point().to_string_lossy();
        let separator = opts
            .disks
            .custom_separator_disk
            .get("disks")
            .map_or(":", String::as_str);

        let _ = writeln!(
            buf,
            "{}{} {:.2} {unit} / {:.2} {unit} ({})",
            parse_color(&mount_point, c),
            separator,
            used,
            total,
            disk.file_system().to_string_lossy()
        );
    }
}
