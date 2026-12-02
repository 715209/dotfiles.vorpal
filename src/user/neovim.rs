use crate::file::FileCreate;
use crate::{artifact::nvim_lspconfig::NvimLspconfig, artifact::nvim_treesitter::NvimTreesitter};
use anyhow::Result;
use vorpal_artifacts::artifact::neovim::Neovim as NeovimArtifact;
use vorpal_sdk::{api::artifact::ArtifactSystem, artifact::get_env_key, context::ConfigContext};

const INIT_LUA: &str = concat!(
    include_str!("neovim/colors.lua"),
    include_str!("neovim/remap.lua"),
    include_str!("neovim/set.lua"),
    include_str!("neovim/plugins/lsp.lua")
);

pub async fn build(
    context: &mut ConfigContext,
    systems: Vec<ArtifactSystem>,
) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let neovim = NeovimArtifact::new().build(context).await?;
    let lspconfig = NvimLspconfig::new().build(context).await?;
    let treesitter = NvimTreesitter::new().build(context).await?;
    let config = FileCreate::new("nvim-init-lua", systems, INIT_LUA)
        .with_artifacts(vec![lspconfig.clone(), treesitter.clone()])
        .build(context)
        .await?;

    let symlinks = vec![
        (
            format!("{}/bin/nvim", get_env_key(&neovim)),
            "${HOME}/.vorpal/bin/nvim".to_string(),
        ),
        (
            format!("{}/nvim-init-lua", get_env_key(&config)),
            "${HOME}/.config/nvim/init.lua".to_string(),
        ),
        (
            format!("{}/", get_env_key(&lspconfig)),
            "${HOME}/.local/share/nvim/site/pack/vorpal/start/nvim-lspconfig".to_string(),
        ),
        (
            format!("{}/", get_env_key(&treesitter)),
            "${HOME}/.local/share/nvim/site/pack/vorpal/start/nvim-treesitter".to_string(),
        ),
    ];

    Ok((vec![neovim, lspconfig, treesitter, config], symlinks))
}
