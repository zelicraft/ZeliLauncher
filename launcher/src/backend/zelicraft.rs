//! Zelicraft's Play, start to end: the newest game build from the public GitHub releases of
//! [`REPO`], prepared from Mojang's public files, started as the selected offline profile.
use super::*;
use crate::i18n::{tr, trf};

/// The repository whose releases hold the game builds (`horizon-windows-x64.zip`, ... as
/// [`PLATFORMS`] names them). A release's tag is the version's folder name.
pub const REPO: &str = "Zelicraft/ZeliLauncher";

/// The newest release (not a draft or pre-release) with this system's game build, pinned at the
/// SHA-256 GitHub lists for it.
// ponytail: GitHub's digest over HTTPS is the only check; sign the builds if the repo is ever shared.
fn latest() -> Result<Pinned, String> {
    let name = ASSET.ok_or_else(|| tr("Zelicraft has no game build for this system."))?;
    let api = format!("https://api.github.com/repos/{REPO}/releases?per_page=20");
    let releases: serde_json::Value = crate::dist::open(&api)?
        .ok_or_else(|| trf("{repo} has no releases.", &[("repo", REPO)]))?
        .into_json()
        .map_err(|e| format!("{api}: {e}"))?;
    pick(&releases, name)
}

fn pick(releases: &serde_json::Value, name: &str) -> Result<Pinned, String> {
    let flag = |r: &serde_json::Value, key: &str| r[key].as_bool().unwrap_or(false);
    releases
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| !flag(r, "draft") && !flag(r, "prerelease"))
        .find_map(|r| {
            let tag = r["tag_name"].as_str().filter(|t| safe_tag(t))?;
            let asset = r["assets"].as_array()?.iter().find(|a| a["name"] == name)?;
            Some(Pinned {
                bases: vec![format!(
                    "https://github.com/{REPO}/releases/download/{{tag}}/{{file}}"
                )],
                tag: tag.to_owned(),
                name: name.to_owned(),
                sha256: asset["digest"]
                    .as_str()?
                    .strip_prefix("sha256:")?
                    .to_owned(),
                size: asset["size"].as_u64(),
            })
        })
        .ok_or_else(|| trf("No release of {repo} has {file}.", &[("repo", REPO), ("file", name)]))
}

/// A tag that names one folder: letters, digits, `.`, `-` and `_`, never `.` or `..`.
fn safe_tag(tag: &str) -> bool {
    !tag.is_empty()
        && !tag.starts_with('.')
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// The newest build, downloaded first when GitHub has one not installed yet. Without GitHub (no
/// network, rate limit) the newest one already installed plays.
pub fn install_latest(progress: impl Fn(f32), log: &dyn Fn(String)) -> Result<String, String> {
    match latest() {
        Ok(pinned) => {
            let tag = pinned.tag.clone();
            if !is_installed(&tag) {
                log(trf("Downloading {version}", &[("version", &tag)]));
                let arch = selected_game_architecture(&Settings::load());
                install_as(&tag, &pinned, arch, progress)?;
            }
            Ok(tag)
        }
        Err(e) => installed()
            .into_iter()
            .max_by(|a, b| compare_versions(a, b))
            .ok_or(e),
    }
}

/// `tag`'s resources, prepared from Mojang's public files (the offline profile downloads them)
/// unless they already are.
fn prepare(tag: &str, log: &dyn Fn(String)) -> Result<(), String> {
    let base = prepared_in(tag);
    if check_prepared(&base) {
        return Ok(());
    }
    log(tr("Preparing the game's files").into());
    let own = data_dir().join("minecraft");
    let (preparer, minecraft) = preparer(&base, &own, MinecraftFrom::Mojang, log)?;
    sounds(&base, &minecraft, log);
    match preparer {
        Preparer::InProcess(options) => prepare_in_process(&options, log)?,
        Preparer::Process(mut cmd) => {
            let out = cmd.output().map_err(|e| e.to_string())?;
            for line in String::from_utf8_lossy(&out.stderr).lines() {
                log(line.to_owned());
            }
            if !out.status.success() {
                return Err(trf(
                    "The preparation failed ({status}).",
                    &[("status", &out.status.to_string())],
                ));
            }
        }
    }
    if check_prepared(&base) {
        Ok(())
    } else {
        Err(tr("The preparation ended, but the game's files are not ready.").into())
    }
}

/// The game's command: [`install_latest`], [`prepare`], then the client as the offline profile,
/// joining `server` once it starts.
pub fn game(
    server: Option<&str>,
    progress: impl Fn(f32),
    log: &dyn Fn(String),
) -> Result<Command, String> {
    let tag = install_latest(progress, log)?;
    prepare(&tag, log)?;
    let mut cmd = client(&tag)?;
    if let Some(server) = server {
        cmd.arg("--server").arg(server);
    }
    let launch = Default::default();
    crate::jars::prepare_launch(&mut cmd, &launch, crate::jars::Permission::headless(true))
        .map_err(|e| e.to_string())?;
    crate::launch::wrap(cmd, &launch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_newest_release_with_the_build_and_a_safe_tag() {
        let releases = serde_json::json!([
            {"tag_name": "v0.3.0", "draft": true, "prerelease": false,
             "assets": [{"name": "g.zip", "size": 1, "digest": "sha256:aa"}]},
            {"tag_name": "../evil", "draft": false, "prerelease": false,
             "assets": [{"name": "g.zip", "size": 1, "digest": "sha256:bb"}]},
            {"tag_name": "v0.2.0", "draft": false, "prerelease": false,
             "assets": [{"name": "other.zip", "size": 1, "digest": "sha256:cc"}]},
            {"tag_name": "v0.1.0", "draft": false, "prerelease": false,
             "assets": [{"name": "g.zip", "size": 7, "digest": "sha256:dd"}]},
        ]);
        let pinned = pick(&releases, "g.zip").unwrap();
        assert_eq!((pinned.tag.as_str(), pinned.sha256.as_str()), ("v0.1.0", "dd"));
        assert_eq!(pinned.size, Some(7));
        assert!(pick(&releases, "missing.zip").is_err());
    }
}
