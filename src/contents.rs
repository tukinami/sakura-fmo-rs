use windows::Win32::Globalization::GetOEMCP;

use crate::SakuraFMOReaderError;

/// A struct for contents of FMO.
#[derive(Clone, Debug, PartialEq)]
pub struct SakuraFMOContents {
    ghosts: Vec<SakuraFMOGhost>,
}

/// A struct for a item of FMO contents.
#[derive(Clone, Debug, PartialEq)]
pub struct SakuraFMOGhost {
    id: String,
    path: Option<String>,
    hwnd: i64,
    name: String,
    keroname: Option<String>,
    sakura_surface: Option<i64>,
    kero_surface: Option<i64>,
    kerohwnd: Option<i64>,
    hwndlist: Vec<i64>,
    ghostpath: Option<String>,
    fullname: Option<String>,
    modulestate: Vec<String>,
}

impl SakuraFMOContents {
    /// Constructs a new `SakuraFMOContents`.
    pub fn new(data: &[u8], is_unicode: bool) -> Result<SakuraFMOContents, SakuraFMOReaderError> {
        // #[cfg(test)]
        // {
        //     println!("{}", String::from_utf8_lossy(data));
        //     println!("{:?}\n", data);
        // }

        let body = if is_unicode {
            String::from_utf8(data.to_vec())
                .map_err(|_| SakuraFMOReaderError::FailureDecodingContents)?
        } else {
            SakuraFMOContents::decode_by_oem_codepage(data)?
        };

        #[cfg(test)]
        println!("{}\n\n", body);

        let mut line: Vec<&str> = body.lines().collect();
        line.sort();

        let lines_by_id = line.chunk_by_mut(|a, b| {
            let a_split = a.split_once('.');
            let b_split = b.split_once('.');
            match (a_split, b_split) {
                (Some((a_id, _)), Some((b_id, _))) => a_id == b_id,
                _ => a >= b,
            }
        });

        let mut ghosts = Vec::new();
        for l in lines_by_id {
            if l.is_empty() {
                continue;
            }
            let ghost = SakuraFMOGhost::new(l)?;
            ghosts.push(ghost);
        }

        Ok(SakuraFMOContents { ghosts })
    }

    fn decode_by_oem_codepage(bytes: &[u8]) -> Result<String, SakuraFMOReaderError> {
        let oem_codepage = unsafe { GetOEMCP() };
        let encoding = match encoding::label::encoding_from_windows_code_page(oem_codepage as usize)
        {
            Some(v) => v,
            None => {
                return Err(SakuraFMOReaderError::UnsupportedOEMCodepage(
                    oem_codepage as usize,
                ))
            }
        };
        encoding
            .decode(bytes, encoding::DecoderTrap::Strict)
            .map_err(|_| SakuraFMOReaderError::FailureDecodingContents)
    }

    /// Returns the item list of contents.
    pub fn ghosts(&self) -> &Vec<SakuraFMOGhost> {
        &self.ghosts
    }
}

impl SakuraFMOGhost {
    /// Constructs a new `SakuraFMOGhost`.
    pub fn new(lines: &mut [&str]) -> Result<SakuraFMOGhost, SakuraFMOReaderError> {
        let id = lines
            .first()
            .and_then(|v| v.split_once('.'))
            .map(|(v_id, _)| v_id.to_string())
            .ok_or(SakuraFMOReaderError::InvalidFMO)?;

        let path = SakuraFMOGhost::find_by_key(&lines, &id, "path\u{1}").map(|v| v.to_string());
        let hwnd = SakuraFMOGhost::find_by_key(&lines, &id, "hwnd\u{1}")
            .ok_or(SakuraFMOReaderError::InvalidFMO)
            .and_then(|v| {
                v.parse::<i64>()
                    .map_err(|_| SakuraFMOReaderError::InvalidFMO)
            })?;
        let name = SakuraFMOGhost::find_by_key(&lines, &id, "name\u{1}")
            .map(|v| v.to_string())
            .ok_or(SakuraFMOReaderError::InvalidFMO)?;
        let keroname =
            SakuraFMOGhost::find_by_key(&lines, &id, "keroname\u{1}").map(|v| v.to_string());
        let sakura_surface = SakuraFMOGhost::find_by_key(&lines, &id, "sakura.surface\u{1}")
            .map(|v| {
                v.parse::<i64>()
                    .map_err(|_| SakuraFMOReaderError::InvalidFMO)
            })
            .transpose()?;
        let kero_surface = SakuraFMOGhost::find_by_key(&lines, &id, "kero.surface\u{1}")
            .map(|v| {
                v.parse::<i64>()
                    .map_err(|_| SakuraFMOReaderError::InvalidFMO)
            })
            .transpose()?;
        let kerohwnd = SakuraFMOGhost::find_by_key(&lines, &id, "kerohwnd\u{1}")
            .map(|v| {
                v.parse::<i64>()
                    .map_err(|_| SakuraFMOReaderError::InvalidFMO)
            })
            .transpose()?;
        let hwndlist = SakuraFMOGhost::find_by_key(&lines, &id, "hwndlist\u{1}")
            .map_or(Ok(Vec::new()), |v| {
                v.split(',')
                    .try_fold(Vec::new(), |mut vec, s| match s.parse::<i64>() {
                        Ok(v) => {
                            vec.push(v);
                            Ok(vec)
                        }
                        Err(e) => Err(e),
                    })
            })
            .map_err(|_| SakuraFMOReaderError::InvalidFMO)?;
        let ghostpath =
            SakuraFMOGhost::find_by_key(&lines, &id, "ghostpath\u{1}").map(|v| v.to_string());
        let fullname =
            SakuraFMOGhost::find_by_key(&lines, &id, "fullname\u{1}").map(|v| v.to_string());
        let modulestate = SakuraFMOGhost::find_by_key(&lines, &id, "modulestate\u{1}")
            .map_or(Vec::new(), |v| {
                v.split(",").map(|s| s.to_string()).collect()
            });

        Ok(SakuraFMOGhost {
            id,
            path,
            hwnd,
            name,
            keroname,
            sakura_surface,
            kero_surface,
            kerohwnd,
            hwndlist,
            ghostpath,
            fullname,
            modulestate,
        })
    }

    fn find_by_key<'a>(lines: &[&'a str], id: &str, key: &str) -> Option<&'a str> {
        lines.iter().find_map(|s| {
            s.strip_prefix(id)
                .and_then(|s| s.strip_prefix('.'))
                .and_then(|s| s.strip_prefix(key))
        })
    }

    /// Returns the id.
    pub fn id(&self) -> &String {
        &self.id
    }
    /// Returns the path of the booting baseware.
    pub fn path(&self) -> Option<&String> {
        self.path.as_ref()
    }
    /// Returns the window handle for main window.
    pub fn hwnd(&self) -> &i64 {
        &self.hwnd
    }
    /// Returns the name of `sakura.name` on `ghost/descript.txt`.
    pub fn name(&self) -> &String {
        &self.name
    }
    /// Returns the name of `kero.name` on `ghost/descript.txt`.
    pub fn keroname(&self) -> Option<&String> {
        self.keroname.as_ref()
    }
    /// Returns the current surface number on the `sakura` side.
    pub fn sakura_surface(&self) -> Option<&i64> {
        self.sakura_surface.as_ref()
    }
    /// Returns the current surface number on the `kero` side.
    pub fn kero_surface(&self) -> Option<&i64> {
        self.kero_surface.as_ref()
    }
    /// Returns the window handle on the `kero` side. (only SSP)
    pub fn kerohwnd(&self) -> Option<&i64> {
        self.kerohwnd.as_ref()
    }
    /// Returns the list of window handles used now. (only SSP)
    pub fn hwndlist(&self) -> &Vec<i64> {
        &self.hwndlist
    }
    /// Returns the path of the ghost. (only SSP)
    pub fn ghostpath(&self) -> Option<&String> {
        self.ghostpath.as_ref()
    }
    /// Returns the `name` entry of `ghost/descript.txt`. (SSP 2.5.58~)
    pub fn fullname(&self) -> Option<&String> {
        self.fullname.as_ref()
    }
    /// Returns the list of states of modules. (SSP 2.5.79~)
    ///
    /// - `shiori:running`: `SHIORI` is loaded.
    /// - `makoto-ghost:running`: `MAKOTO` on the ghost side is loaded.
    /// - `makoto-shell:running`: `MAKOTO` on the shell side is loaded.
    /// - `compatible: running`: The compatible mode is running.
    ///
    /// When there are any abnomalities between SSP and modules, `critical` is displayed instead of `running`.
    pub fn modulestate(&self) -> &Vec<String> {
        &self.modulestate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_str_valid() -> &'static str {
        "ssp_fmo_header_00004468_000f0dea.path\u{1}D:\\ssp\\\r\nssp_fmo_header_00004468_000f0dea.hwnd\u{1}986602\r\nssp_fmo_header_00004468_000f0dea.name\u{1}ラーシェ\r\nssp_fmo_header_00004468_000f0dea.keroname\u{1}ティセ\r\nssp_fmo_header_00004468_000f0dea.sakura.surface\u{1}0\r\nssp_fmo_header_00004468_000f0dea.kero.surface\u{1}10\r\nssp_fmo_header_00004468_000f0dea.kerohwnd\u{1}1052114\r\nssp_fmo_header_00004468_000f0dea.hwndlist\u{1}986602,1052114\r\nssp_fmo_header_00004468_000f0dea.ghostpath\u{1}D:\\ssp\\ghost\\DE10_3001\\\r\nssp_fmo_header_00004468_00120da6.path\u{1}D:\\ssp\\\r\nssp_fmo_header_00004468_00120da6.hwnd\u{1}1183142\r\nssp_fmo_header_00004468_00120da6.name\u{1}Emily\r\nssp_fmo_header_00004468_00120da6.keroname\u{1}Teddy\r\nssp_fmo_header_00004468_00120da6.sakura.surface\u{1}20\r\nssp_fmo_header_00004468_00120da6.kero.surface\u{1}10\r\nssp_fmo_header_00004468_00120da6.kerohwnd\u{1}1117626\r\nssp_fmo_header_00004468_00120da6.hwndlist\u{1}1183142,1117626,921002,2035340,658950\r\nssp_fmo_header_00004468_00120da6.ghostpath\u{1}D:\\ssp\\ghost\\emily4\\\r\n"
    }

    fn mock_u8_utf8_valid() -> &'static [u8] {
        let case = mock_str_valid();
        case.as_bytes()
    }

    fn mock_u8_oemcodepage_valid() -> Vec<u8> {
        let oem_codepage = unsafe { GetOEMCP() };
        let encoding = match encoding::label::encoding_from_windows_code_page(oem_codepage as usize)
        {
            Some(v) => v,
            None => return Vec::new(),
        };
        encoding
            .encode(mock_str_valid(), encoding::EncoderTrap::Replace)
            .unwrap()
    }

    mod sakura_fmo_contents {
        use super::*;

        mod new {
            use super::*;

            #[test]
            fn success_when_valid_str_utf8() {
                let case = mock_u8_utf8_valid();
                let result = SakuraFMOContents::new(case, true).unwrap();
                assert_eq!(result.ghosts().len(), 2);
            }

            #[test]
            fn success_when_valid_str_oem_codepage() {
                let case = mock_u8_oemcodepage_valid();
                let result = SakuraFMOContents::new(&case, false).unwrap();
                assert_eq!(result.ghosts().len(), 2);
            }
        }
    }
}
