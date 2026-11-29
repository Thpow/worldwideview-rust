//! Rust translation of upstream `packages/wwv-cli/src/commands/create.ts`.
//! Scaffolds WWV plugins (and optional backend seeders) with the exact
//! upstream file layout and console contract.

use clap::Args;
use dialoguer::{theme::ColorfulTheme, Input, Select};
use std::path::PathBuf;

const VALID_CATEGORIES: [&str; 5] = ["aviation", "maritime", "space", "weather", "custom"];
const VALID_ARCHITECTURES: [&str; 2] = ["polling", "websocket"];
const VALID_SEEDER_TIERS: [&str; 2] = ["community", "private"];
const VALID_RENDER_STYLES: [&str; 3] = ["billboard", "model", "point"];

#[derive(Args)]
pub struct CreateArgs {
    /// Unique kebab-case plugin ID (e.g. my-tracker)
    #[arg(value_name = "pluginId")]
    pub plugin_id: Option<String>,
    /// Create inside packages instead of local-plugins (for core contributors)
    #[arg(short = 'c', long = "core")]
    pub core: bool,
    /// Display name (e.g. "My Live Tracker")
    #[arg(short = 'n', long = "display-name", value_name = "name")]
    pub display_name: Option<String>,
    /// Short description
    #[arg(short = 'd', long = "description", value_name = "text")]
    pub description: Option<String>,
    /// One of: aviation, maritime, space, weather, custom
    #[arg(long = "category", value_name = "category")]
    pub category: Option<String>,
    /// One of: polling, websocket
    #[arg(long = "architecture", value_name = "architecture")]
    pub architecture: Option<String>,
    /// One of: community, private (websocket only)
    #[arg(long = "seeder-tier", value_name = "tier")]
    pub seeder_tier: Option<String>,
    /// One of: billboard, model, point
    #[arg(long = "render-style", value_name = "style")]
    pub render_style: Option<String>,
    /// Non-interactive: fail instead of prompting for missing values
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
}

fn assert_choice(label: &str, value: &Option<String>, valid: &[&str]) {
    if let Some(value) = value {
        if !valid.contains(&value.as_str()) {
            eprintln!(
                "Error: invalid --{label} \"{value}\". Valid values: {}",
                valid.join(", ")
            );
            std::process::exit(1);
        }
    }
}

/// Upstream `pluginId.replace(/-/g, ' ').replace(/\b\w/g, l => l.toUpperCase())`.
fn display_name_initial(plugin_id: &str) -> String {
    let spaced: String = plugin_id
        .chars()
        .map(|c| if c == '-' { ' ' } else { c })
        .collect();
    let mut result = String::with_capacity(spaced.len());
    let mut prev_word = false;
    for c in spaced.chars() {
        let is_word = c.is_alphanumeric() || c == '_';
        if is_word && !prev_word {
            result.extend(c.to_uppercase());
        } else {
            result.push(c);
        }
        prev_word = is_word;
    }
    result
}

fn cancelled() -> ! {
    println!("Plugin creation cancelled.");
    std::process::exit(0);
}

fn prompt_text(message: &str, initial: Option<&str>, required: bool) -> String {
    let theme = ColorfulTheme::default();
    let mut input = Input::<String>::with_theme(&theme).with_prompt(message);
    if let Some(initial) = initial {
        input = input.with_initial_text(initial);
    }
    if required {
        input = input.validate_with(|value: &String| {
            if value.is_empty() {
                Err("Plugin ID is required")
            } else {
                Ok(())
            }
        });
    }
    input.interact_text().unwrap_or_else(|_| cancelled())
}

fn prompt_select(message: &str, choices: &[(&str, &str)]) -> String {
    let titles: Vec<&str> = choices.iter().map(|(title, _)| *title).collect();
    let index = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(message)
        .items(&titles)
        .default(0)
        .interact()
        .unwrap_or_else(|_| cancelled());
    choices[index].1.to_string()
}

pub fn run(args: CreateArgs) {
    assert_choice("category", &args.category, &VALID_CATEGORIES);
    assert_choice("architecture", &args.architecture, &VALID_ARCHITECTURES);
    assert_choice("seeder-tier", &args.seeder_tier, &VALID_SEEDER_TIERS);
    assert_choice("render-style", &args.render_style, &VALID_RENDER_STYLES);

    // Mirror the upstream prompt list: every value not supplied by flag is a
    // prompt. In --yes mode missing values are a hard error; the seederTier
    // prompt only fires when architecture resolves to websocket.
    let mut missing: Vec<&str> = Vec::new();
    if args.plugin_id.is_none() {
        missing.push("pluginId");
    }
    if args.display_name.is_none() {
        missing.push("displayName");
    }
    if args.description.is_none() {
        missing.push("description");
    }
    if args.category.is_none() {
        missing.push("category");
    }
    if args.architecture.is_none() {
        missing.push("architecture");
    }
    if args.seeder_tier.is_none() {
        missing.push("seederTier");
    }
    if args.render_style.is_none() {
        missing.push("renderStyle");
    }

    if args.yes {
        let missing: Vec<&str> = missing
            .into_iter()
            .filter(|name| {
                *name != "seederTier" || args.architecture.as_deref() == Some("websocket")
            })
            .collect();
        if !missing.is_empty() {
            eprintln!(
                "Error: --yes given but these required values are missing: {}",
                missing.join(", ")
            );
            std::process::exit(1);
        }
    }

    let mut answers_plugin_id = args.plugin_id.clone();
    if answers_plugin_id.is_none() {
        answers_plugin_id = Some(prompt_text(
            "What is the unique ID for your plugin? (e.g. my-tracker)",
            None,
            true,
        ));
    }
    let mut answers_display_name = args.display_name.clone();
    if answers_display_name.is_none() {
        let initial = args.plugin_id.as_deref().map(display_name_initial);
        answers_display_name = Some(prompt_text(
            "What is the display name? (e.g. My Live Tracker)",
            initial.as_deref(),
            false,
        ));
    }
    let mut answers_description = args.description.clone();
    if answers_description.is_none() {
        answers_description = Some(prompt_text("Enter a short description:", None, false));
    }
    let mut answers_category = args.category.clone();
    if answers_category.is_none() {
        answers_category = Some(prompt_select(
            "Which category does this plugin belong to?",
            &[
                ("Aviation (Plane icon)", "aviation"),
                ("Maritime (Ship icon)", "maritime"),
                ("Space (Satellite icon)", "space"),
                ("Weather (Cloud icon)", "weather"),
                ("Custom (Box icon)", "custom"),
            ],
        ));
    }
    let mut answers_architecture = args.architecture.clone();
    if answers_architecture.is_none() {
        answers_architecture = Some(prompt_select(
            "How will your plugin receive data?",
            &[
                ("REST Polling / Static Data (Frontend only)", "polling"),
                (
                    "Real-Time WebSockets (Generates backend seeder)",
                    "websocket",
                ),
            ],
        ));
    }
    let mut answers_seeder_tier = args.seeder_tier.clone();
    if answers_seeder_tier.is_none() && answers_architecture.as_deref() == Some("websocket") {
        answers_seeder_tier = Some(prompt_select(
            "Which tier should your backend seeder belong to?",
            &[
                ("Community (Open data, shared)", "community"),
                ("Private (Requires API keys, restricted)", "private"),
            ],
        ));
    }
    let mut answers_render_style = args.render_style.clone();
    if answers_render_style.is_none() {
        answers_render_style = Some(prompt_select(
            "How should entities be rendered on the 3D globe?",
            &[
                ("2D Billboard (Great for static icons)", "billboard"),
                ("3D Model with LOD (Transitions 2D to 3D)", "model"),
                ("Simple Point (High performance dots)", "point"),
            ],
        ));
    }

    let plugin_id = match answers_plugin_id {
        Some(id) if !id.is_empty() => id,
        _ => {
            println!("Plugin creation cancelled.");
            return;
        }
    };
    let display_name = answers_display_name.unwrap_or_default();
    let description = answers_description.unwrap_or_default();
    let category = answers_category.unwrap_or_default();
    let architecture = answers_architecture.unwrap_or_default();
    let seeder_tier = answers_seeder_tier;
    let render_style = answers_render_style.unwrap_or_default();

    let target_base_dir = if args.core {
        "packages"
    } else {
        "local-plugins"
    };
    let plugin_dir = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(target_base_dir)
        .join(format!("wwv-plugin-{plugin_id}"));

    if plugin_dir.exists() {
        eprintln!("Error: Directory {} already exists.", plugin_dir.display());
        std::process::exit(1);
    }
    if let Err(err) = std::fs::create_dir_all(&plugin_dir) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }

    let icon = match category.as_str() {
        "aviation" => "Plane",
        "maritime" => "Ship",
        "space" => "Satellite",
        "weather" => "Cloud",
        _ => "Box",
    };

    let stream_url_field = if architecture == "websocket" {
        "\n    \"streamUrl\": \"wss://dataenginev2.worldwideview.dev/stream\","
    } else {
        ""
    };

    let package_json = format!(
        r#"{{
  "name": "@worldwideview/wwv-plugin-{plugin_id}",
  "version": "1.0.0",
  "description": "{description}",
  "main": "dist/frontend.mjs",
  "module": "dist/frontend.mjs",
  "exports": {{
    ".": {{
      "import": "./dist/frontend.mjs",
      "require": "./dist/frontend.mjs"
    }}
  }},
  "scripts": {{
    "build": "tsc"
  }},
  "dependencies": {{
    "@worldwideview/wwv-plugin-sdk": "latest"
  }},
  "worldwideview": {{
    "pluginId": "{plugin_id}",
    "name": "{display_name}",
    "description": "{description}",
    "icon": "{icon}",
    "category": "{category}",{stream_url_field}
    "author": "Your Name",
    "dev_entry": "src/index.ts",
    "format": "bundle"
  }}
}}
"#
    );

    let render_boilerplate = match render_style.as_str() {
        "billboard" => {
            r#"return {
      type: 'billboard',
      iconUrl: '/icons/default.png',
      iconScale: 1.0,
      color: '#ffffff'
    };"#
        }
        "model" => {
            r#"return {
      type: 'billboard', // Placeholder for LOD logic, update to 3D model path when zoomed
      iconUrl: '/icons/default.png',
      iconScale: 1.0,
      modelUrl: '/models/default.glb', // Advanced LOD
      color: '#ffffff'
    };"#
        }
        "point" => {
            r#"return {
      type: 'point',
      color: '#ff0000',
      size: 8,
      outlineColor: '#ffffff',
      outlineWidth: 2
    };"#
        }
        _ => "return {};",
    };

    let fetch_boilerplate = if architecture == "polling" {
        "\n  async fetch(): Promise<GeoEntity[]> {\n    // Implement REST polling logic here\n    return [];\n  }\n"
    } else {
        ""
    };

    let class_name = format!("{}Plugin", plugin_id.replace('-', ""));
    let polling_interval = if architecture == "polling" {
        "10000"
    } else {
        "0"
    };
    let polling_comment = if architecture == "polling" {
        "10 seconds"
    } else {
        "0 for WebSockets"
    };

    let index_ts = format!(
        r#"import {{ WorldPlugin, GeoEntity, CesiumEntityOptions }} from '@worldwideview/wwv-plugin-sdk';

export default class {class_name} implements WorldPlugin {{
  id = '{plugin_id}';
  name = '{display_name}';

  async initialize(context: any): Promise<void> {{
    console.log('{display_name} initialized.');
  }}

  getPollingInterval(): number {{
    return {polling_interval}; // {polling_comment}
  }}
{fetch_boilerplate}
  renderEntity(entity: GeoEntity): CesiumEntityOptions {{
    {render_boilerplate}
  }}

  renderHUD(entity: GeoEntity): string {{
    return `<div>
      <h3>${{entity.id}}</h3>
      <p>Data provided by {display_name}</p>
    </div>`;
  }}
}}
"#
    );

    if let Err(err) = std::fs::write(plugin_dir.join("package.json"), &package_json) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
    if let Err(err) = std::fs::create_dir_all(plugin_dir.join("src"))
        .and_then(|_| std::fs::write(plugin_dir.join("src").join("index.ts"), &index_ts))
    {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }

    println!(
        "\n✅ Successfully created plugin frontend at {}",
        plugin_dir.display()
    );

    // Generate seeder backend if requested. Matches the real community/private
    // seeder layout: local-seeders/<tier>/packages/<pluginId>/ with a tsup build
    // and a src/index.ts that exports the canonical { name, cron, fn } shape.
    if architecture == "websocket" {
        if let Some(tier) = seeder_tier.as_deref() {
            let seeder_dir = std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("local-seeders")
                .join(tier)
                .join("packages")
                .join(&plugin_id);

            if seeder_dir.exists() {
                eprintln!(
                    "Warning: Seeder directory {} already exists. Skipping seeder scaffold.",
                    seeder_dir.display()
                );
            } else {
                let seeder_package_json = format!(
                    r#"{{
  "name": "@wwv-seeders/{plugin_id}",
  "version": "1.0.0",
  "main": "dist/index.mjs",
  "scripts": {{
    "build": "tsup"
  }},
  "dependencies": {{
    "@worldwideview/seeder-sdk": "^1.0.0"
  }}
}}
"#
                );

                let tsup_config = r#"import { defineConfig } from 'tsup';

export default defineConfig({
  entry: ['src/index.ts'],
  format: ['esm'],
  clean: true,
  shims: true,
  noExternal: [/@wwv-seeders\/.*/],
  external: [/^(?!@wwv-seeders)[a-z@].*/],
});
"#;

                // The seeder's exported `name` MUST equal the frontend plugin id
                // (kebab-case). See upstream ADR-0002 and
                // docs/upstream/data-engine-architecture.md section 6.
                let fn_name = format!("seed{}", plugin_id.replace('-', ""));
                let seeder_index_ts = format!(
                    r#"import {{ setLiveSnapshot, fetchWithTimeout, withRetry }} from '@worldwideview/seeder-sdk';

async function {fn_name}() {{
  // TODO: fetch from the real data source and map into GeoEntity-shaped items.
  const items: Array<{{ id: string; lat: number; lon: number; name: string }}> = [];

  await setLiveSnapshot('{plugin_id}', {{
    source: '{plugin_id}',
    fetchedAt: new Date().toISOString(),
    items,
    totalCount: items.length,
  }}, 3600);
}}

export default {{
  name: '{plugin_id}', // MUST match the frontend plugin id exactly (kebab-case)
  cron: '*/15 * * * *',
  fn: {fn_name},
}};
"#
                );

                if let Err(err) = std::fs::create_dir_all(seeder_dir.join("src"))
                    .and_then(|_| {
                        std::fs::write(seeder_dir.join("package.json"), &seeder_package_json)
                    })
                    .and_then(|_| std::fs::write(seeder_dir.join("tsup.config.ts"), tsup_config))
                    .and_then(|_| {
                        std::fs::write(seeder_dir.join("src").join("index.ts"), &seeder_index_ts)
                    })
                {
                    eprintln!("Error: {err}");
                    std::process::exit(1);
                }
                println!(
                    "✅ Successfully created plugin seeder at {}",
                    seeder_dir.display()
                );
            }
        }
    }

    let seeder_step = if architecture == "websocket" && seeder_tier.is_some() {
        format!(
            "3. Edit `src/index.ts` in local-seeders/{}/packages/{plugin_id}/, then `pnpm build` it.",
            seeder_tier.as_deref().unwrap_or_default()
        )
    } else {
        String::new()
    };
    println!(
        "\nNext steps:\n1. Run `pnpm install` from the project root.\n2. Edit `src/index.ts` in your plugin directory.\n{seeder_step}\n"
    );
}
