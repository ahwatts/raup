use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

fn release_url(version: Option<&str>) -> String {
    match version {
        Some(v) => format!("https://api.github.com/repos/rust-lang/rust-analyzer/releases/tags/{}", v),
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
    dbg!(&release);
    let asset = find_asset(target, &release);
    dbg!(&asset);
    Ok(())
}
