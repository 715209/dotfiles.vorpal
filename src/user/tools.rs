use crate::artifact::ncurses::Ncurses;
use anyhow::Result;
use vorpal_artifacts::artifact::{
    btop::Btop, direnv::Direnv, htop::Htop, kubectl::Kubectl, less::Less,
    lua_language_server::LuaLanguageServer, ripgrep::Ripgrep, tmux::Tmux,
};
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{
        get_env_key,
        rust_toolchain::{self, RustToolchain},
    },
    context::ConfigContext,
};

fn add_command(
    symlinks: &mut Vec<(String, String)>,
    digest: &str,
    artifact_binary: &str,
    command: &str,
) {
    symlinks.push((
        format!("{}/bin/{artifact_binary}", get_env_key(digest)),
        format!("${{HOME}}/.vorpal/bin/{command}"),
    ));
}

pub async fn build(context: &mut ConfigContext) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let ncurses = Ncurses::new().build(context).await?;
    let tmux = Tmux::new().with_ncurses(&ncurses).build(context).await?;
    let ripgrep = Ripgrep::new().build(context).await?;
    let direnv = Direnv::new().build(context).await?;
    let kubectl = Kubectl::new().build(context).await?;
    let lua_language_server = LuaLanguageServer::new().build(context).await?;
    let rust_toolchain = RustToolchain::new().build(context).await?;
    let toolchain_name = format!(
        "{}-{}",
        rust_toolchain::version(),
        rust_toolchain::target(context.get_system())?
    );
    let htop = Htop::new().with_ncurses(&ncurses).build(context).await?;
    let less = Less::new().with_ncurses(&ncurses).build(context).await?;

    let mut artifacts = vec![
        tmux.clone(),
        ripgrep.clone(),
        direnv.clone(),
        kubectl.clone(),
        lua_language_server.clone(),
        rust_toolchain.clone(),
        htop.clone(),
        less.clone(),
    ];
    let mut symlinks = Vec::new();

    add_command(&mut symlinks, &tmux, "tmux", "tmux");
    add_command(&mut symlinks, &ripgrep, "rg", "rg");
    add_command(&mut symlinks, &direnv, "direnv", "direnv");
    add_command(&mut symlinks, &kubectl, "kubectl", "kubectl");
    add_command(
        &mut symlinks,
        &lua_language_server,
        "lua-language-server",
        "lua-language-server",
    );
    symlinks.push((
        format!(
            "{}/toolchains/{toolchain_name}/bin/rust-analyzer",
            get_env_key(&rust_toolchain)
        ),
        "${HOME}/.vorpal/bin/rust-analyzer".to_string(),
    ));
    add_command(&mut symlinks, &htop, "htop", "htop");
    add_command(&mut symlinks, &less, "less", "less");

    if matches!(context.get_system(), Aarch64Linux | X8664Linux) {
        let btop = Btop::new().build(context).await?;
        add_command(&mut symlinks, &btop, "btop", "btop");
        artifacts.push(btop);
    }

    Ok((artifacts, symlinks))
}
