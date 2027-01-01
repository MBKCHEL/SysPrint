use std::borrow::Cow;
use std::env;
use std::fmt::Write as FmtWrite;
use std::path::Path;
use sysinfo::System;
use crate::sysinfo::combine::DisplayOptions;

macro_rules! include_logo {
    ($file:expr) => {
        include_str!(concat!("../assets/normal/", $file))
    };
}

pub struct LogoLine {
    pub text: String,
    pub width: usize,
}

fn flag_color(flag: &str) -> Option<Option<&'static str>> {
    let eq = |name: &str| flag.eq_ignore_ascii_case(name);
    if eq("r") || eq("red") {
        Some(Some("red"))
    } else if eq("gr") || eq("gray") {
        Some(Some("gray"))
    } else if eq("g") || eq("green") {
        Some(Some("green"))
    } else if eq("b") || eq("blue") {
        Some(Some("blue"))
    } else if eq("y") || eq("yellow") {
        Some(Some("yellow"))
    } else if eq("w") || eq("white") {
        Some(Some("white"))
    } else if eq("k") || eq("black") {
        Some(Some("black"))
    } else if eq("m") || eq("magenta") || eq("p") || eq("purple") {
        Some(Some("magenta"))
    } else if eq("c") || eq("cyan") {
        Some(Some("cyan"))
    } else if eq("o") || eq("orange") {
        Some(Some("orange"))
    } else if eq("d") || eq("default") || eq("reset") {
        Some(None)
    } else {
        None
    }
}

fn parse_logo_line(line: &str, default_color: &str, force_color: Option<&str>) -> LogoLine {
    let flags = line.as_bytes().iter().filter(|&&b| b == b'{').count();
    let mut text = String::with_capacity(line.len() + flags * 28);
    let mut width = 0usize;
    let mut current_color = force_color.unwrap_or(default_color);
    let mut segment_start = 0usize;

    let mut i = 0usize;
    while i < line.len() {
        if line.as_bytes()[i] == b'{' {
            if let Some(rel_end) = line[i + 1..].find('}') {
                let end = i + 1 + rel_end;
                let flag = &line[i + 1..end];
                if let Some(color) = flag_color(flag) {
                    let segment = &line[segment_start..i];
                    if !segment.is_empty() {
                        append_color(&mut text, segment, current_color);
                        width += segment.chars().count();
                    }
                    if force_color.is_none() {
                        current_color = color.unwrap_or(default_color);
                    }
                    i = end + 1;
                    segment_start = i;
                    continue;
                }
            }
        }

        let ch = line[i..].chars().next().expect("valid char boundary");
        i += ch.len_utf8();
    }

    let segment = &line[segment_start..];
    if !segment.is_empty() {
        append_color(&mut text, segment, current_color);
        width += segment.chars().count();
    }

    LogoLine { text, width }
}

fn append_color(out: &mut String, text: &str, color_str: &str) {
    let color = color_str.trim();

    if let Some(hex) = color.strip_prefix('#') {
        if hex.len() == 6 {
            if let (Some(r), Some(g), Some(b)) = (
                hex.get(0..2).and_then(|v| u8::from_str_radix(v, 16).ok()),
                hex.get(2..4).and_then(|v| u8::from_str_radix(v, 16).ok()),
                hex.get(4..6).and_then(|v| u8::from_str_radix(v, 16).ok()),
            ) {
                let _ = write!(out, "\x1b[1;38;2;{r};{g};{b}m{text}\x1b[0m");
                return;
            }
        }
    }

    let prefix = if color.eq_ignore_ascii_case("red") {
        "\x1b[1;31m"
    } else if color.eq_ignore_ascii_case("green") {
        "\x1b[1;32m"
    } else if color.eq_ignore_ascii_case("blue") {
        "\x1b[1;34m"
    } else if color.eq_ignore_ascii_case("black") {
        "\x1b[1;30m"
    } else if color.eq_ignore_ascii_case("yellow") {
        "\x1b[1;33m"
    } else if color.eq_ignore_ascii_case("magenta") || color.eq_ignore_ascii_case("purple") {
        "\x1b[1;35m"
    } else if color.eq_ignore_ascii_case("cyan") {
        "\x1b[1;36m"
    } else if color.eq_ignore_ascii_case("white") {
        "\x1b[1;37m"
    } else if color.eq_ignore_ascii_case("gray") {
        "\x1b[1;90m"
    } else if color.eq_ignore_ascii_case("orange") {
        "\x1b[1;38;2;255;165;0m"
    } else {
        "\x1b[1;37m"
    };
    out.push_str(prefix);
    out.push_str(text);
    out.push_str("\x1b[0m");
}

pub fn parse_color(text: &str, color_str: &str) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    append_color(&mut out, text, color_str);
    out
}

pub fn get_logo<'a>(
    logo: &str,
    custom_color: &'a str,
    custom_logo_path: &str,
    opts: &DisplayOptions
) -> (Vec<LogoLine>, usize, &'a str) {
    if opts.hide_logo {
        let active_color = if custom_color != "default" { custom_color } else { "white" };
        return (vec![], 0, active_color);
    }
    let os_name = if logo != "default" {
        logo.to_lowercase()
    } else {
        let mut name = System::name().unwrap_or_default();
        name.make_ascii_lowercase();

        // Android / Termux
        let is_android = Path::new("/system/build.prop").exists()
            || env::var_os("PREFIX")
            .map(|p| p.to_string_lossy().contains("com.termux"))
            .unwrap_or(false);

        if is_android {
            name.clear();
            name.push_str("android");
        }
        name
    };

    let mut file_content = String::new();
    let mut is_custom = false;

    if !custom_logo_path.is_empty() && custom_logo_path != "none" {
        let final_path: Cow<'_, str> = if custom_logo_path.starts_with('~') {
            match env::var_os("HOME") {
                Some(home_dir) => {
                    let home_str = home_dir.to_string_lossy();
                    Cow::Owned(custom_logo_path.replacen('~', &home_str, 1))
                }
                None => Cow::Borrowed(custom_logo_path),
            }
        } else {
            Cow::Borrowed(custom_logo_path)
        };

        match std::fs::read_to_string(Path::new(final_path.as_ref())) {
            Ok(content) => {
                file_content = content;
                is_custom = true;
            }
            Err(e) => {
                eprintln!("Error read custom logo '{}': {}", final_path, e);
            }
        }
    }

    let (raw_logo, default_color) = if is_custom {
        (&file_content as &str, "white")
    } else {
        match os_name.as_str() {
            // Arch Based
            s if s.contains("cachyos") => (include_logo!("cachyos.txt"), "cyan"),
            s if s.contains("manjaro") => (include_logo!("manjaro.txt"), "green"),
            s if s.contains("endeavour") => (include_logo!("endeavour.txt"), "purple"),
            s if s.contains("steamos") => (include_logo!("steamos.txt"), "blue"),
            s if s.contains("artix") => (include_logo!("artix.txt"), "blue"),
            s if s.contains("arch") => (include_logo!("arch.txt"), "blue"),

            // Debian Based
            s if s.contains("kali") => (include_logo!("kali.txt"), "white"),
            s if s.contains("astra") => (include_logo!("astra.txt"), "blue"),
            s if s.contains("debian") => (include_logo!("debian.txt"), "red"),

            // Ubuntu Based
            s if s.contains("mint") => (include_logo!("mint.txt"), "green"),
            s if s.contains("zorinos") || s.contains("zorin") => {
                (include_logo!("zorin.txt"), "blue")
            }
            s if s.contains("pop") || s.contains("popos") => (include_logo!("popos.txt"), "blue"),
            s if s.contains("lubuntu") => (include_logo!("lubuntu.txt"), "blue"),
            s if s.contains("kubuntu") => (include_logo!("kubuntu.txt"), "blue"),
            s if s.contains("xubuntu") => (include_logo!("xubuntu.txt"), "blue"),
            s if s.contains("ubuntu") => (include_logo!("ubuntu.txt"), "orange"),

            // BSD
            s if s.contains("freebsd") => (include_logo!("freebsd.txt"), "red"),
            s if s.contains("netbsd") => (include_logo!("netbsd.txt"), "orange"),
            s if s.contains("openbsd") => (include_logo!("openbsd.txt"), "yellow"),

            // Independent
            s if s.contains("android") => (include_logo!("android.txt"), "green"),
            s if s.contains("opensuse") => (include_logo!("opensuse.txt"), "green"),
            s if s.contains("nixos") => (include_logo!("nixos.txt"), "blue"),
            s if s.contains("void") => (include_logo!("void.txt"), "green"),
            s if s.contains("windows") => (include_logo!("windows.txt"), "blue"),
            s if s.contains("gentoo") => (include_logo!("gentoo.txt"), "white"),
            s if s.contains("alpine") => (include_logo!("alpine.txt"), "purple"),
            s if s.contains("chimera") => (include_logo!("chimera.txt"), "purple"),
            s if s.contains("darwin") || s.contains("mac") => (include_logo!("apple.txt"), "white"),

            //Red Hat Family
            s if s.contains("fedora") => (include_logo!("fedora.txt"), "blue"),
            s if s.contains("bazzite") => (include_logo!("bazzite.txt"), "purple"),
            s if s.contains("nobara") => (include_logo!("nobara.txt"), "magenta"),
            s if s.contains("rocky") => (include_logo!("rocky.txt"), "green"),
            s if s.contains("almalinux") => (include_logo!("almalinux.txt"), "yellow"),
            s if s.contains("red hat") || s.contains("redhat") || s.contains("rhel") => {
                (include_logo!("redhat.txt"), "red")
            }

            // Default (Tux)
            s if s.contains("tux") => (include_logo!("tux.txt"), "white"),
            _ => (include_logo!("tux.txt"), "white"),
        }
    };

    let active_color = if custom_color != "default" { custom_color } else { default_color };
    let mut logo_lines = Vec::with_capacity(raw_logo.lines().count());
    let mut max_width = 0;
    for line in raw_logo.lines() {
        let parsed = parse_logo_line(line, active_color, None);
        if parsed.width > max_width {
            max_width = parsed.width;
        }
        logo_lines.push(parsed);
    }

    (logo_lines, max_width, active_color)
}
