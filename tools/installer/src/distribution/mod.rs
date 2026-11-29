pub(crate) mod archive;
use anyhow::{Result, ensure};
use reqwest::blocking::Client;
use std::io::Read;

pub(crate) const REPO: &str = "devsepnine/hibi_ai";
pub(crate) const PUBLIC_KEY: &str = include_str!("../../assets/update.pub");

pub(crate) fn fetch(client: &Client, url: &str, limit: u64) -> Result<Vec<u8>> {
    let mut response = client.get(url).send()?.error_for_status()?;
    ensure!(
        response.content_length().unwrap_or(0) <= limit,
        "Download exceeds size limit"
    );
    let mut bytes = Vec::new();
    (&mut response).take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "Download exceeds size limit");
    Ok(bytes)
}
