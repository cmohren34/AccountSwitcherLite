//! The only thing this app asks GitHub: Deceive's release list, once each time the player chooses a
//! Deceive program. There is no updater.

use std::fmt;
use std::path::Path;

use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

use crate::fileversion::VersionInfo;
use crate::http;

/// Deceive's release list (it has far fewer than 100 releases).
const DECEIVE_RELEASES: &str = "/repos/molenzwiebel/Deceive/releases?per_page=100";
/// The most the release list may be (it is about 130 KB).
const MAX_RELEASES: u64 = 2 * 1024 * 1024;

/// Deceive's release list as GitHub's API gives it. Redirects count as failures.
pub fn deceive_releases() -> Result<Vec<u8>, http::Error> {
    let request = http::Request {
        host: "api.github.com",
        port: 443,
        path: DECEIVE_RELEASES,
        headers: "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
        tls: http::Tls::Checked,
        limit: MAX_RELEASES,
    };
    let answer = http::Session::new("AccountSwitcherLite", true)?.get(&request)?;
    if answer.status == 200 {
        Ok(answer.body)
    } else {
        Err(http::Error::Offline)
    }
}

pub fn sha256(data: &[u8]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) }.ok().ok()?;
    Some(out)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u16, pub u16, pub u16);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The file version in an executable's version resource.
pub fn file_version(path: &Path) -> Option<Version> {
    let (major, minor, build) = VersionInfo::read(path)?.file_version()?;
    Some(Version(major, minor, build))
}
