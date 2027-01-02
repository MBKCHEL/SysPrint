mod allocator;
mod config;
mod logos;
mod luacfg;
mod parser;
mod print;
mod sysinfo;

use std::io;

use allocator::Snapshot;
use config::Config;
use parser::Arguments;
use sysinfo::combine::DisplayOptions;
use sysinfo::combine::SystemInfo;

#[global_allocator]
static ALLOCATOR: allocator::Allocator = allocator::Allocator;

fn main() {
    let start_snapshot = Snapshot::new();

    #[cfg(windows)]
    enable_virtual_terminal();

    #[cfg(windows)]
    fn enable_virtual_terminal() {
        use std::os::windows::io::AsRawHandle;

        type HANDLE = *mut core::ffi::c_void;
        const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
        const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
        const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;

        unsafe extern "system" {
            fn GetStdHandle(nStdHandle: u32) -> HANDLE;
            fn GetConsoleMode(hConsoleHandle: HANDLE, lpMode: *mut u32) -> i32;
            fn SetConsoleMode(hConsoleHandle: HANDLE, dwMode: u32) -> i32;
        }

        unsafe {
            let handle = {
                let stdout_handle = std::io::stdout().as_raw_handle() as HANDLE;
                if stdout_handle.is_null() || stdout_handle == INVALID_HANDLE_VALUE {
                    GetStdHandle(STD_OUTPUT_HANDLE)
                } else {
                    stdout_handle
                }
            };

            if !handle.is_null() && handle != INVALID_HANDLE_VALUE {
                let mut mode: u32 = 0;
                if GetConsoleMode(handle, &mut mode) != 0 {
                    let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
                }
            }
        }
    }

    let args = argh::from_env::<Arguments>();

    if args.version {
        let _ = println!("SysPrint v: {}", env!("CARGO_PKG_VERSION"),);
        return;
    }

    if args.generate_config {
        match config::generate() {
            Ok(path) => println!("Default config written to {}", path.display()),
            Err(e) => eprintln!("{e}"),
        }
        return;
    }

    let cfg = match config::load() {
        Ok(cfg) => cfg.unwrap_or_default(),
        Err(e) => {
            eprintln!("warning: {e}, ignoring config");
            Config::default()
        }
    };

    let config_stronger = cfg.config_stronger;

    let logo_cfg = decide_string(args.logo, cfg.logo, config_stronger);
    let logo_color_cfg = decide_string(args.logo_color, cfg.logo_color, config_stronger);
    let custom_logo_path_cfg =
        decide_string(args.custom_logo_path, cfg.custom_logo_path, config_stronger);

    let order_cfg = cfg.order;

    let mut system_cfg = cfg.system;
    system_cfg.enabled = decide(args.hide_system, system_cfg.enabled, config_stronger);

    let mut cpu_cfg = cfg.cpu;
    cpu_cfg.enabled = decide(args.hide_cpu, cpu_cfg.enabled, config_stronger);

    let mut gpu_cfg = cfg.gpu;
    gpu_cfg.enabled = decide(args.hide_gpu, gpu_cfg.enabled, config_stronger);

    let mut memory_cfg = cfg.memory;
    memory_cfg.enabled = decide(args.hide_memory, memory_cfg.enabled, config_stronger);

    let mut other_cfg = cfg.other;
    other_cfg.enabled = decide(args.hide_other, other_cfg.enabled, config_stronger);

    let mut disks_cfg = cfg.disks;
    disks_cfg.enabled = decide(args.hide_disks, disks_cfg.enabled, config_stronger);

    let mut opts = DisplayOptions {
        order: order_cfg,
        system: system_cfg,
        cpu: cpu_cfg,
        gpu: gpu_cfg,
        memory: memory_cfg,
        other: other_cfg,
        disks: disks_cfg,
        logo: logo_cfg,
        logo_color: logo_color_cfg,
        custom_logo_path: custom_logo_path_cfg,
        fast_mode: decide_bool(args.fast_mode, cfg.fast_mode, config_stronger),
        hide_logo: decide_bool(args.hide_logo, cfg.hide_logo, config_stronger),
        logo_gap: decide_usize(args.logo_gap, cfg.logo_gap, config_stronger),
        unit_of_memory: decide_string(args.unit_of_memory, cfg.unit_of_memory, config_stronger),
        show_sysprint_start_time: decide_bool(
            args.show_sysprint_start_time,
            cfg.show_sysprint_start_time,
            config_stronger,
        ),
    };

    let info = SystemInfo::collect(&mut opts);

    let mut out = io::stdout().lock();
    print::render(&mut out, &info, &opts);

    if args.alloc_report {
        let end_snapshot = Snapshot::new();
        let alloc_report = end_snapshot.sub(&start_snapshot);
        println!("\n{alloc_report}");
    }
}

fn decide(hide_flag: bool, config_val: bool, config_stronger: bool) -> bool {
    if config_stronger {
        config_val
    } else if hide_flag {
        false
    } else {
        config_val
    }
}

fn decide_bool(flag: bool, config_val: bool, config_stronger: bool) -> bool {
    if config_stronger {
        config_val
    } else if flag {
        true
    } else {
        config_val
    }
}
fn decide_string(cli_val: Option<String>, config_val: String, config_stronger: bool) -> String {
    if config_stronger { config_val } else { cli_val.unwrap_or(config_val) }
}

fn decide_usize(cli_val: Option<usize>, config_val: usize, config_stronger: bool) -> usize {
    if config_stronger { config_val } else { cli_val.unwrap_or(config_val) }
}
