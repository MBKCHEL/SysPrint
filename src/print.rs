use crate::logos;
use crate::sysinfo::combine::SystemInfo;
use std::fmt::Write as FmtWrite;
use std::io;

pub fn render(f: &mut dyn io::Write, info: &SystemInfo) {
    let (logo_vec, logo_padding, _) =
        logos::get_logo(&info.logo, &info.logo_color, &info.custom_logo_path);

    let mut info_iter = info.buffer.lines();

    let logo_padding_str = " ".repeat(logo_padding + 3);

    let mut line_buffer = String::with_capacity(logo_padding * 4 + 128);

    let mut i = 0;
    loop {
        let maybe_logo = logo_vec.get(i);
        let maybe_info = info_iter.next();
        if maybe_logo.is_none() && maybe_info.is_none() {
            break;
        }
        line_buffer.clear();
        if let Some(logo_line) = maybe_logo {
            let pad = logo_padding.saturating_sub(logo_line.width);
            let _ = write!(line_buffer, "{}{}", logo_line.text, &logo_padding_str[..pad + 3]);
        } else {
            let _ = write!(line_buffer, "{logo_padding_str}");
        }

        // Print info line
        if let Some(info_line) = maybe_info {
            let _ = write!(line_buffer, "{info_line}");
        }
        let _ = writeln!(f, "{line_buffer}");
        i += 1;
    }
}
