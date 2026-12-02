use crate::file::FileCreate;
use anyhow::Result;
use vorpal_sdk::{
    api::artifact::ArtifactSystem,
    artifact::{get_env_key, git::Git},
    context::ConfigContext,
};

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let git = Git::new().build(context).await?;
    let config = FileCreate::new(
        "git-config",
        systems,
        "[branch]\n\tautosetuprebase = \"always\"\n[color]\n\tui = true\n[commit]\n\tgpgSign = true\n[core]\n\taskPass = \"\"\n[credential]\n\thelper = \"store\"\n[init]\n\tdefaultBranch = \"main\"\n[tag]\n\tgpgSign = true\n[user]\n\temail = \"brian@715209.net\"\n\tname = \"Brian Spit\"\n\tsigningKey = \"D9F8E1599A98B06E\"\n",
    )
    .build(context)
    .await?;

    let symlinks = vec![
        (
            format!("{}/bin/git", get_env_key(&git)),
            "${HOME}/.vorpal/bin/git".to_string(),
        ),
        (
            format!("{}/git-config", get_env_key(&config)),
            "${HOME}/.config/git/config".to_string(),
        ),
    ];
    Ok((vec![git, config], symlinks))
}
