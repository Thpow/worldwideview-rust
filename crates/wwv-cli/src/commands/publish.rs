//! Rust translation of upstream `packages/wwv-cli/src/commands/publish.ts`.
//! Publishes a WWV plugin package to NPM after org/name resolution.

use crate::cli_config::{get_config, save_config, WwvConfig};
use clap::Args;
use dialoguer::{theme::ColorfulTheme, Input};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Args)]
pub struct PublishArgs {
    /// Name of the plugin to publish (if running from root)
    #[arg(value_name = "pluginName")]
    pub plugin_name: Option<String>,
    /// NPM organization to publish to (e.g., your-username)
    #[arg(long = "org", value_name = "orgName")]
    pub org: Option<String>,
}

fn fail(message: &str) -> ! {
    eprintln!("[wwv-cli] Error{message}");
    std::process::exit(1);
}

/// `npm` is a `.cmd` shim on Windows, so route through `cmd /c` there.
fn npm_command(args: &[&str]) -> Command {
    #[cfg(windows)]
    {
        let mut command = Command::new("cmd");
        command.arg("/c").arg("npm").args(args);
        command
    }
    #[cfg(not(windows))]
    {
        let mut command = Command::new("npm");
        command.args(args);
        command
    }
}

fn npm_whoami() -> Option<String> {
    let output = npm_command(&["whoami"]).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn prompt_org(initial: Option<&str>) -> Option<String> {
    let theme = ColorfulTheme::default();
    let mut input = Input::<String>::with_theme(&theme)
        .with_prompt("What NPM organization/username do you want to publish under?")
        .validate_with(|value: &String| {
            if value.is_empty() {
                Err("Organization is required")
            } else {
                Ok(())
            }
        });
    if let Some(initial) = initial {
        input = input.with_initial_text(initial);
    }
    input.interact_text().ok()
}

fn resolve_plugin_dir(cwd: &Path, plugin_name: &str) -> Option<PathBuf> {
    let candidates = [
        cwd.join("local-plugins")
            .join(format!("wwv-plugin-{plugin_name}")),
        cwd.join("local-plugins").join(plugin_name),
        cwd.join("packages")
            .join(format!("wwv-plugin-{plugin_name}")),
        cwd.join("packages").join(plugin_name),
    ];
    candidates.into_iter().find(|path| path.exists())
}

pub fn run(args: PublishArgs) {
    println!("[wwv-cli] Preparing to publish plugin...");
    let mut cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    if let Some(plugin_name) = args.plugin_name.as_deref() {
        match resolve_plugin_dir(&cwd, plugin_name) {
            Some(found) => {
                cwd = found;
                println!("[wwv-cli] Found plugin at: {}", cwd.display());
            }
            None => fail(&format!(
                ": Could not find plugin '{plugin_name}' in local-plugins or packages."
            )),
        }
    }

    let pkg_path = cwd.join("package.json");
    if !pkg_path.exists() {
        fail(&format!(
            ": No package.json found in directory: {}",
            cwd.display()
        ));
    }

    match publish_inner(&pkg_path, &args) {
        Ok(()) => {}
        Err(err) => fail(&format!(" during publish: {err}")),
    }
}

fn publish_inner(pkg_path: &Path, args: &PublishArgs) -> Result<(), String> {
    let raw = std::fs::read_to_string(pkg_path).map_err(|err| err.to_string())?;
    let mut pkg: serde_json::Value = serde_json::from_str(&raw).map_err(|err| err.to_string())?;

    if pkg.get("worldwideview").is_none() {
        eprintln!(
            "[wwv-cli] Error: package.json is missing the \"worldwideview\" manifest block. Is this a WWV plugin?"
        );
        std::process::exit(1);
    }

    let original_name = pkg
        .get("name")
        .and_then(|name| name.as_str())
        .unwrap_or_default()
        .to_string();

    // Determine organization: --org flag > ~/.wwvrc default > npm whoami
    // initial + interactive prompt, persisting the resolved org.
    let config = get_config();
    let target_org = if let Some(org) = args.org.clone() {
        let _ = save_config(WwvConfig {
            org: Some(org.clone()),
        });
        org
    } else if let Some(org) = config.org.clone() {
        println!("[wwv-cli] Using default organization from config: @{org}");
        org
    } else {
        let whoami = npm_whoami();
        match prompt_org(whoami.as_deref()) {
            Some(org) if !org.is_empty() => {
                let _ = save_config(WwvConfig {
                    org: Some(org.clone()),
                });
                println!("[wwv-cli] Saved @{org} as your default organization.");
                org
            }
            _ => {
                println!("Publish cancelled.");
                return Ok(());
            }
        }
    };

    let org_prefix = if target_org.starts_with('@') {
        target_org.clone()
    } else {
        format!("@{target_org}")
    };
    let base_name = if original_name.starts_with('@') {
        original_name
            .split_once('/')
            .map(|(_, base)| base)
            .unwrap_or(&original_name)
    } else {
        &original_name
    };
    let published_name = format!("{org_prefix}/{base_name}");

    if original_name != published_name {
        pkg["name"] = serde_json::Value::String(published_name.clone());
        let rendered = serde_json::to_string_pretty(&pkg).map_err(|err| err.to_string())? + "\n";
        std::fs::write(pkg_path, rendered).map_err(|err| err.to_string())?;
        println!("[wwv-cli] Updated package name to {published_name}");
    }

    let version = pkg
        .get("version")
        .and_then(|version| version.as_str())
        .unwrap_or_default();
    println!("[wwv-cli] Publishing {published_name}@{version} to NPM...");

    let cwd = pkg_path.parent().unwrap_or_else(|| Path::new("."));
    let status = npm_command(&["publish", "--access", "public"])
        .current_dir(cwd)
        .status()
        .map_err(|err| err.to_string())?;
    if !status.success() {
        return Err(format!("npm publish exited with status {status}"));
    }

    println!("[wwv-cli] Successfully published to NPM!");
    println!("[wwv-cli] To submit this plugin to the WorldWideView Marketplace, please visit: https://marketplace.worldwideview.dev/submit");
    println!("[wwv-cli] Package Name: {published_name}");
    Ok(())
}
