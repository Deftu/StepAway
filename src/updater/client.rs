//! Finding and downloading releases. Everything here blocks.

use anyhow::{Context, Result};
use cargo_packager_updater::{
    Config, Update, UpdaterBuilder, WindowsConfig, WindowsUpdateInstallMode, semver::Version,
};
use std::cell::Cell;
use std::time::Duration;

const ENDPOINT: &str = "https://github.com/Deftu/StepAway/releases/latest/download/latest.json";
/// Packages that were not signed with the matching private key are refused.
const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDY3RkREQzBBN0FBNUI4QwpSV1NNVzZxbndOMS9CczhaK250OWRRZUxod3dEQXUweStLNVhEbE0wYWFWYjBWMlBVUW1JTDUyYgo=";
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);

/// Looks up `target` in the update manifest and returns its package if that is newer.
pub fn find_update(target: String) -> Result<Option<Update>> {
    let config = Config {
        endpoints: vec![ENDPOINT.parse()?],
        pubkey: PUBLIC_KEY.into(),
        windows: Some(WindowsConfig {
            installer_args: None,
            install_mode: Some(WindowsUpdateInstallMode::Passive),
        }),
    };

    let update = UpdaterBuilder::new(Version::parse(env!("CARGO_PKG_VERSION"))?, config)
        .target(target)
        .timeout(CHECK_TIMEOUT)
        .build()?
        .check()?;

    // The timeout covers a whole request, which is too short for downloading a package.
    Ok(update.map(|update| Update {
        timeout: None,
        ..update
    }))
}

/// Downloads and verifies the package. Reports the percentage each time it changes, or `None` when
/// the server does not send a content length.
pub fn download(update: &Update, on_progress: impl Fn(Option<u8>)) -> Result<Vec<u8>> {
    let downloaded = Cell::new(0);
    let last_percent = Cell::new(Some(0));

    update
        .download_extended(
            |chunk_size, total| {
                downloaded.set(downloaded.get() + chunk_size as u64);
                let percent = total
                    .filter(|total| *total > 0)
                    .map(|total| (downloaded.get() * 100 / total).min(100) as u8);
                if last_percent.replace(percent) != percent {
                    on_progress(percent);
                }
            },
            || {},
        )
        .context("failed to download the update")
}
