pub const DEMO_PATH: &str = "/Users/demo/Library";

const GB: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemoEntry {
    pub name: &'static str,
    pub size_bytes: u64,
}

pub const DEMO_ENTRIES: &[DemoEntry] = &[
    DemoEntry {
        name: "Caches",
        size_bytes: 100 * GB,
    },
    DemoEntry {
        name: "Application Support",
        size_bytes: 20 * GB,
    },
    DemoEntry {
        name: "Developer",
        size_bytes: 10 * GB,
    },
    DemoEntry {
        name: "Logs",
        size_bytes: 5 * GB,
    },
    DemoEntry {
        name: "Saved Application State",
        size_bytes: GB,
    },
];

/// Returns the fixed demo entries sorted by size in descending order.
pub fn sorted_demo_entries() -> Vec<DemoEntry> {
    let mut entries = DEMO_ENTRIES.to_vec();
    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    entries
}

/// Formats a byte count as a human-readable size.
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];

    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut value = bytes as f64;
    let mut unit_index = 0;

    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    let number = if (value - value.round()).abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };

    format!("{number} {}", UNITS[unit_index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_entries_are_sorted_descending() {
        let entries = sorted_demo_entries();

        assert_eq!(entries.len(), DEMO_ENTRIES.len());
        assert!(
            entries
                .windows(2)
                .all(|pair| pair[0].size_bytes >= pair[1].size_bytes)
        );
    }

    #[test]
    fn format_size_produces_readable_units() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1024), "1 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(GB), "1 GB");
        assert_eq!(format_size(100 * GB), "100 GB");
    }
}
