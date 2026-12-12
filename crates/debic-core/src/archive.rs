use crate::DebicError;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

const AR_MAGIC: &[u8; 8] = b"!<arch>\n";
const HEADER_LEN: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebArchiveMember {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebArchive {
    pub members: Vec<DebArchiveMember>,
}

impl DebArchive {
    /// Read the ar container structure of a `.deb` file.
    ///
    /// This lists member names and sizes only. It does not extract data,
    /// parse control metadata, or execute anything from the archive.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DebicError> {
        let file = File::open(path)?;
        let archive_len = file.metadata()?.len();
        let mut reader = BufReader::new(file);
        let mut magic = [0_u8; 8];
        reader.read_exact(&mut magic)?;

        if &magic != AR_MAGIC {
            return Err(DebicError::InvalidArchive(
                "missing ar archive signature".to_owned(),
            ));
        }

        let mut members = Vec::new();
        loop {
            let mut header = [0_u8; HEADER_LEN];
            let first = reader.read(&mut header[..1])?;
            if first == 0 {
                break;
            }
            reader.read_exact(&mut header[1..])?;

            if &header[58..60] != b"`\n" {
                return Err(DebicError::InvalidArchive(
                    "invalid ar member header terminator".to_owned(),
                ));
            }

            let raw_name = std::str::from_utf8(&header[..16])
                .map_err(|_| DebicError::InvalidArchive("member name is not UTF-8/ASCII".to_owned()))?
                .trim();
            let member_size = std::str::from_utf8(&header[48..58])
                .map_err(|_| DebicError::InvalidArchive("member size is not ASCII".to_owned()))?
                .trim()
                .parse::<u64>()
                .map_err(|_| DebicError::InvalidArchive("invalid member size".to_owned()))?;

            let (name, payload_size) = if let Some(length_text) = raw_name.strip_prefix("#1/") {
                let name_len = length_text
                    .trim()
                    .parse::<u64>()
                    .map_err(|_| DebicError::InvalidArchive("invalid BSD extended name length".to_owned()))?;
                if name_len > member_size || name_len > 4096 {
                    return Err(DebicError::InvalidArchive("invalid BSD extended member name".to_owned()));
                }
                let mut name_bytes = vec![0_u8; name_len as usize];
                reader.read_exact(&mut name_bytes)?;
                let name = String::from_utf8_lossy(&name_bytes)
                    .trim_end_matches('\0')
                    .to_owned();
                (name, member_size - name_len)
            } else {
                let name = if raw_name.ends_with('/') && raw_name != "/" && raw_name != "//" {
                    raw_name[..raw_name.len() - 1].to_owned()
                } else {
                    raw_name.to_owned()
                };
                (name, member_size)
            };

            members.push(DebArchiveMember {
                name,
                size: payload_size,
            });

            let skip = i64::try_from(payload_size)
                .map_err(|_| DebicError::InvalidArchive("member is too large to seek".to_owned()))?;
            reader.seek(SeekFrom::Current(skip))?;
            if reader.stream_position()? > archive_len {
                return Err(DebicError::InvalidArchive("truncated member payload".to_owned()));
            }

            if member_size % 2 == 1 {
                reader.seek(SeekFrom::Current(1))?;
                if reader.stream_position()? > archive_len {
                    return Err(DebicError::InvalidArchive("missing ar member padding byte".to_owned()));
                }
            }
        }

        Ok(Self { members })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_ar_input() {
        let temp = std::env::temp_dir().join(format!("debic-not-ar-{}.deb", std::process::id()));
        std::fs::write(&temp, b"not an ar archive").expect("write fixture");
        let result = DebArchive::open(&temp);
        let _ = std::fs::remove_file(&temp);
        assert!(matches!(result, Err(DebicError::InvalidArchive(_))));
    }
}
