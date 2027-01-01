use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::fmt::Write;
use std::process::Command;

pub struct GpuData {
    name: String,
    vram: Option<String>,
    temp: Option<String>,
}

impl GpuData {
    fn new(name: String) -> Self {
        Self { name, vram: None, temp: None }
    }
}

fn memory_unit(opts: &DisplayOptions, buf: &mut String) -> Option<(f64, &'static str)> {
    match opts.unit_of_memory.as_str() {
        "GB" => Some((1000.0_f64.powi(3), "GB")),
        "GiB" => Some((1024.0_f64.powi(3), "GiB")),
        _ => {
            let _ = writeln!(buf, "Error unit");
            None
        }
    }
}

fn format_bytes_pair(used_bytes: f64, total_bytes: f64, divisor: f64, unit: &str) -> String {
    format!("{:.2} {unit} / {:.2} {unit}", used_bytes / divisor, total_bytes / divisor)
}

pub fn get_gpu_info(opts: &DisplayOptions, buf: &mut String, fast_mode: bool, c: &str) {
    vram_gpu(opts, buf, fast_mode, c);
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn vram_gpu(opts: &DisplayOptions, buf: &mut String, fast_mode: bool, c: &str) {
    if !opts.gpu.enabled {
        return;
    }

    if opts.gpu.header_enabled_gpu {
        let _ =
            writeln!(buf, "{}", parse_color(&opts.gpu.header_name_gpu, &opts.gpu.header_color_gpu));
    }

    let Some((divisor, unit)) = memory_unit(opts, buf) else {
        return;
    };

    #[cfg(target_os = "linux")]
    let data = get_linux_sysfs_gpu(opts, fast_mode, divisor, unit)
        .or_else(|| get_nvidia_fast_info(opts, fast_mode, divisor, unit))
        .or_else(|| get_nvidia_info(opts, fast_mode, divisor, unit));

    #[cfg(target_os = "macos")]
    let data = get_macos_gpu_info(opts);

    #[cfg(windows)]
    let data = get_nvidia_info(opts, fast_mode, divisor, unit)
        .or_else(|| get_windows_gpu_info(opts, fast_mode, divisor, unit));

    #[cfg(target_os = "freebsd")]
    let data = get_freebsd_gpu_info(opts);

    #[cfg(target_os = "openbsd")]
    let data = get_openbsd_gpu_info();

    #[cfg(target_os = "netbsd")]
    let data = get_netbsd_gpu_info(opts);

    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd"
    )))]
    let data: Option<GpuData> = None;

    let data = data.unwrap_or_else(|| GpuData::new(clean_gpu_name(&get_generic_gpu_name())));

    for item in &opts.gpu.order_gpu {
        match item.as_str() {
            "gpu-name" => {
                let _ = writeln!(
                    buf,
                    "{}{} {}",
                    parse_color(
                        opts.gpu.naming_gpu_opts.get("gpu_name").map_or("GPU", String::as_str),
                        c
                    ),
                    opts.gpu.custom_separator_gpu.get("gpu_name").map_or(":", String::as_str),
                    data.name
                );
            }
            "gpu-vram" => {
                if let Some(ref vram) = data.vram {
                    let _ = writeln!(
                        buf,
                        "{}{} {}",
                        parse_color(
                            opts.gpu.naming_gpu_opts.get("gpu_vram").map_or("VRAM", String::as_str),
                            c
                        ),
                        opts.gpu.custom_separator_gpu.get("gpu_vram").map_or(":", String::as_str),
                        vram
                    );
                }
            }
            "gpu-temp" => {
                if let Some(ref temp) = data.temp {
                    let _ = writeln!(
                        buf,
                        "{}{} {}",
                        parse_color(
                            opts.gpu
                                .naming_gpu_opts
                                .get("gpu_temp")
                                .map_or("GPU Temp", String::as_str),
                            c
                        ),
                        opts.gpu.custom_separator_gpu.get("gpu_temp").map_or(":", String::as_str),
                        temp
                    );
                }
            }
            _ => {}
        }
    }
}

fn clean_gpu_name(raw: &str) -> String {
    let mut name = raw.to_string();

    let prefixes = [
        "Advanced Micro Devices, Inc. [AMD/ATI]",
        "Advanced Micro Devices, Inc.",
        "Radeon Vega Mobile Series",
        "NVIDIA Corporation",
        "Intel Corporation",
    ];

    for prefix in prefixes {
        if name.starts_with(prefix) {
            name = name.replacen(prefix, "", 1).trim().to_string();
            break;
        }
    }

    if let Some(pos) = name.rfind("(rev ") {
        name = name[..pos].trim().to_string();
    }

    if let Some(pos) = name.rfind("[Radeon Vega") {
        name = name[..pos].trim().to_string();
    }

    if name.starts_with('[') && name.ends_with(']') {
        name = name[1..name.len() - 1].trim().to_string();
    }

    if name.is_empty() {
        "Unknown GPU".to_string()
    } else {
        name
    }
}

#[cfg(target_os = "linux")]
pub fn get_nvidia_fast_info(
    opts: &DisplayOptions,
    fast_mode: bool,
    divisor: f64,
    unit: &str,
) -> Option<GpuData> {
    use std::fs;
    use std::path::Path;

    let gpus_dir = Path::new("/proc/driver/nvidia/gpus");
    if !gpus_dir.exists() {
        return None;
    }

    let entries = fs::read_dir(gpus_dir).ok()?;
    let mut data = None;

    for entry in entries.flatten() {
        let info_path = entry.path().join("information");
        if let Ok(content) = fs::read_to_string(info_path) {
            for line in content.lines() {
                if line.starts_with("Model:") {
                    if let Some(pos) = line.find(':') {
                        let raw_name = line[pos + 1..].trim();
                        data = Some(GpuData::new(clean_gpu_name(raw_name)));
                        break;
                    }
                }
            }
        }
        if data.is_some() {
            break;
        }
    }

    let mut data = data?;

    if fast_mode || (!opts.gpu.vram && !opts.gpu.temp) {
        return Some(data);
    }

    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = text.lines().next() {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() == 3 {
                    let used_mb: f64 = parts[0].parse().unwrap_or(0.0);
                    let total_mb: f64 = parts[1].parse().unwrap_or(0.0);
                    if opts.gpu.vram {
                        let mb_divisor = divisor / 1000.0_f64.powi(2);
                        data.vram = Some(format_bytes_pair(used_mb, total_mb, mb_divisor, unit));
                    }
                    if opts.gpu.temp {
                        data.temp = Some(format!("{}°C", parts[2]));
                    }
                }
            }
        }
    }

    Some(data)
}

#[cfg(any(target_os = "linux", windows))]
fn get_nvidia_info(
    opts: &DisplayOptions,
    fast_mode: bool,
    divisor: f64,
    unit: &str,
) -> Option<GpuData> {
    let query_args = if fast_mode {
        vec!["--query-gpu=gpu_name", "--format=csv,noheader,nounits"]
    } else {
        vec![
            "--query-gpu=gpu_name,memory.total,memory.used,temperature.gpu",
            "--format=csv,noheader,nounits",
        ]
    };

    let output = Command::new("nvidia-smi").args(&query_args).output().ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.is_empty() {
        return None;
    }

    let parts: Vec<&str> = stdout.split(',').map(|s| s.trim()).collect();
    if parts.is_empty() {
        return None;
    }

    let mut data = GpuData::new(clean_gpu_name(parts[0]));

    if fast_mode {
        return Some(data);
    }

    if parts.len() >= 4 {
        let mem_total: f64 = parts[1].parse().unwrap_or(0.0);
        let mem_used: f64 = parts[2].parse().unwrap_or(0.0);

        if opts.gpu.vram {
            let mb_divisor = divisor / 1000.0_f64.powi(2);
            data.vram = Some(format_bytes_pair(mem_used, mem_total, mb_divisor, unit));
        }
        if opts.gpu.temp {
            data.temp = Some(format!("{}°C", parts[3]));
        }
    }

    Some(data)
}

#[cfg(target_os = "macos")]
fn get_macos_gpu_info(opts: &DisplayOptions) -> Option<GpuData> {
    let output = Command::new("system_profiler").arg("SPDisplaysDataType").output().ok()?;

    let text = String::from_utf8_lossy(&output.stdout);
    let mut gpu_name = String::new();
    let mut vram = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("Chipset Model:") {
            if let Some(pos) = trimmed.find(':') {
                gpu_name = trimmed[pos + 1..].trim().to_string();
            }
        } else if trimmed.starts_with("VRAM (Total):") || trimmed.starts_with("VRAM (Dynamic):") {
            if let Some(pos) = trimmed.find(':') {
                vram = trimmed[pos + 1..].trim().to_string();
            }
        }
    }

    if gpu_name.is_empty() {
        return None;
    }

    let mut data = GpuData::new(clean_gpu_name(&gpu_name));
    if opts.gpu.vram {
        data.vram = Some(vram);
    }

    Some(data)
}

#[cfg(target_os = "linux")]
fn vendor_fallback(vendor_id: u16) -> Option<&'static str> {
    match vendor_id {
        0x1002 => Some("AMD Graphics"),
        0x8086 => Some("Intel Graphics"),
        0x10de => Some("NVIDIA Graphics"),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn find_pci_ids() -> Option<String> {
    let mut dirs: Vec<String> = Vec::new();

    if let Ok(xdg) = std::env::var("XDG_DATA_DIRS") {
        dirs.extend(xdg.split(':').filter(|s| !s.is_empty()).map(String::from));
    }

    dirs.push("/usr/share".into());
    dirs.push("/usr/local/share".into());
    dirs.push("/run/current-system/sw/share".into());

    for dir in dirs {
        for sub in ["hwdata/pci.ids", "misc/pci.ids", "pci.ids"] {
            if let Ok(text) = std::fs::read_to_string(format!("{dir}/{sub}")) {
                return Some(text);
            }
        }
    }

    None
}

#[cfg(target_os = "linux")]
fn lookup_pci_name(vendor_id: u16, device_id: u16) -> Option<String> {
    let Some(text) = find_pci_ids() else {
        return vendor_fallback(vendor_id).map(String::from);
    };

    let mut vendor_name: Option<&str> = None;

    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if !line.starts_with('\t') {
            if vendor_name.is_some() {
                break;
            }
            if let Some((id, name)) = line.split_once("  ") {
                if u16::from_str_radix(id, 16) == Ok(vendor_id) {
                    vendor_name = Some(name.trim());
                }
            }
        } else if vendor_name.is_some() && !line.starts_with("\t\t") {
            if let Some((id, name)) = line.trim_start().split_once("  ") {
                if u16::from_str_radix(id, 16) == Ok(device_id) {
                    return Some(name.trim().to_string());
                }
            }
        }
    }

    vendor_name.map(|v| format!("{v} Graphics"))
}

#[cfg(target_os = "linux")]
fn get_linux_sysfs_gpu(
    opts: &DisplayOptions,
    fast_mode: bool,
    divisor: f64,
    unit: &str,
) -> Option<GpuData> {
    use std::fs;
    use std::path::Path;

    let drm_path = Path::new("/sys/class/drm");
    if !drm_path.exists() {
        return None;
    }

    let entries = fs::read_dir(drm_path).ok()?;

    for entry in entries.flatten() {
        let name_str = entry.file_name().to_string_lossy().into_owned();

        if !name_str.starts_with("card") || name_str.contains('-') {
            continue;
        }

        let device_path = entry.path().join("device");
        if !device_path.exists() {
            continue;
        }

        let vendor_hex = fs::read_to_string(device_path.join("vendor")).unwrap_or_default();
        let vendor_id =
            u16::from_str_radix(vendor_hex.trim().trim_start_matches("0x"), 16).unwrap_or(0);

        if vendor_id == 0x10de {
            continue;
        }

        let device_hex = fs::read_to_string(device_path.join("device")).unwrap_or_default();
        let device_id =
            u16::from_str_radix(device_hex.trim().trim_start_matches("0x"), 16).unwrap_or(0);

        let mut gpu_name = lookup_pci_name(vendor_id, device_id).unwrap_or_default();

        gpu_name = clean_gpu_name(&gpu_name);

        let mut data = GpuData::new(gpu_name);

        if fast_mode {
            return Some(data);
        }

        let vram_used_path = device_path.join("mem_info_vram_used");
        let vram_total_path = device_path.join("mem_info_vram_total");

        if opts.gpu.vram && vram_used_path.exists() && vram_total_path.exists() {
            let used_bytes: f64 = fs::read_to_string(vram_used_path)
                .unwrap_or_default()
                .trim()
                .parse()
                .unwrap_or(0.0);
            let total_bytes: f64 = fs::read_to_string(vram_total_path)
                .unwrap_or_default()
                .trim()
                .parse()
                .unwrap_or(0.0);

            if total_bytes > 0.0 {
                data.vram = Some(format_bytes_pair(used_bytes, total_bytes, divisor, unit));
            }
        }

        if opts.gpu.temp {
            let hwmon_dir = device_path.join("hwmon");
            if let Ok(hwmon_entries) = fs::read_dir(hwmon_dir) {
                for hwmon in hwmon_entries.flatten() {
                    let temp_path = hwmon.path().join("temp1_input");
                    if temp_path.exists() {
                        if let Ok(temp_raw) = fs::read_to_string(temp_path) {
                            if let Ok(temp_mc) = temp_raw.trim().parse::<f64>() {
                                data.temp = Some(format!("{:.0}°C", temp_mc / 1000.0));
                                break;
                            }
                        }
                    }
                }
            }
        }

        return Some(data);
    }

    None
}

#[cfg(windows)]
fn get_windows_gpu_info(
    opts: &DisplayOptions,
    fast_mode: bool,
    divisor: f64,
    unit: &str,
) -> Option<GpuData> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let video_key_path =
        r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfba-08002be10318}";

    let video_key = hklm.open_subkey(video_key_path).ok()?;

    for subkey_name in video_key.enum_keys().flatten() {
        if subkey_name.len() != 4 || !subkey_name.chars().all(|ch| ch.is_ascii_digit()) {
            continue;
        }

        if let Ok(gpu_sub_key) = video_key.open_subkey(&subkey_name) {
            if let Ok(driver_desc) = gpu_sub_key.get_value::<String, _>("DriverDesc") {
                let mut data = GpuData::new(clean_gpu_name(&driver_desc));

                if fast_mode {
                    return Some(data);
                }

                if opts.gpu.vram {
                    if let Ok(mem_bytes) =
                        gpu_sub_key.get_value::<u64, _>("HardwareInformation.MemorySize")
                    {
                        let val = mem_bytes as f64 / divisor;
                        if val > 0.0 {
                            data.vram = Some(format!("{:.2} {unit}", val));
                        }
                    } else if let Ok(mem_bytes) =
                        gpu_sub_key.get_value::<u32, _>("HardwareInformation.MemorySize")
                    {
                        let val = mem_bytes as f64 / divisor;
                        if val > 0.0 {
                            data.vram = Some(format!("{:.2} {unit}", val));
                        }
                    }
                }

                return Some(data);
            }
        }
    }

    None
}

#[cfg(target_os = "freebsd")]
fn get_freebsd_gpu_info(opts: &DisplayOptions) -> Option<GpuData> {
    let output = Command::new("sh")
        .arg("-c")
        .arg("pciconf -lv | grep -B 4 -i 'class=0x03'")
        .output()
        .ok()?;

    let text = String::from_utf8_lossy(&output.stdout);
    let mut name = String::new();

    for line in text.lines() {
        if line.trim().starts_with("device") {
            if let Some(pos) = line.find("='") {
                name = line[pos + 2..].trim_matches('\'').to_string();
                break;
            }
        }
    }

    if name.is_empty() {
        return None;
    }

    let mut data = GpuData::new(clean_gpu_name(&name));

    if opts.gpu.temp {
        if let Ok(sysctl_out) = Command::new("sysctl").arg("-n").arg("dev.amdtemp.0.core0").output()
        {
            let temp_str = String::from_utf8_lossy(&sysctl_out.stdout).trim().to_string();
            if !temp_str.is_empty() {
                data.temp = Some(temp_str);
            }
        }
    }

    Some(data)
}

#[cfg(target_os = "openbsd")]
fn get_openbsd_gpu_info() -> Option<GpuData> {
    let output = Command::new("sh").arg("-c").arg("pcidump -v | grep -i 'vga'").output().ok()?;

    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?;

    let name = if let Some(pos) = line.rfind(':') {
        line[pos + 1..].trim().to_string()
    } else {
        line.trim().to_string()
    };

    if name.is_empty() {
        return None;
    }

    Some(GpuData::new(clean_gpu_name(&name)))
}

#[cfg(target_os = "netbsd")]
fn get_netbsd_gpu_info(opts: &DisplayOptions) -> Option<GpuData> {
    let output =
        Command::new("sh").arg("-c").arg("pcictl pci0 list | grep -i 'display'").output().ok()?;

    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?;

    let pos = line.find(':')?;

    let name = line[pos + 1..].trim().to_string();
    if name.is_empty() {
        return None;
    }

    let mut data = GpuData::new(clean_gpu_name(&name));

    if opts.gpu.temp {
        if let Ok(env_out) = Command::new("envstat").args(["-s", "amdgpu:temperature"]).output() {
            let env_text = String::from_utf8_lossy(&env_out.stdout);
            if let Some(temp_line) = env_text.lines().find(|l| l.contains("degC")) {
                let parts: Vec<&str> = temp_line.split_whitespace().collect();
                if parts.len() >= 2 {
                    data.temp = Some(format!("{}°C", parts[1]));
                }
            }
        }
    }

    Some(data)
}

fn get_generic_gpu_name() -> String {
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("system_profiler").arg("SPDisplaysDataType").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("Chipset Model:") {
                    if let Some(pos) = trimmed.find(':') {
                        return trimmed[pos + 1..].trim().to_string();
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        use std::fs;
        use std::path::Path;

        let drm_path = Path::new("/sys/class/drm");
        if drm_path.exists() {
            if let Ok(entries) = fs::read_dir(drm_path) {
                for entry in entries.flatten() {
                    let name_str = entry.file_name().to_string_lossy().into_owned();
                    if name_str.starts_with("card") && !name_str.contains('-') {
                        let device_path = entry.path().join("device");
                        let vendor_hex =
                            fs::read_to_string(device_path.join("vendor")).unwrap_or_default();
                        let device_hex =
                            fs::read_to_string(device_path.join("device")).unwrap_or_default();

                        let vendor_id =
                            u16::from_str_radix(vendor_hex.trim().trim_start_matches("0x"), 16)
                                .unwrap_or(0);
                        let device_id =
                            u16::from_str_radix(device_hex.trim().trim_start_matches("0x"), 16)
                                .unwrap_or(0);

                        if let Some(name) = lookup_pci_name(vendor_id, device_id) {
                            return name;
                        }
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let path = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfba-08002be10318}";

        if let Ok(video_key) = hklm.open_subkey(path) {
            let subkey_names: Vec<String> = video_key.enum_keys().flatten().collect();
            for subkey_name in subkey_names {
                if subkey_name.len() == 4 && subkey_name.chars().all(|ch| ch.is_ascii_digit()) {
                    if let Ok(gpu_sub_key) = video_key.open_subkey(&subkey_name) {
                        if let Ok(driver_desc) = gpu_sub_key.get_value::<String, _>("DriverDesc") {
                            if !driver_desc.trim().is_empty() {
                                return driver_desc;
                            }
                        }
                    }
                }
            }
        }
    }

    "Unknown GPU".to_string()
}