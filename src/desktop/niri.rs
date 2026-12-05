use crate::file::FileCreate;
use anyhow::Result;
use vorpal_artifacts::artifact::{alacritty::Alacritty, niri::Niri};
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

const CONFIG_KDL: &str = include_str!("config.kdl");

// User unit overriding the NixOS-provided one: a unit with the same name in
// `~/.config/systemd/user` takes precedence over `/etc/systemd/user`, whose
// `ExecStart` hardcodes the nixpkgs binary. `%h` cannot be used for the
// executable path, so this tracks the stable activation symlink instead of a
// store digest, which would change on every rebuild.
const NIRI_SERVICE: &str = "\
[Unit]
Description=A scrollable-tiling Wayland compositor
BindsTo=graphical-session.target
Before=graphical-session.target
Wants=graphical-session-pre.target
After=graphical-session-pre.target

Wants=xdg-desktop-autostart.target
Before=xdg-desktop-autostart.target

[Service]
Slice=session.slice
Type=notify
ExecStart=/home/seven/.vorpal/bin/niri --session
";

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let niri = Niri::new().build(context).await?;
    let alacritty = Alacritty::new().build(context).await?;
    let config = FileCreate::new("niri-config", systems.clone(), CONFIG_KDL)
        .build(context)
        .await?;
    let service = FileCreate::new("niri-service", systems, NIRI_SERVICE)
        .build(context)
        .await?;

    let symlinks = vec![
        (
            format!("{}/bin/niri", get_env_key(&niri)),
            "${HOME}/.vorpal/bin/niri".to_string(),
        ),
        (
            format!("{}/bin/niri-session", get_env_key(&niri)),
            "${HOME}/.vorpal/bin/niri-session".to_string(),
        ),
        (
            format!("{}/bin/alacritty", get_env_key(&alacritty)),
            "${HOME}/.vorpal/bin/alacritty".to_string(),
        ),
        (
            format!("{}/niri-config", get_env_key(&config)),
            "${HOME}/.config/niri/config.kdl".to_string(),
        ),
        (
            format!("{}/niri-service", get_env_key(&service)),
            "${HOME}/.config/systemd/user/niri.service".to_string(),
        ),
    ];

    Ok((vec![niri, alacritty, config, service], symlinks))
}
