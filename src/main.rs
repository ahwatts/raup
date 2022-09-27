use flate2::read::GzDecoder;
use serde::Deserialize;

use std::io::Read;

#[derive(Debug, Deserialize)]
struct Release {
    // tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    size: usize,
    browser_download_url: String,
}

fn release_url(version: Option<&str>) -> String {
    match version {
        Some(v) => format!(
            "https://api.github.com/repos/rust-lang/rust-analyzer/releases/tags/{}",
            v
        ),
        None => "https://api.github.com/repos/rust-lang/rust-analyzer/releases/latest".to_owned(),
    }
}

fn retrieve_release(version: Option<&str>) -> Result<Release, Box<dyn std::error::Error>> {
    Ok(ureq::get(&release_url(version))
        .call()?
        .into_json::<Release>()?)
}

fn find_asset<'a>(target: &str, release: &'a Release) -> Option<&'a ReleaseAsset> {
    let asset_name = format!("rust-analyzer-{}.gz", target);
    release.assets.iter().find(|a| a.name == asset_name)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let target = env!("RAUP_TARGET");
    let release = retrieve_release(None)?;
    let asset = find_asset(target, &release).ok_or("No asset found")?;
    dbg!(asset);

    let mut asset_bytes = Vec::with_capacity(asset.size);
    let asset_resp = ureq::get(&asset.browser_download_url).call()?;
    let content_length: usize =
        str::parse(asset_resp.header("Content-Length").unwrap_or_default())?;
    if content_length != asset.size {
        return Err(format!(
            "Unexpected size for asset: expected {:?}, got {:?}",
            asset.size, content_length
        )
        .into());
    }
    asset_resp.into_reader().read_to_end(&mut asset_bytes)?;
    dbg!(asset_bytes.len());

    let mut binary_bytes = Vec::new();
    let mut decoder = GzDecoder::new(asset_bytes.as_slice());
    decoder.read_to_end(&mut binary_bytes)?;

    dbg!(binary_bytes.len());

    Ok(())
}
