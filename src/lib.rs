//! A library for `SakuraFMO`.
//!
//! # Examples
//!
//! ```
//! use sakura_fmo_rs::SakuraFMOReader;
//!
//! // Read FMO with default name `Sakura`.
//! let fmo_reader = match SakuraFMOReader::new(None) {
//!     Ok(Some(v)) => v,
//!     Ok(None) => {
//!         println!("No Sakura FMO");
//!         return;
//!     }
//!     Err(e) => {
//!         // Error handlling
//!         eprintln!("Error: {:?}", e);
//!         return;
//!     }
//! };
//! assert_eq!(fmo_reader.name(), "Sakura");
//!
//! let fmo = fmo_reader.read().unwrap();
//! assert!(!fmo.ghosts().is_empty());
//! ```
use windows::{
    core::{HSTRING, PCWSTR},
    Win32::{
        Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, HANDLE},
        System::Memory::{MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_ALL_ACCESS},
    },
};

mod contents;

pub use crate::contents::{SakuraFMOContents, SakuraFMOGhost};

/// A enum for representation of Error.
#[derive(Clone, Debug, PartialEq)]
pub enum SakuraFMOReaderError {
    /// Internal Error returned from windows.
    Internal(windows::core::Error),
    /// Unsupported OEM codepage.
    UnsupportedOEMCodepage(usize),
    /// Failed to decode contents of FMO.
    FailureDecodingContents,
    /// FMO contents is not abled to parse.
    InvalidFMO,
}

/// A struct for a reader of SakuraFMO.
#[derive(Debug, PartialEq)]
pub struct SakuraFMOReader {
    /// Name of FMO. (usually `Sakura` or `SakuraUnicode`)
    name: String,
    /// handle of FMO.
    fmo: HANDLE,
}

impl From<windows::core::Error> for SakuraFMOReaderError {
    fn from(value: windows::core::Error) -> Self {
        SakuraFMOReaderError::Internal(value)
    }
}

impl SakuraFMOReader {
    /// Constructs a new `SakuraFMOReader` from `name_opt`.
    ///
    /// When `name_opt` is `None`, it will be `Sakura` for the name of FMO by default.
    /// When there is no FMO with the corresponding name, this function will return `Ok(None)`.
    pub fn new(name_opt: Option<&str>) -> Result<Option<SakuraFMOReader>, SakuraFMOReaderError> {
        let name = name_opt.unwrap_or("Sakura").to_string();
        let name_pcwstr: PCWSTR = PCWSTR(HSTRING::from(&name).as_ptr());

        #[cfg(test)]
        println!("fmo open {}", name);
        let fmo = match unsafe { OpenFileMappingW(FILE_MAP_ALL_ACCESS.0, false, name_pcwstr) } {
            Ok(v) => v,
            Err(e) if e.code() == ERROR_FILE_NOT_FOUND.to_hresult() => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        #[cfg(test)]
        println!("fmo open end {}", name);

        Ok(Some(SakuraFMOReader { name, fmo }))
    }

    /// Read and parses contents of the FMO, and returns it as [`SakuraFMOContents`].
    ///
    /// This function uses the value itself not the reference.
    ///
    /// [`SakuraFMOContents`]: crate::SakuraFMOContents
    pub fn read(self) -> Result<SakuraFMOContents, SakuraFMOReaderError> {
        let data_start = unsafe { MapViewOfFile(self.fmo, FILE_MAP_ALL_ACCESS, 0, 0, 0) };

        let head_size_raw = unsafe { std::slice::from_raw_parts(data_start.Value as *const u8, 4) };
        let head_size = u32::from_le_bytes(
            head_size_raw
                .try_into()
                .expect("The size is specified above."),
        );

        let data_max = unsafe {
            std::slice::from_raw_parts(data_start.Value as *const u8, head_size as usize)
        };
        let data_without_header = &data_max[4..];
        let data = data_without_header.split(|v| *v == 0).next().unwrap_or(&[]);
        let is_unicode = self.name == "SakuraUnicode";
        let body = SakuraFMOContents::new(data, is_unicode)?;

        unsafe { UnmapViewOfFile(data_start)? }
        drop(self);

        Ok(body)
    }

    /// Returns the name of FMO. e.g.`Sakura` or `SakuraUnicode`.
    pub fn name(&self) -> &String {
        &self.name
    }
}

impl Drop for SakuraFMOReader {
    fn drop(&mut self) {
        if let Err(e) = unsafe { CloseHandle(self.fmo) } {
            eprintln!("Internal Error: `CloseHandle` for fmo is failed. : {:?}", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod sakura_fmo_reader {
        use super::*;

        mod new {
            use super::*;

            #[test]
            fn success_when_fmo_exists() {
                let name = None;
                let case = match SakuraFMOReader::new(name) {
                    Ok(Some(v)) => Some(v),
                    Ok(None) => {
                        println!("No Sakura FMO(normal).");
                        None
                    }
                    Err(e) => {
                        eprintln!("normal: {:?}", e);
                        None
                    }
                };
                let normal_name = case.as_ref().map(|v| v.name().to_string());
                let normal_contents = case.map(|v| v.read());

                let name = Some("SakuraUnicode");
                let case = match SakuraFMOReader::new(name) {
                    Ok(Some(v)) => Some(v),
                    Ok(None) => {
                        println!("No Sakura FMO(unicode).");
                        None
                    }
                    Err(e) => {
                        eprintln!("unicode: {:?}", e);
                        None
                    }
                };
                let unicode_name = case.as_ref().map(|v| v.name().to_string());
                let unicode_contents = case.map(|v| v.read());

                if normal_name.is_none() && unicode_name.is_none() {
                    return;
                }

                if normal_name.is_some() {
                    assert_eq!(normal_name, Some("Sakura".to_string()));
                    println!("{:?}", normal_contents.unwrap().unwrap().ghosts());
                }

                if unicode_name.is_some() {
                    assert_eq!(unicode_name, Some("SakuraUnicode".to_string()));
                    println!("{:?}", unicode_contents.unwrap().unwrap().ghosts());
                }
            }
        }
    }
}
