use zed_extension_api::{
    self as zed, Command, LanguageServerId, Result, Worktree,
};

struct AcdcLspBinary {
    path: String,
    args: Option<Vec<String>>,
}

struct AcdcLspExtension {}

impl AcdcLspExtension {
    fn language_server_binary(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<AcdcLspBinary> {
        if let Some(path) = worktree.which("acdc-lsp") {
            return Ok(AcdcLspBinary {
                path,
                args: Some(vec![]),
            });
        } else {
            return Err("acdc-lsp is not in PATH".to_string());
        }
    }
}

impl zed::Extension for AcdcLspExtension {
    fn new() -> Self {
        Self {
        // cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let AcdcLsp_binary = self.language_server_binary(language_server_id, worktree)?;

        Ok(zed::Command {
            command: AcdcLsp_binary.path,
            args: AcdcLsp_binary.args.unwrap(),
            env: Default::default(),
        })
    }
}

zed::register_extension!(AcdcLspExtension);
