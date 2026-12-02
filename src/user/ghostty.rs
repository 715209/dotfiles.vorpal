use crate::file::FileCreate;
use anyhow::Result;
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let config = FileCreate::new(
        "ghostty-config",
        systems,
        "background = 000000\nfont-family = Hack\nfont-size = 14\ngtk-titlebar = false\n",
    )
    .build(context)
    .await?;

    let symlinks = vec![(
        format!("{}/ghostty-config", get_env_key(&config)),
        "${HOME}/.config/ghostty/config".to_string(),
    )];

    Ok((vec![config], symlinks))
}
