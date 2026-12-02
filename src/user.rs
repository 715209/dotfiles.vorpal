use anyhow::{bail, Result};
use std::collections::BTreeSet;
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact, context::ConfigContext};

mod discord;
mod firefox;
mod fish;
mod ghostty;
mod git;
mod gpg;
mod gui;
mod gui_app;
mod jj;
mod neovim;
mod tools;
mod vscode;

pub struct UserEnvironment {
    name: String,
    systems: Vec<ArtifactSystem>,
}

fn duplicate_symlink_targets(symlinks: &[(String, String)]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut duplicates = BTreeSet::new();

    for (_, target) in symlinks {
        if !seen.insert(target) {
            duplicates.insert(target.clone());
        }
    }

    duplicates.into_iter().collect()
}

impl UserEnvironment {
    pub fn new(name: &str, systems: Vec<ArtifactSystem>) -> Self {
        Self {
            name: name.to_string(),
            systems,
        }
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let git = git::build(context, self.systems.clone()).await?;
        let jj = jj::build(context, self.systems.clone()).await?;
        let gpg = gpg::build(context, self.systems.clone()).await?;
        let fish = fish::build(context, self.systems.clone()).await?;
        let ghostty = ghostty::build(context, self.systems.clone()).await?;
        let neovim = neovim::build(context, self.systems.clone()).await?;
        let tools = tools::build(context).await?;
        let gui = gui::build(context).await?;

        let artifacts: Vec<String> = git
            .0
            .into_iter()
            .chain(jj.0)
            .chain(gpg.0)
            .chain(fish.0)
            .chain(ghostty.0)
            .chain(neovim.0)
            .chain(tools.0)
            .chain(gui.0)
            .collect();

        let symlinks_chain: Vec<(String, String)> = git
            .1
            .into_iter()
            .chain(jj.1)
            .chain(gpg.1)
            .chain(fish.1)
            .chain(ghostty.1)
            .chain(neovim.1)
            .chain(tools.1)
            .chain(gui.1)
            .collect();

        let duplicates = duplicate_symlink_targets(&symlinks_chain);

        if !duplicates.is_empty() {
            bail!(
                "activation would abort: more than one artifact links {}",
                duplicates.join(", ")
            );
        }

        let symlinks: Vec<(&str, &str)> = symlinks_chain
            .iter()
            .map(|(source, target)| (source.as_str(), target.as_str()))
            .collect();
        let environments = ["EDITOR=nvim", "PATH=${HOME}/.vorpal/bin:${PATH}"];

        artifact::UserEnvironment::new(&self.name, self.systems)
            .with_artifacts(artifacts)
            .with_environments(environments.into_iter().map(str::to_string).collect())
            .with_symlinks(symlinks)
            .build(context)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::duplicate_symlink_targets;

    fn symlinks(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(source, target)| (source.to_string(), target.to_string()))
            .collect()
    }

    #[test]
    fn distinct_targets_are_not_duplicates() {
        let links = symlinks(&[
            ("/store/output/user/aaa", "${HOME}/.config/git/config"),
            ("/store/output/user/bbb", "${HOME}/.config/jj/config.toml"),
            ("/store/output/user/ccc/bin", "${HOME}/.vorpal/bin"),
        ]);

        assert!(duplicate_symlink_targets(&links).is_empty());
    }

    #[test]
    fn two_artifacts_claiming_one_target_are_reported() {
        let links = symlinks(&[
            ("/store/output/user/aaa", "${HOME}/.config/git/config"),
            ("/store/output/user/bbb", "${HOME}/.config/git/config"),
        ]);

        assert_eq!(
            duplicate_symlink_targets(&links),
            vec!["${HOME}/.config/git/config".to_string()]
        );
    }

    #[test]
    fn a_repeated_target_is_reported_once_however_many_claim_it() {
        let links = symlinks(&[
            ("/store/output/user/aaa", "${HOME}/.config/jj/config.toml"),
            ("/store/output/user/bbb", "${HOME}/.config/jj/config.toml"),
            ("/store/output/user/ccc", "${HOME}/.config/jj/config.toml"),
        ]);

        assert_eq!(
            duplicate_symlink_targets(&links),
            vec!["${HOME}/.config/jj/config.toml".to_string()]
        );
    }

    #[test]
    fn several_collisions_are_reported_in_sorted_order() {
        let links = symlinks(&[
            ("/store/output/user/aaa", "${HOME}/.config/jj/config.toml"),
            ("/store/output/user/bbb", "${HOME}/.config/git/config"),
            ("/store/output/user/ccc", "${HOME}/.config/jj/config.toml"),
            ("/store/output/user/ddd", "${HOME}/.config/git/config"),
        ]);

        assert_eq!(
            duplicate_symlink_targets(&links),
            vec![
                "${HOME}/.config/git/config".to_string(),
                "${HOME}/.config/jj/config.toml".to_string(),
            ]
        );
    }

    #[test]
    fn one_artifact_linked_to_two_destinations_is_allowed() {
        let links = symlinks(&[
            ("/store/output/user/aaa/bin", "${HOME}/.vorpal/bin/a"),
            (
                "/store/output/user/aaa/config",
                "${HOME}/.config/app/config",
            ),
        ]);

        assert!(duplicate_symlink_targets(&links).is_empty());
    }
}
