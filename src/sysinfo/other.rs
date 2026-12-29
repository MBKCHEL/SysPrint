use crate::logos::parse_color;
use crate::sysinfo::combine::DisplayOptions;
use std::env;
use std::fmt::Write;
#[cfg(target_os = "linux")]
use std::fs;

use std::time::Instant;

pub fn other_info(opts: &DisplayOptions, buf: &mut String, c: &str, start_time: Instant) {
    if !opts.other.enabled {
        return;
    }

    if opts.other.header_enabled_other {
        let _ = writeln!(buf, "{}", parse_color(&opts.other.header_name_other, &opts.other.header_color_other));
    }

    for item in &opts.other.order_other {
        match item.as_str() {
            "de" => {
                if opts.other.de {
                    de_check(buf, c, opts);
                }
            }
            "fetch-info" => {
                if opts.other.fetch_info {
                    sysprint_info(buf, c, start_time, opts);
                }
            }
            "wm" => {
                if opts.other.wm {
                    wm_check(buf, c, opts);
                }
            }
            "terminal" => {
                if opts.other.terminal {
                    terminal_info(buf, c, opts);
                }
            }
            "shell" => {
                if opts.other.shell {
                    get_shell(buf, c, opts);
                }
            }

            "battery" => {
                if opts.other.battery {
                    battery_info(buf, c, opts);
                }
            }

            "local-time" => {
                if opts.other.local_time {
                    system_time(buf, c, opts);
                }
            }
            _ => {}
        }
    }
}

fn de_check(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let desktop = if cfg!(windows) {
        "Explorer".to_string()
    } else {
        env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "Unknown".to_string())
    };

    let _ = writeln!(buf, "{}{} {}", parse_color(opts.other.naming_other_opts.get("de").map_or("DE", String::as_str), c), opts.other.custom_separator_other
        .get("de").map_or(":", String::as_str),desktop);
}

fn wm_check(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let wm = if cfg!(target_os = "windows") {
        if env::var("GLAZEWM_VERSION").is_ok() {
            "GlazeWM".to_string()
        } else if env::var("KOMOREBI_CONFIG_HOME").is_ok() {
            "Komorebi".to_string()
        } else {
            "Explorer.exe".to_string()
        }
    } else if cfg!(target_os = "macos") {
        if env::var("YABAI_SOCKET").is_ok() {
            "Yabai".to_string()
        } else if env::var("AMETHYST_VERSION").is_ok() {
            "Amethyst".to_string()
        } else {
            "Quartz Compositor".to_string()
        }
    } else {
        if env::var("NIRI_SOCKET").is_ok() {
            "Niri".to_string()
        } else if env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
            "Hyprland".to_string()
        } else if env::var("MANGO_INSTANCE_SIGNATURE").is_ok() {
            "MangoWC".to_string()
        } else if env::var("UMBRIEL_SOCKET").is_ok() {
            "Umbriel".to_string()
        } else if env::var("SWAYSOCK").is_ok() {
            "Sway".to_string()
        } else if env::var("I3SOCK").is_ok() {
            "i3".to_string()
        } else if env::var("BSPWM_SOCKET").is_ok() {
            "bspwm".to_string()
        } else if env::var("HERBSTLUFTWM_SOCKET").is_ok() {
            "herbstluftwm".to_string()
        } else if let Ok(wm_env) = env::var("WINDOWMANAGER") {
            wm_env.split('/').last().unwrap_or(&wm_env).to_string()
        } else {
            let desktop = env::var("XDG_CURRENT_DESKTOP")
                .or_else(|_| env::var("DESKTOP_SESSION"))
                .unwrap_or_default()
                .to_lowercase();

            if desktop.contains("niri") {
                "niri".to_string()
            } else if desktop.contains("kde") || env::var("KDE_FULL_SESSION").is_ok() {
                "KWin".to_string()
            } else if desktop.contains("gnome") {
                "Mutter".to_string()
            } else if desktop.contains("xfce") {
                "Xfwm4".to_string()
            } else if desktop.contains("cinnamon") {
                "Muffin".to_string()
            } else if desktop.contains("mate") {
                "Marco".to_string()
            } else if !desktop.is_empty() {
                desktop
            } else {
                "Unknown".to_string()
            }
        }
    };

    let wm_display = if let Ok(session_type) = env::var("XDG_SESSION_TYPE") {
        let session_lower = session_type.to_lowercase();
        let protocol = match session_lower.as_str() {
            "wayland" => "Wayland",
            "x11" => "X11",
            "tty" => "TTY",
            other => other,
        };
        format!("{} ({})", wm, protocol)
    } else {
        wm
    };

    let _ = writeln!(buf, "{}{} {}", parse_color(opts.other.naming_other_opts.get("wm").map_or("WM", String::as_str), c), opts.other.custom_separator_other
        .get("wm").map_or(":", String::as_str),wm_display);
}

fn get_shell(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let shell_name = if let Ok(shell_path) = env::var("SHELL") {
        shell_path.split('/').last().unwrap_or("Unknown").to_string()
    } else {
        env::var("ComSpec")
            .map(|p| p.split('\\').last().unwrap_or("cmd.exe").to_string())
            .unwrap_or_else(|_| "Unknown".to_string())
    };

    let _ = writeln!(buf, "{}{} {}", parse_color(opts.other.naming_other_opts.get("shell").map_or("Shell", String::as_str), c), opts.other.custom_separator_other
        .get("shell").map_or(":", String::as_str),shell_name);
}

fn terminal_info(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let term = if cfg!(windows) {
        "cmd".to_string()
    } else {
        env::var("TERM_PROGRAM")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| env::var("TERM").unwrap_or_else(|_| "Unknown".to_string()))
    };

    let _ = writeln!(buf, "{}{} {}", parse_color(opts.other.naming_other_opts.get("terminal").map_or("Terminal", String::as_str), c), opts.other.custom_separator_other
        .get("terminal").map_or(":", String::as_str),term);
}

fn battery_info(buf: &mut String, c: &str, opts: &DisplayOptions) {
    #[allow(unused_mut)]
    let mut battery_str = String::new();

    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = fs::read_dir("/sys/class/power_supply") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("BAT") {
                    let path = entry.path();
                    let cap = fs::read_to_string(path.join("capacity")).unwrap_or_default();
                    let stat = if opts.other.battery_status {
                        fs::read_to_string(path.join("status")).unwrap_or_default()
                    } else {
                        String::new()
                    };

                    if !cap.trim().is_empty() {
                        let status_str = if stat.trim().is_empty() {
                            "".to_string()
                        } else {
                            format!(" [{}]", stat.trim())
                        };
                        battery_str = format!("{}%{}", cap.trim(), status_str);
                        break;
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemPowerStatus {
            ac_line_status: u8,
            battery_flag: u8,
            battery_life_percent: u8,
            system_status_flag: u8,
            battery_life_time: u32,
            battery_full_life_time: u32,
        }

        unsafe extern "system" {
            fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
        }

        let mut status = SystemPowerStatus {
            ac_line_status: 0,
            battery_flag: 0,
            battery_life_percent: 0,
            system_status_flag: 0,
            battery_life_time: 0,
            battery_full_life_time: 0,
        };

        unsafe {
            if GetSystemPowerStatus(&mut status) != 0 && status.battery_life_percent != 255 {
                battery_str = format!("{}%", status.battery_life_percent);
            }
        }
    }

    if !battery_str.is_empty() {
        let _ = writeln!(buf, "{}{} {}", parse_color(opts.other.naming_other_opts.get("battery").map_or("Battery", String::as_str), c), opts.other.custom_separator_other
            .get("battery").map_or(":", String::as_str),battery_str);
    }
}

#[cfg(unix)]
fn local_hm() -> (i32, i32) {
    use std::ffi::{c_char, c_long};
    use std::mem::MaybeUninit;
    #[repr(C)]
    struct Tm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
        tm_gmtoff: c_long,
        tm_zone: *const c_char,
    }

    unsafe extern "C" {
        fn time(t: *mut isize) -> isize;
        fn localtime_r(timep: *const isize, result: *mut Tm) -> *mut Tm;
    }

    unsafe {
        let now = time(std::ptr::null_mut());
        let mut tm = MaybeUninit::<Tm>::uninit();
        if !localtime_r(&now, tm.as_mut_ptr()).is_null() {
            let tm = tm.assume_init();
            (tm.tm_hour, tm.tm_min)
        } else {
            (0, 0)
        }
    }
}

#[cfg(windows)]
fn local_hm() -> (i32, i32) {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(lpSystemTime: *mut SystemTime);
    }

    let mut st = SystemTime::default();
    unsafe { GetLocalTime(&mut st) };
    (st.hour as i32, st.minute as i32)
}

fn system_time(buf: &mut String, c: &str, opts: &DisplayOptions) {
    let (hour, min) = local_hm();
    let _ = writeln!(buf, "{}{} {:02}:{:02}", parse_color(opts.other.naming_other_opts.get("local_time").map_or("Local Time", String::as_str), c), opts.other.custom_separator_other
        .get("local_time").map_or(":", String::as_str),hour, min);
}

fn sysprint_info(buf: &mut String, c: &str, start_time: Instant, opts: &DisplayOptions) {
    let time_str = if opts.show_sysprint_start_time {
        let ms = start_time.elapsed().as_secs_f64() * 1000.0;
        format!(" ({:.2} ms)", ms)
    } else {
        String::new()
    };

    let _ = writeln!(buf, "{}{} SysPrint{}", parse_color(opts.other.naming_other_opts.get("fetch_info").map_or("Fetch", String::as_str), c), opts.other.custom_separator_other
        .get("fetch_info").map_or(":", String::as_str), time_str);
}
