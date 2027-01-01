//! Desktop updates. The webview never supplies a URL, a signature or installer bytes.

use super::{commands::CommandResponse, AuthManager};
use serde::Serialize;
use std::{sync::Arc, time::Duration};
use tauri::{utils::config::BundleType, AppHandle, Emitter, State};
use tauri_plugin_updater::{Update, UpdaterBuilder, UpdaterExt};
use tokio::sync::Mutex;

const BUSY: &str = "An update operation is already running.";
const INVALID: &str = "The release does not contain a valid update for this installation.";

#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    version: Option<String>,
    notes: Option<String>,
}

fn valid_asset(version: &str, url: &str, bundle: Option<BundleType>) -> bool {
    let prefix = format!("https://github.com/cyberelf/vult/releases/download/v{version}/");
    let Some(file) = url.strip_prefix(&prefix) else {
        return false;
    };
    if file.is_empty()
        || !file
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return false;
    }
    match bundle {
        Some(BundleType::Msi) => file.ends_with(".msi"),
        Some(BundleType::Nsis) => file.ends_with("-setup.exe"),
        Some(BundleType::App) => file.ends_with(".app.tar.gz"),
        Some(BundleType::Deb) => file.ends_with(".deb"),
        Some(BundleType::Rpm) => file.ends_with(".rpm"),
        Some(BundleType::AppImage) => {
            file.ends_with(".AppImage") || file.ends_with(".AppImage.tar.gz")
        }
        _ => false,
    }
}

fn stable_updates(builder: UpdaterBuilder) -> UpdaterBuilder {
    builder
        .timeout(Duration::from_secs(15))
        .version_comparator(|current, release| {
            release.version.pre.is_empty()
                && release.version.build.is_empty()
                && release.version > current
        })
}

#[tauri::command]
pub async fn check_app_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<CommandResponse<UpdateInfo>, String> {
    let mut slot = pending.0.try_lock().map_err(|_| BUSY)?;
    *slot = None;
    let updater = stable_updates(app.updater_builder())
        .build()
        .map_err(|_| "Could not initialize the updater.")?;
    let Some(mut update) = updater.check().await.map_err(|err| match err {
        tauri_plugin_updater::Error::ReleaseNotFound => {
            "The latest GitHub release has no available update manifest."
        }
        tauri_plugin_updater::Error::TargetsNotFound(_) => INVALID,
        _ => "Could not check GitHub Releases. Check your connection and try again.",
    })?
    else {
        return Ok(CommandResponse::success(UpdateInfo {
            version: None,
            notes: None,
        }));
    };
    if update.signature.is_empty()
        || !valid_asset(
            &update.version,
            update.download_url.as_str(),
            tauri::utils::platform::bundle_type(),
        )
    {
        return Err(INVALID.into());
    }
    let info = UpdateInfo {
        version: Some(update.version.clone()),
        notes: update
            .body
            .as_deref()
            .map(|body| body.chars().take(4000).collect()),
    };
    update.timeout = Some(Duration::from_secs(180));
    *slot = Some(update);
    Ok(CommandResponse::success(info))
}

#[tauri::command]
pub async fn install_app_update(
    version: String,
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
    auth: State<'_, Arc<AuthManager>>,
) -> Result<CommandResponse<bool>, String> {
    let mut slot = pending.0.try_lock().map_err(|_| BUSY)?;
    let update = slot
        .as_ref()
        .filter(|offer| offer.version == version)
        .ok_or("The update offer expired. Check for updates again.")?;
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| "Could not download or verify the update. Nothing was installed.")?;

    // Windows may exit immediately when the installer starts. Lock before handing off.
    auth.lock()
        .await
        .map_err(|_| "Could not lock the vault. Update cancelled.")?;
    let _transition = auth.begin_transition().await;
    if auth.is_unlocked().await {
        return Err("Vault reopened. Update cancelled.".into());
    }
    let _ = app.emit("vault_locked", ());
    update
        .install(bytes)
        .map_err(|_| "Could not start the installer. The vault is locked.")?;
    *slot = None;
    app.request_restart();
    Ok(CommandResponse::success(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn app() -> tauri::App<tauri::test::MockRuntime> {
        let mut context = tauri::test::mock_context(tauri::test::noop_assets());
        let config: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        assert_eq!(config["plugins"]["updater"]["requireSignedVersion"], true);
        assert_eq!(
            config["plugins"]["updater"]["endpoints"],
            json!(["https://github.com/cyberelf/vult/releases/latest/download/latest.json"])
        );
        context.config_mut().plugins = serde_json::from_value(config["plugins"].clone()).unwrap();
        tauri::test::mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(context)
            .unwrap()
    }

    #[test]
    fn only_newer_stable_releases_with_a_matching_target_are_offered() {
        let app = app();
        let updater = stable_updates(app.updater_builder())
            .target("windows-x86_64-msi")
            .build()
            .unwrap();
        let mut feed = json!({"version":"0.0.1","platforms":{
            "windows-x86_64-msi":{"url":"https://github.com/cyberelf/vult/releases/download/v1.0.0/test.msi","signature":"invalid"}
        }});
        let current = app.package_info().version.to_string();
        for version in ["0.0.1", &current, "3.0.0-rc.1", "3.0.0+test"] {
            feed["version"] = json!(version);
            assert!(updater.restore_update(feed.clone()).unwrap().is_none());
        }
        feed["version"] = json!("1.0.0");
        let offered = updater.restore_update(feed.clone()).unwrap().unwrap();
        assert!(offered.verify(b"unsigned").is_err());
        feed["platforms"] = json!({});
        assert!(updater.restore_update(feed).is_err());
    }

    // Invoked by scripts/build-windows-release.ps1 with actual signed installer bytes.
    #[test]
    #[ignore = "requires locally built release assets"]
    fn verify_windows_release() {
        let app = app();
        let dir = std::path::PathBuf::from(std::env::var_os("VULT_RELEASE_DIR").unwrap());
        let manifest: Value =
            serde_json::from_slice(&std::fs::read(dir.join("latest.json")).unwrap()).unwrap();
        assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
        for (target, bundle) in [
            ("windows-x86_64-msi", BundleType::Msi),
            ("windows-x86_64-nsis", BundleType::Nsis),
        ] {
            let updater = stable_updates(app.updater_builder())
                .target(target)
                .build()
                .unwrap();
            let update = updater.restore_update(manifest.clone()).unwrap().unwrap();
            assert!(valid_asset(
                &update.version,
                update.download_url.as_str(),
                Some(bundle)
            ));
            let name = update
                .download_url
                .path_segments()
                .unwrap()
                .next_back()
                .unwrap();
            let mut bytes = std::fs::read(dir.join(name)).unwrap();
            update.verify(&bytes).unwrap();
            let mut changed = manifest.clone();
            changed["version"] = json!("9999.0.0");
            let mismatch = updater.restore_update(changed).unwrap().unwrap();
            assert!(matches!(
                mismatch.verify(&bytes),
                Err(tauri_plugin_updater::Error::SignedVersionMismatch { .. })
            ));
            bytes[0] ^= 1;
            assert!(update.verify(&bytes).is_err());
        }
    }

    #[test]
    fn restricts_github_assets_to_the_offered_version_and_installer() {
        let base = "https://github.com/cyberelf/vult/releases/download/v1.2.3";
        let msi = format!("{base}/Vult_1.2.3_x64_en-US.msi");
        let nsis = format!("{base}/Vult_1.2.3_x64-setup.exe");
        assert!(valid_asset("1.2.3", &msi, Some(BundleType::Msi)));
        assert!(valid_asset("1.2.3", &nsis, Some(BundleType::Nsis)));
        assert!(!valid_asset("1.2.3", &msi, Some(BundleType::Nsis)));
        assert!(!valid_asset("1.2.3", &nsis, Some(BundleType::Msi)));
        assert!(!valid_asset("1.2.4", &msi, Some(BundleType::Msi)));
        assert!(!valid_asset("1.2.3", &msi, None));
        for url in [
            msi.replace("https:", "http:"),
            msi.replace("cyberelf", "other"),
            format!("{base}/../other.msi"),
            format!("{msi}?file=other.msi"),
        ] {
            assert!(!valid_asset("1.2.3", &url, Some(BundleType::Msi)));
        }
    }
}
