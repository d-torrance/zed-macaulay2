use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, LanguageServerId, Result};

struct Macaulay2Extension;

fn server_command(
    server_id: &str,
    executable: &str,
    install_hint: &str,
    worktree: &zed::Worktree,
) -> Result<zed::Command> {
    let settings = LspSettings::for_worktree(server_id, worktree)
        .ok()
        .and_then(|s| s.binary);

    if let Some(binary) = settings {
        if let Some(path) = binary.path {
            return Ok(zed::Command {
                command: path,
                args: binary.arguments.unwrap_or_default(),
                env: Default::default(),
            });
        }
    }

    let path = worktree.which(executable).ok_or(format!(
        "{executable} not found on PATH. {install_hint} \
        You can also set a custom path via \
        {{\"lsp\": {{\"{server_id}\": {{\"binary\": {{\"path\": \"...\"}}}}}}}}\
        in your Zed settings."
    ))?;

    Ok(zed::Command {
        command: path,
        args: vec![],
        env: Default::default(),
    })
}

impl zed::Extension for Macaulay2Extension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        match language_server_id.as_ref() {
            "m2-language-server" => server_command(
                "m2-language-server",
                "M2-language-server",
                "Install Macaulay2; the M2-language-server script ships in M2's bindir \
                alongside the M2 executable.",
                worktree,
            ),
            "m2-ls" => server_command(
                "m2-ls",
                "m2-ls",
                "Install it with `cargo install m2-ls`.",
                worktree,
            ),
            id => Err(format!("unknown language server: {id}")),
        }
    }
}

zed::register_extension!(Macaulay2Extension);
