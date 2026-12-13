use crate::logos;
use crate::sysinfo::combine::SystemInfo;
use std::io;

pub fn render(f: &mut dyn io::Write, info: &SystemInfo) {
    let (logo_vec, logo_padding, _) =
        logos::get_logo(&info.logo, &info.logo_color, &info.custom_logo_path);

    let mut logo_iter = logo_vec.into_iter();
    let mut info_iter = info.buffer.lines();

    let zipped = std::iter::from_fn(move || match (logo_iter.next(), info_iter.next()) {
        (None, None) => None,
        pair => Some(pair),
    });

    let logo_padding_str = " ".repeat(logo_padding + 3);

    for (maybe_logo, maybe_info) in zipped {
        // Print logo line
        if let Some(logo_line) = maybe_logo {
            let pad = logo_padding.saturating_sub(logo_line.width);
            let _ = write!(f, "{}{}   ", logo_line.text, " ".repeat(pad));
        } else {
            let _ = write!(f, "{logo_padding_str}");
        }

        // Print info line
        if let Some(info_line) = maybe_info {
            let _ = write!(f, "{info_line}");
        }
        let _ = writeln!(f);
    }
}
