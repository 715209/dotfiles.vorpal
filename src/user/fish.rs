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
        r#"if test -f $HOME/.vorpal/bin/vorpal-activate-shell
    for line in (bash -c 'comm -13 <(env | sort) <(source "$HOME/.vorpal/bin/vorpal-activate-shell" >/dev/null 2>&1; env | sort)' 2>/dev/null)
        set -l kv (string split -m1 = -- $line)
        if test (count $kv) -eq 2; and test "$kv[1]" != _
            set -gx $kv[1] $kv[2]
        end
    end
end
set -gx EDITOR nvim
if isatty
    set -gx GPG_TTY (tty)
end
"#,
    )
    .build(context)
    .await?;

    let symlinks = vec![(
        format!("{}/fish-vorpal-conf", get_env_key(&config)),
        "${HOME}/.config/fish/conf.d/vorpal.fish".to_string(),
    )];

    Ok((vec![config], symlinks))
}
