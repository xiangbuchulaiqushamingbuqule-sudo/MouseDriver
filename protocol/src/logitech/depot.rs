//! OpenMouse 0.92.0 Logitech depot helpers (drivers/logitech/dfu.js).
//! This library has no bootloader wire implementation or hardware entry
//! point. Parsing a package never communicates with a device.
use serde_json::Value;
use std::cmp::Ordering;

pub const FEATURE_ID: u16 = 0x00d0;
pub const DEPOT_MAGIC: u32 = 0x20170110;
pub const DEFAULT_BLOCK_SIZE: usize = 256;
pub type Files<'a> = Vec<(String, &'a [u8])>;

fn word(data: &mut &[u8]) -> Result<u32, &'static str> {
    let (bytes, rest) = data.split_at_checked(4).ok_or("truncated archive")?;
    *data = rest;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
}
fn field<'a>(data: &mut &'a [u8]) -> Result<&'a [u8], &'static str> {
    let size = word(data)? as usize;
    let (bytes, rest) = data.split_at_checked(size).ok_or("truncated file")?;
    *data = rest;
    Ok(bytes)
}
/// Keep archive order for extension fallback. Binary data is borrowed,
/// never unpacked to a path supplied by the archive.
pub fn parse_archive(mut data: &[u8]) -> Result<Files<'_>, &'static str> {
    if word(&mut data)? != DEPOT_MAGIC {
        return Err("not a Logitech depot");
    }
    let index: Value =
        serde_json::from_slice(field(&mut data)?).map_err(|_| "invalid file index")?;
    let mut files = vec![];
    for entry in index["files"].as_array().ok_or("missing files")? {
        let name = entry["name"].as_str().ok_or("missing file name")?;
        files.push((name.to_owned(), field(&mut data)?));
    }
    if !data.is_empty() {
        return Err("trailing archive data");
    }
    Ok(files)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Rules {
    pub required: bool,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Content {
    pub interfaces: Vec<String>,
    pub version: String,
    pub key: Option<String>,
    pub hash: Option<String>,
    pub rules: Rules,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Package {
    pub contents: Vec<Content>,
    pub rules: Rules,
}
fn rules(v: &Value) -> Rules {
    let strings = |key: &str| {
        v[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect()
    };
    Rules {
        required: v["updateRequired"] == true,
        blockers: strings("startBlockers"),
        warnings: strings("startWarnings"),
    }
}
impl Package {
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let json: Value = serde_json::from_str(text).map_err(|_| "invalid dfu.json")?;
        let mut contents = Vec::new();
        for item in json["contents"].as_array().ok_or("missing contents")? {
            let version = item["version"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("missing version")?
                .to_owned();
            let mut interfaces = vec![];
            for info in item["interfaceInfos"].as_array().into_iter().flatten() {
                if let Some(id) = info["interfaceId"].as_str().filter(|s| !s.is_empty()) {
                    let id = id.to_ascii_lowercase();
                    if !interfaces.contains(&id) {
                        interfaces.push(id)
                    }
                }
            }
            let file = &item["binaryFileKey"];
            contents.push(Content {
                interfaces,
                version,
                key: file["key"].as_str().map(str::to_owned),
                hash: file["hash"].as_str().map(str::to_owned),
                rules: rules(item),
            });
        }
        Ok(Self {
            contents,
            rules: rules(&json),
        })
    }
    pub fn for_interface(&self, id: &str) -> Option<&Content> {
        self.contents.iter().find(|c| {
            c.interfaces
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(id))
        })
    }
}
pub fn resolve_binary<'a>(
    files: &Files<'a>,
    manifest: Option<&str>,
    key: Option<&str>,
) -> Option<&'a [u8]> {
    if let (Some(text), Some(key)) = (manifest, key) {
        if let Ok(data) = serde_json::from_str::<Value>(text) {
            if let Some(src) = data["resources"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|r| r["key"] == key)
                .and_then(|r| r["src"].as_str())
            {
                if let Some((_, bytes)) = files.iter().find(|(id, _)| id == src) {
                    return Some(bytes);
                }
            }
        }
    }
    files
        .iter()
        .find(|(name, _)| {
            [".dfu", ".bin", ".img"]
                .iter()
                .any(|ext| name.ends_with(ext))
        })
        .map(|(_, bytes)| *bytes)
}
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn part(s: Option<&str>) -> &str {
        let s = s.unwrap_or("");
        s[..s.bytes().take_while(u8::is_ascii_digit).count()].trim_start_matches('0')
    }
    let (mut left, mut right) = (a.split('.'), b.split('.'));
    loop {
        let (x, y) = (left.next(), right.next());
        if x.is_none() && y.is_none() {
            return Ordering::Equal;
        }
        let (x, y) = (part(x), part(y));
        let order = x.len().cmp(&y.len()).then_with(|| x.cmp(y));
        if order != Ordering::Equal {
            return order;
        }
    }
}

/// The caller must verify the exact binary against its trusted SHA-256
/// before providing the result. The desktop app has no such workflow.
#[derive(Debug, Default, Clone, Copy)]
pub struct Preconditions {
    pub confirmed: bool,
    pub hash_verified: bool,
    pub wired: bool,
}
impl Preconditions {
    pub fn check(self, content: &Content) -> Result<(), &'static str> {
        if !self.confirmed {
            return Err("explicit confirmation required");
        }
        if !self.hash_verified {
            return Err("unverified binary");
        }
        if !self.wired
            && content
                .rules
                .blockers
                .iter()
                .any(|b| b == "BLOCKER_CONNECT_USB")
        {
            return Err("wired connection required");
        }
        Ok(())
    }
}
/// Upstream's transport abstraction only. No device commands are inferred.
pub trait Bootloader {
    fn enter(&mut self) -> Result<(), String>;
    fn erase(&mut self) -> Result<(), String>;
    fn write_block(&mut self, offset: usize, bytes: &[u8]) -> Result<(), String>;
    fn await_complete(&mut self) -> Result<(), String>;
}
pub fn stream<T: Bootloader>(
    sink: &mut T,
    content: &Content,
    data: &[u8],
    checks: Preconditions,
    block_size: usize,
    mut progress: impl FnMut(usize, usize),
) -> Result<(), String> {
    checks.check(content)?;
    if block_size == 0 || data.is_empty() {
        return Err("empty firmware or zero block size".into());
    }
    sink.enter()?;
    sink.erase()?;
    let mut offset = 0;
    for block in data.chunks(block_size) {
        sink.write_block(offset, block)?;
        offset += block.len();
        progress(offset, data.len());
    }
    sink.await_complete()
}
