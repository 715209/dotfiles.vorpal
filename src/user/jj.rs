use crate::file::FileCreate;
use anyhow::Result;
use vorpal_artifacts::artifact::jj::Jj;
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let jj = Jj::new().build(context).await?;
    let config = FileCreate::new(
        "jj-config",
        systems,
        "[signing]\nbackend = \"gpg\"\nbehavior = \"own\"\nkey = \"D9F8E1599A98B06E\"\n\n[ui]\ndefault-command = \"log\"\npager = \"less -FRX\"\n\n[user]\nemail = \"brian@715209.net\"\nname = \"Brian Spit\"\n",
    )
    .build(context)
    .await?;

    let symlinks = vec![
        (
            format!("{}/bin/jj", get_env_key(&jj)),
            "${HOME}/.vorpal/bin/jj".to_string(),
        ),
        (
            format!("{}/jj-config", get_env_key(&config)),
            "${HOME}/.config/jj/config.toml".to_string(),
        ),
    ];

    Ok((vec![jj, config], symlinks))
}
