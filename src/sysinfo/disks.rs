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
    for disk in &disks {
        let total_gb = disk.total_space() as f64 / 1000.0 / 1000.0 / 1000.0;
        let available_gb = disk.available_space() as f64 / 1000.0 / 1000.0 / 1000.0;
        let used_gb = total_gb - available_gb;

        let mount_point = disk.mount_point().to_string_lossy();
        let _ = writeln!(
            buf,
            "{}{} {:.2} GB / {:.2} GB ({})",
            parse_color(&mount_point, c),
            opts.disks.custom_separator_disk.get("disks").map_or(":", String::as_str),
            used_gb,
            total_gb,
            disk.file_system().to_string_lossy()
        );
    }
}
