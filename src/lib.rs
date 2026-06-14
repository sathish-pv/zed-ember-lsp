mod utils;

use utils::{GlintProjectType, detect_project_type, find_binary};
use zed_extension_api::{self as zed, LanguageServerId, Result, serde_json};

struct EmberExtension;

impl zed::Extension for EmberExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_additional_initialization_options(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        target_language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        if target_language_server_id.as_ref() != "typescript-language-server" {
            return Ok(None);
        }
        match detect_project_type(worktree) {
            Some(GlintProjectType::V2) => Ok(Some(serde_json::json!({
            "plugins": [{
                "name": "@glint/tsserver-plugin",
                "location": worktree.root_path(),
                "languages": ["typescript.glimmer", "javascript.glimmer"],
                "enableForWorkspaceTypeScriptVersions": true
            }]
            }))),
            _ => Ok(None),
        }
    }

    fn language_server_additional_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        target_language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        if target_language_server_id.as_ref() != "vtsls" {
            return Ok(None);
        }
        match detect_project_type(worktree) {
            Some(GlintProjectType::V2) => Ok(Some(serde_json::json!({
                "vtsls": {
                    "tsserver": {
                        "globalPlugins": [
                        {
                            "name": "@glint/tsserver-plugin",
                            "location":  worktree.root_path(),
                            "languages": [ "typescript.glimmer", "javascript.glimmer"],
                            "enableForWorkspaceTypeScriptVersions": true,
                            "configNamespace": "typescript"
                        }]
                    }
                },
            }))),
            _ => Ok(None),
        }
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        match detect_project_type(worktree) {
            Some(GlintProjectType::V2) => {
                let path = find_binary(worktree, "typescript-language-server")
                    .ok_or_else(|| "typescript-language-server not found. Install: npm i -g typescript-language-server".to_string())?;

                Ok(zed::Command {
                    command: path,
                    args: vec!["--stdio".to_string()],
                    env: worktree.shell_env(),
                })
            }
            _ => {
                let path = find_binary(worktree, "glint-language-server").ok_or_else(|| {
                    "glint-language-server not found. Install @glint/core in your project."
                        .to_string()
                })?;

                Ok(zed::Command {
                    command: path,
                    args: vec!["--stdio".to_string()],
                    env: worktree.shell_env(),
                })
            }
        }
    }
    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let root = worktree.root_path();

        match detect_project_type(worktree) {
            Some(GlintProjectType::V2) => {
                let plugin_location = format!("{}/node_modules/@glint/tsserver-plugin", root);

                Ok(Some(serde_json::json!({
                    "preferences": {
                        "disableAutomaticTypingAcquisition": true,
                        "importModuleSpecifierPreference": "shortest",
                        "importModuleSpecifierEnding": "auto"
                    },
                    "plugins": [
                        {
                            "name": "@glint/tsserver-plugin",
                            "location": plugin_location,
                            "languages": ["typescript", "javascript", "typescript.glimmer", "javascript.glimmer"],
                            "enableForWorkspaceTypeScriptVersions": true,
                            "configNamespace": "typescript"
                        }
                    ],
                    "typescript": {
                        "tsdk": format!("{}/node_modules/typescript/lib", root)
                    }
                })))
            }
            _ => Ok(Some(serde_json::json!({
                "typescript": {
                    "tsdk": format!("{}/node_modules/typescript/lib", root)
                }
            }))),
        }
    }
}

zed::register_extension!(EmberExtension);
