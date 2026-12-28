//! Compatibility for classic PDF cross-reference tables with CR CR row endings.
use lopdf::Document;
use std::io::{Read, Error, ErrorKind};
use std::path::Path;

/// Maximum PDF input size accepted by the shared loader (512 MiB).
///
/// This is a conservative safety ceiling for desktop, CLI, and library entry points.
/// The MCP server may apply a smaller per-server limit before calling into this loader.
pub const MAX_PDF_FILE_BYTES: u64 = 512 * 1024 * 1024;

pub(crate) fn document(path: &Path) -> lopdf::Result<Document> {
    Document::load_mem(&read(path)?)
}

pub(crate) fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = std::fs::File::open(path)?;
    let size = file.metadata()?.len();
    if size > MAX_PDF_FILE_BYTES {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!(
                "PDF file is too large ({} bytes); maximum supported size is {} bytes",
                size, MAX_PDF_FILE_BYTES
            ),
        ));
    }

    // Bound the read itself as well as checking metadata, so a file that grows
    // between the metadata check and the read cannot bypass the limit.
    let mut bytes = Vec::new();
    file.take(MAX_PDF_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_PDF_FILE_BYTES {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!(
                "PDF file exceeds the maximum supported size of {} bytes",
                MAX_PDF_FILE_BYTES
            ),
        ));
    }
    normalize_xref(&mut bytes);
    Ok(bytes)
}
    #[test]
    fn rejects_files_larger_than_shared_limit_before_reading() {
        let path = std::env::temp_dir().join(format!(
            "paperbat-oversized-{}-{}.pdf",
            std::process::id(),
            MAX_PDF_FILE_BYTES
        ));
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(MAX_PDF_FILE_BYTES + 1).unwrap();
        drop(file);

        let err = read(&path).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("too large"));
        std::fs::remove_file(path).unwrap();
    }


