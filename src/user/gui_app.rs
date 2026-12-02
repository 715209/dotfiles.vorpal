use crate::get_output_path;
use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem,
    artifact::{step, Artifact},
    context::ConfigContext,
};

pub struct GuiApp<'a> {
    pub name: &'a str,
    pub command: &'a str,
    pub app: String,
    pub binary: &'a str,
    pub icon: &'a str,
    pub desktop_name: &'a str,
    pub categories: &'a str,
    pub systems: Vec<ArtifactSystem>,
}

impl GuiApp<'_> {
    pub async fn build(
        self,
        context: &mut ConfigContext,
    ) -> Result<(Vec<String>, Vec<(String, String)>)> {
        let app_path = get_output_path("library", &self.app);
        let launcher_name = format!("{}-launcher", self.name);
        let step_script = formatdoc! {r#"
            mkdir -pv "$VORPAL_OUTPUT/bin" "$VORPAL_OUTPUT/share/applications"
            cat << 'EOF' > "$VORPAL_OUTPUT/bin/{command}"
            #!/bin/sh
            exec {app_path}/lib/{name}/{binary} "$@"
            EOF
            chmod +x "$VORPAL_OUTPUT/bin/{command}"
            cat << 'EOF' > "$VORPAL_OUTPUT/share/applications/{name}.desktop"
            [Desktop Entry]
            Name={desktop_name}
            Exec={app_path}/lib/{name}/{binary} %u
            Icon={app_path}/lib/{name}/{icon}
            Type=Application
            Categories={categories}
            EOF
        "#,
            command = self.command,
            app_path = app_path,
            name = self.name,
            binary = self.binary,
            desktop_name = self.desktop_name,
            icon = self.icon,
            categories = self.categories,
        };
        let steps = vec![
            step::shell(
                context,
                std::slice::from_ref(&self.app),
                &[],
                step_script,
                &[],
            )
            .await?,
        ];
        let launcher = Artifact::new(&launcher_name, steps, self.systems)
            .build(context)
            .await?;

        let symlinks = vec![
            (
                format!(
                    "{}/bin/{}",
                    vorpal_sdk::artifact::get_env_key(&launcher),
                    self.command
                ),
                format!("${{HOME}}/.vorpal/bin/{}", self.command),
            ),
            (
                format!(
                    "{}/share/applications/{}.desktop",
                    vorpal_sdk::artifact::get_env_key(&launcher),
                    self.name
                ),
                format!(
                    "${{HOME}}/.local/share/applications/vorpal-{}.desktop",
                    self.name
                ),
            ),
        ];

        Ok((vec![self.app, launcher], symlinks))
    }
}
