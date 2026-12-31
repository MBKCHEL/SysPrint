use crate::sysinfo::combine::{DisplayOptions, SystemInfo};
use std::fmt::Write as FmtWrite;
use std::io;

pub fn render(f: &mut dyn io::Write, info: &SystemInfo, opts: &DisplayOptions) {
    let logo_vec = &info.logo_lines;
    let logo_padding = info.logo_padding;

    let mut info_iter = info.buffer.lines();

    let logo_gap = opts.logo_gap;
    let logo_padding_str = " ".repeat(logo_padding + logo_gap);

    let mut line_buffer = String::with_capacity(logo_padding * 4 + logo_gap + 128);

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
            let _ = write!(line_buffer, "{}{}", logo_line.text, &logo_padding_str[..pad + logo_gap]);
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
