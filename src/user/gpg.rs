use crate::{artifact::pinentry::Pinentry, file::FileCreate, get_output_path};
use anyhow::Result;
use vorpal_artifacts::artifact::{gpg::Gpg, libassuan::Libassuan, libgpg_error::LibgpgError};
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let libgpg_error = LibgpgError::new().build(context).await?;
    let libassuan = Libassuan::new()
        .with_libgpg_error(&libgpg_error)
        .build(context)
        .await?;
    let gpg = Gpg::new()
        .with_libgpg_error(&libgpg_error)
        .with_libassuan(&libassuan)
        .build(context)
        .await?;
    let pinentry = Pinentry::new()
        .with_libgpg_error(&libgpg_error)
        .with_libassuan(&libassuan)
        .build(context)
        .await?;

    let gpg_agent_conf = format!(
        "default-cache-ttl 31536000\nmax-cache-ttl 31536000\npinentry-program {}/bin/pinentry-tty\n",
        get_output_path("library", &pinentry)
    );
    let config = FileCreate::new("gpg-agent-conf", systems, &gpg_agent_conf)
        .with_artifacts(vec![pinentry.clone()])
        .build(context)
        .await?;

    let symlinks = vec![
        (
            format!("{}/bin/gpg", get_env_key(&gpg)),
            "${HOME}/.vorpal/bin/gpg".to_string(),
        ),
        (
            format!("{}/bin/gpg-agent", get_env_key(&gpg)),
            "${HOME}/.vorpal/bin/gpg-agent".to_string(),
        ),
        (
            format!("{}/bin/gpgconf", get_env_key(&gpg)),
            "${HOME}/.vorpal/bin/gpgconf".to_string(),
        ),
        (
            format!("{}/bin/gpg-connect-agent", get_env_key(&gpg)),
            "${HOME}/.vorpal/bin/gpg-connect-agent".to_string(),
        ),
        (
            format!("{}/bin/pinentry-tty", get_env_key(&pinentry)),
            "${HOME}/.vorpal/bin/pinentry-tty".to_string(),
        ),
        (
            format!("{}/gpg-agent-conf", get_env_key(&config)),
            "${HOME}/.gnupg/gpg-agent.conf".to_string(),
        ),
    ];

    Ok((vec![gpg, pinentry, config], symlinks))
}
