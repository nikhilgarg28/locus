//! Real file handles, not a claim that file contents are stable.
//! Ordinary std::fs operations provide the executable bridge. A Locus version
//! needs designated contracts for these operations, NOT generic ghost updates.
use crate::Perm;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub enum OpenHandle {}
pub struct FileOwner {
    file: File,
    permission: Perm<OpenHandle>,
}
impl FileOwner {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        Ok(Self {
            file,
            permission: Perm::after_contract(),
        })
    }
    pub fn write_all(&mut self, data: &[u8]) -> io::Result<()> {
        self.file.write_all(data)
    }
    pub fn seek(&mut self, position: u64) -> io::Result<()> {
        self.file.seek(SeekFrom::Start(position)).map(|_| ())
    }
    pub fn read_byte(&mut self) -> io::Result<u8> {
        let mut byte = [0];
        self.file.read_exact(&mut byte)?;
        Ok(byte[0])
    }
    pub fn duplicate(&self) -> io::Result<Self> {
        // New handle, NOT a new independently positioned file. Tokens need a
        // handle identity and possibly an additional shared-file identity.
        Ok(Self {
            file: self.file.try_clone()?,
            permission: Perm::after_contract(),
        })
    }
    pub fn sync_then_release(self) -> Result<(), (Self, io::Error)> {
        self.sync_then_release_with(File::sync_all)
    }
    fn sync_then_release_with(
        self,
        sync: impl FnOnce(&File) -> io::Result<()>,
    ) -> Result<(), (Self, io::Error)> {
        if let Err(error) = sync(&self.file) {
            return Err((self, error));
        }
        let Self { file, permission } = self;
        let _ = permission;
        drop(file); // std File::drop does NOT report close errors.
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Temp(std::path::PathBuf);
    impl Temp {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!(
                "locus-perm-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            )))
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    #[test]
    fn sync_failure_returns_the_live_owner() {
        let path = Temp::new();
        let mut f = FileOwner::open(&path.0).unwrap();
        f.write_all(b"abc").unwrap();
        let error = f.sync_then_release_with(|_| Err(io::Error::other("injected sync failure")));
        let (mut f, _) = error.err().unwrap();
        f.seek(0).unwrap();
        assert_eq!(f.read_byte().unwrap(), b'a');
        assert!(f.sync_then_release().is_ok());
    }
    #[test]
    fn duplicate_handles_share_the_cursor() {
        let path = Temp::new();
        let mut a = FileOwner::open(&path.0).unwrap();
        a.write_all(b"abc").unwrap();
        a.seek(0).unwrap();
        let mut b = a.duplicate().unwrap();
        assert_eq!(a.read_byte().unwrap(), b'a');
        assert_eq!(b.read_byte().unwrap(), b'b');
    }
    #[test]
    fn handle_authority_does_not_freeze_external_contents() {
        let path = Temp::new();
        let mut a = FileOwner::open(&path.0).unwrap();
        a.write_all(b"a").unwrap();
        a.seek(0).unwrap();
        let mut external = OpenOptions::new().write(true).open(&path.0).unwrap();
        external.write_all(b"z").unwrap();
        external.flush().unwrap();
        assert_eq!(a.read_byte().unwrap(), b'z');
    }
}
