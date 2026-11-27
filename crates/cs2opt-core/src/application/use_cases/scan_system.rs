use crate::domain::{HardwareReport, HardwareScanner};

/// Read-only: hardware advisory (XMP/EXPO, topology, GPU, ReBAR) + CS2 install.
pub struct ScanSystem<'a> {
    pub scanner: &'a dyn HardwareScanner,
}

impl ScanSystem<'_> {
    pub fn execute(&self) -> HardwareReport {
        self.scanner.scan()
    }
}
