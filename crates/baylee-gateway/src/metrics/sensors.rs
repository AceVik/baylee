//! How warm the machine is, and whether it waits for a restart: files the kernel
//! and the package manager keep. Read once a minute, for some sensors are slow.
//! Where there are none, in most virtual machines and in a container, nothing is
//! said.

use std::path::Path;

/// The most sensors that are read.
const SENSORS: usize = 32;
/// The longest name of one.
const LONGEST: usize = 40;

/// One sensor.
/// @openapi
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Temperature {
    /// @description Which, as the kernel names it.
    pub what: String,
    /// @description What it measures, in degrees Celsius.
    pub celsius: f64,
    /// @description From where on it is too warm, where the kernel says so.
    pub most: Option<f64>,
}

/// Every sensor the kernel has.
pub fn temperatures() -> Vec<Temperature> {
    temperatures_in(Path::new("/sys/class/hwmon"))
}

/// The sensors of `root`: a directory for each chip, with its `name` and a
/// `temp<n>_input` in thousandths of a degree for each sensor.
fn temperatures_in(root: &Path) -> Vec<Temperature> {
    let mut found = Vec::new();
    let Ok(chips) = std::fs::read_dir(root) else {
        return found;
    };
    for chip in chips.filter_map(Result::ok).map(|entry| entry.path()) {
        let text = |file: &str| std::fs::read_to_string(chip.join(file)).ok();
        let degrees = |file: &str| -> Option<f64> {
            let thousandths: i32 = text(file)?.trim().parse().ok()?;
            let degrees = f64::from(thousandths) / 1000.0;
            // A sensor that is not connected says nonsense.
            (-40.0..=150.0).contains(&degrees).then_some(degrees)
        };
        let name = text("name").unwrap_or_default();
        for of in 1..=16 {
            let Some(celsius) = degrees(&format!("temp{of}_input")) else {
                continue;
            };
            let label = text(&format!("temp{of}_label")).unwrap_or_default();
            found.push(Temperature {
                what: named(&name, &label),
                celsius,
                most: degrees(&format!("temp{of}_crit"))
                    .or_else(|| degrees(&format!("temp{of}_max")))
                    .filter(|most| *most > 0.0),
            });
        }
    }
    found.sort_by(|a, b| a.what.cmp(&b.what));
    found.truncate(SENSORS);
    found
}

/// A chip's name and its sensor's, as a line of plain signs.
fn named(chip: &str, sensor: &str) -> String {
    format!("{} {}", chip.trim(), sensor.trim())
        .trim()
        .chars()
        .filter(|sign| sign.is_ascii_graphic() || *sign == ' ')
        .take(LONGEST)
        .collect()
}

/// Whether the machine waits for a restart, for a new kernel or library: a file
/// Debian's and Ubuntu's package manager writes. `None` where such a system
/// cannot be told from here.
pub fn restart_due() -> Option<bool> {
    restart_due_in(Path::new("/"))
}

fn restart_due_in(root: &Path) -> Option<bool> {
    if root.join("run/reboot-required").exists() {
        return Some(true);
    }
    // Only where the file would be written is its absence a word.
    root.join("etc/kernel/postinst.d/update-notifier")
        .exists()
        .then_some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensors_are_read_with_their_names_and_nonsense_is_left_out() {
        let root = tempfile::tempdir().unwrap();
        let write = |chip: &str, file: &str, text: &str| {
            let dir = root.path().join(chip);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(file), text).unwrap();
        };
        write("hwmon1", "name", "k10temp\n");
        write("hwmon1", "temp1_input", "61250\n");
        write("hwmon1", "temp1_label", "Tctl\u{202e}\n");
        write("hwmon1", "temp1_crit", "95000\n");
        write("hwmon0", "name", "acpitz\n");
        write("hwmon0", "temp1_input", "-274000\n");
        write("hwmon0", "temp2_input", "27800\n");
        let found = temperatures_in(root.path());
        let of = |what: &str, celsius, most| Temperature {
            what: what.into(),
            celsius,
            most,
        };
        assert_eq!(
            found,
            [
                of("acpitz", 27.8, None),
                of("k10temp Tctl", 61.25, Some(95.0))
            ]
        );
        assert_eq!(temperatures_in(&root.path().join("nowhere")), []);
    }

    #[test]
    fn a_restart_is_due_not_due_or_nothing_is_known() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(restart_due_in(root.path()), None);
        let hooks = root.path().join("etc/kernel/postinst.d");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("update-notifier"), "").unwrap();
        assert_eq!(restart_due_in(root.path()), Some(false));
        std::fs::create_dir(root.path().join("run")).unwrap();
        std::fs::write(root.path().join("run/reboot-required"), "").unwrap();
        assert_eq!(restart_due_in(root.path()), Some(true));
    }
}
