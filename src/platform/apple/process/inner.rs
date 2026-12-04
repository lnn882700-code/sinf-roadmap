use super::ProcessInner;

impl ProcessInner {
    pub(crate) fn open_files_limit(&self) -> Option<usize> {
        crate::System::open_files_limit().ok()
    }
}
