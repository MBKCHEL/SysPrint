//! Argument parsing.
use argh::FromArgs;
/// Struct with 'Arguments'
#[derive(FromArgs)]
pub struct Arguments {
    /// write a default configuration file to the user config directory and exit
    #[argh(switch)]
    pub generate_config: bool,

    /// write desired logo, and his printed
    #[argh(option)]
    pub logo: Option<String>,

    /// write desired logo color
    #[argh(option)]
    pub logo_color: Option<String>,

    /// path to custom logo
    #[argh(option)]
    pub custom_logo_path: Option<String>,

    /// hide system section
    #[argh(switch)]
    pub hide_system: bool,

    /// hide cpu section
    #[argh(switch)]
    pub hide_cpu: bool,

    /// hide gpu section
    #[argh(switch)]
    pub hide_gpu: bool,

    /// hide memory section
    #[argh(switch)]
    pub hide_memory: bool,

    /// hide other section
    #[argh(switch)]
    pub hide_other: bool,

    /// hide disks section
    #[argh(switch)]
    pub hide_disks: bool,

    /// fast mode, remove gpu info: 'vram' and 'temp', but name doesn't remove
    #[argh(switch)]
    pub fast_mode: bool,

    /// hide ASCII logo
    #[argh(switch)]
    pub hide_logo: bool,

    /// horizontal spacing between logo and info
    #[argh(option)]
    pub logo_gap: Option<usize>,

    /// unit for memory values (GB or GiB)
    #[argh(option)]
    pub unit_of_memory: Option<String>,

    /// show speed 'SysPrint'
    #[argh(switch)]
    pub show_sysprint_start_time: bool,

    /// show alloc report
    #[argh(switch)]
    pub alloc_report: bool,

    /// show 'SysPrint' version
    #[argh(switch)]
    pub version: bool,
}
