use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{get_env_key, step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Htop;

impl Htop {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext, ncurses: &str) -> Result<String> {
        let name = "htop";
        let version = "3.5.3";
        let source_path = format!(
            "https://github.com/htop-dev/htop/releases/download/{version}/{name}-{version}.tar.xz"
        );
        let source = ArtifactSource::new(name, &source_path).build();
        let ncurses_path = get_env_key(ncurses);
        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT\"
            pushd ./source/{name}/{name}-{version}
            export CPPFLAGS=\"-I{ncurses_path}/include -I{ncurses_path}/include/ncursesw\"
            export LDFLAGS=\"-L{ncurses_path}/lib -Wl,-rpath,{ncurses_path}/lib\"
            export PKG_CONFIG_PATH=\"{ncurses_path}/lib/pkgconfig\"
            ./configure --prefix=\"$VORPAL_OUTPUT\"
            make
            make install",
        };
        let steps =
            vec![step::shell(context, &[ncurses.to_string()], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
