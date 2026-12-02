use crate::file::FileCreate;
use anyhow::Result;
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let config = FileCreate::new(
        "fish-vorpal-conf",
        systems,
        "if test -f $HOME/.vorpal/bin/vorpal-activate-shell\n    set -l vorpal_path (bash -c 'source \"$HOME/.vorpal/bin/vorpal-activate-shell\" >/dev/null 2>&1; printf %s \"$PATH\"')\n    set -gx PATH (string split : -- $vorpal_path)\nend\nset -gx EDITOR nvim\nif isatty\n    set -gx GPG_TTY (tty)\nend\n",
    )
    .build(context)
    .await?;

    let symlinks = vec![(
        format!("{}/fish-vorpal-conf", get_env_key(&config)),
        "${HOME}/.config/fish/conf.d/vorpal.fish".to_string(),
    )];

    Ok((vec![config], symlinks))
}
