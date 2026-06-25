use flate2::bufread::GzDecoder;
use serde::Deserialize;
use zip::ZipArchive;

use std::{
    env,
    ffi::OsStr,
    fs::{self, OpenOptions},
    io::{self, Cursor, Read, Write},
    process::Command,
};

#[cfg(unix)]
use std::os::unix::prelude::OpenOptionsExt;

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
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
    #[cfg(windows)]
    let asset_name = format!("rust-analyzer-{}.zip", target);

    #[cfg(unix)]
    let asset_name = format!("rust-analyzer-{}.gz", target);
    release.assets.iter().find(|a| a.name == asset_name)
}

#[allow(dead_code)]
fn extract_from_zip(buf: &[u8]) -> Vec<u8> {
    let mut zip = ZipArchive::new(Cursor::new(buf)).unwrap();
    let mut entry = zip.by_name("rust-analyzer.exe").expect("No rust-analyzer.exe in zip file");
    let mut output = Vec::new();
    io::copy(&mut entry, &mut output).unwrap();    
    output
}

fn print_rust_analyzer_version(binary_path: impl AsRef<OsStr>) {
    let output = Command::new(binary_path)
        .arg("--version")
        .output()
        .expect("Unable to run rust-analyzer to print its version");
    dbg!(output);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let target = env!("RAUP_TARGET");
    let release = retrieve_release(None)?;
    dbg!(&release.tag_name);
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

    #[cfg(windows)]
    let binary_bytes = extract_from_zip(&asset_bytes);

    #[cfg(unix)]
    let binary_bytes = {
        let mut decoder = GzDecoder::new(&asset_bytes[..]);
        let mut bb = Vec::new();
        decoder.read_to_end(&mut bb).unwrap();
        bb
    };

    dbg!(binary_bytes.len());

    let home = env::home_dir().unwrap();

    #[allow(unused_mut)]
    let mut binary_path = home.join(".local").join("bin").join("rust-analyzer");
    #[allow(unused_mut)]
    let mut new_binary_path = home.join(".local").join("bin").join("rust-analyzer-new");

    #[cfg(windows)]
    {
        binary_path = binary_path.set_extension("exe");
        new_binary_path = new_binary_path.set_extension("exe");
    }

    let mut open_opts = OpenOptions::new();
    open_opts.create(true).write(true).truncate(true);

    #[cfg(unix)]
    open_opts.mode(0o755);

    if fs::exists(&binary_path).unwrap() {
        print_rust_analyzer_version(&binary_path);
    }
    
    println!("Writing to {:?}", new_binary_path);
    {
        let mut f = open_opts.open(&new_binary_path)?;
        f.write_all(&binary_bytes)?;
        fs::write(&new_binary_path, binary_bytes)?;
    }
    println!("Done writing to {:?}", new_binary_path);
    print_rust_analyzer_version(&new_binary_path);
    fs::rename(new_binary_path, binary_path)?;

    Ok(())
}
