mod build;
mod config;
mod transfer;
use build::{cargo_build, BuildType};
use clap::{Parser, Subcommand};
use config::{
    init_config_file, load_config, resolve_warp_options, CliWarpOptions, EffectiveWarpOptions,
};
use transfer::transfer_files;

#[derive(Debug, Parser)]
#[command(name = "git")]
#[command(about = "A fictional versioning CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    #[command(arg_required_else_help = true)]
    Warp {
        #[arg(
            short,
            long,
            default_missing_value = "true",
            num_args = 0..=1,
            require_equals = true
        )]
        cross: Option<bool>,

        #[arg(
            short,
            long,
            default_missing_value = "true",
            num_args = 0..=1,
            require_equals = true
        )]
        zigbuild: Option<bool>,

        #[arg(short, long)]
        package: Option<String>,

        #[arg(short, long)]
        target: Option<String>,

        #[arg(
            short,
            long,
            default_missing_value = "true",
            num_args = 0..=1,
            require_equals = true
        )]
        release: Option<bool>,

        #[arg(value_name = "DESTINATION")]
        destination: String,
    },
    #[command(subcommand)]
    Config(ConfigCommands),
}

#[derive(Debug, Subcommand)]
enum ConfigCommands {
    Init {
        #[arg(long)]
        force: bool,
    },
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let args = Cli::parse();
    execute(args)
}

fn execute(args: Cli) -> anyhow::Result<()> {
    match args.command {
        Commands::Warp {
            cross,
            zigbuild,
            package,
            target,
            release,
            destination,
        } => {
            let config = load_config()?.map(|(path, config)| {
                eprintln!("Using config {}", path.display());
                config
            });
            let resolved_options = resolve_warp_options(
                config.as_ref(),
                &destination,
                CliWarpOptions {
                    cross,
                    zigbuild,
                    package,
                    target,
                    release,
                },
            );
            let build_type = select_build_type(&resolved_options)?;
            let files = cargo_build(
                resolved_options.package.as_deref(),
                resolved_options.target.as_deref(),
                resolved_options.release,
                build_type,
            )?;
            transfer_files(files, &destination)?;
        }
        Commands::Config(ConfigCommands::Init { force }) => {
            let path = init_config_file(force)?;
            println!("Config written to {}", path.display());
        }
    }
    Ok(())
}

/// Picks the build tool; refuses to guess when both cross and zigbuild are enabled.
fn select_build_type(options: &EffectiveWarpOptions) -> anyhow::Result<BuildType> {
    match (options.cross, options.zigbuild) {
        (true, true) => anyhow::bail!(
            "both cross and zigbuild are enabled; pass --cross=false or --zigbuild=false"
        ),
        (true, false) => Ok(BuildType::Cross),
        (false, true) => Ok(BuildType::Zigbuild),
        (false, false) => Ok(BuildType::Cargo),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_warp_destination_only() {
        let cli = Cli::try_parse_from(["cargo-warp", "warp", "user@host:/tmp/bin"])
            .expect("Expected valid warp command with destination");

        match cli.command {
            Commands::Warp {
                cross,
                zigbuild,
                package,
                target,
                release,
                destination,
            } => {
                assert_eq!(cross, None);
                assert_eq!(zigbuild, None);
                assert_eq!(package, None);
                assert_eq!(target, None);
                assert_eq!(release, None);
                assert_eq!(destination, "user@host:/tmp/bin");
            }
            _ => panic!("Expected warp command"),
        }
    }

    #[test]
    fn test_parse_warp_with_all_flags() {
        let cli = Cli::try_parse_from([
            "cargo-warp",
            "warp",
            "--cross",
            "--package",
            "cargo-warp",
            "--target",
            "aarch64-unknown-linux-gnu",
            "--release",
            "user@host:/tmp/bin",
        ])
        .expect("Expected valid warp command with all options");

        match cli.command {
            Commands::Warp {
                cross,
                zigbuild,
                package,
                target,
                release,
                destination,
            } => {
                assert_eq!(cross, Some(true));
                assert_eq!(zigbuild, None);
                assert_eq!(package, Some("cargo-warp".to_string()));
                assert_eq!(target, Some("aarch64-unknown-linux-gnu".to_string()));
                assert_eq!(release, Some(true));
                assert_eq!(destination, "user@host:/tmp/bin");
            }
            _ => panic!("Expected warp command"),
        }
    }

    #[test]
    fn test_parse_warp_with_explicit_boolean_flags() {
        let cli = Cli::try_parse_from([
            "cargo-warp",
            "warp",
            "--cross=false",
            "--zigbuild=false",
            "--release=false",
            "user@host:/tmp/bin",
        ])
        .expect("Expected valid warp command with explicit boolean flags");

        match cli.command {
            Commands::Warp {
                cross,
                zigbuild,
                release,
                ..
            } => {
                assert_eq!(cross, Some(false));
                assert_eq!(zigbuild, Some(false));
                assert_eq!(release, Some(false));
            }
            _ => panic!("Expected warp command"),
        }
    }

    #[test]
    fn test_parse_warp_with_zigbuild_flag() {
        for flag in ["--zigbuild", "-z"] {
            let cli = Cli::try_parse_from([
                "cargo-warp",
                "warp",
                flag,
                "-t",
                "aarch64-unknown-linux-gnu.2.31",
                "user@host:/tmp/bin",
            ])
            .expect("Expected valid warp command with zigbuild flag");

            match cli.command {
                Commands::Warp {
                    cross,
                    zigbuild,
                    target,
                    ..
                } => {
                    assert_eq!(cross, None);
                    assert_eq!(zigbuild, Some(true));
                    assert_eq!(target, Some("aarch64-unknown-linux-gnu.2.31".to_string()));
                }
                _ => panic!("Expected warp command"),
            }
        }
    }

    fn options(cross: bool, zigbuild: bool) -> EffectiveWarpOptions {
        EffectiveWarpOptions {
            cross,
            zigbuild,
            package: None,
            target: None,
            release: false,
        }
    }

    #[test]
    fn test_select_build_type_by_options() {
        assert_eq!(
            select_build_type(&options(false, false)).expect("Expected cargo"),
            BuildType::Cargo
        );
        assert_eq!(
            select_build_type(&options(true, false)).expect("Expected cross"),
            BuildType::Cross
        );
        assert_eq!(
            select_build_type(&options(false, true)).expect("Expected zigbuild"),
            BuildType::Zigbuild
        );
    }

    #[test]
    fn test_select_build_type_rejects_cross_and_zigbuild() {
        let message = select_build_type(&options(true, true))
            .expect_err("Expected conflict error")
            .to_string();

        assert!(message.contains("--cross=false"));
        assert!(message.contains("--zigbuild=false"));
    }

    #[test]
    fn test_parse_warp_missing_destination_fails() {
        let result = Cli::try_parse_from(["cargo-warp", "warp", "--release"]);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_unknown_flag_fails() {
        let result = Cli::try_parse_from([
            "cargo-warp",
            "warp",
            "--not-a-real-flag",
            "user@host:/tmp/bin",
        ]);

        assert!(result.is_err());
    }

    #[test]
    fn test_parse_config_init() {
        let cli = Cli::try_parse_from(["cargo-warp", "config", "init"])
            .expect("Expected valid config init command");

        match cli.command {
            Commands::Config(ConfigCommands::Init { force }) => {
                assert!(!force);
            }
            _ => panic!("Expected config init command"),
        }
    }

    #[test]
    fn test_parse_config_init_with_force() {
        let cli = Cli::try_parse_from(["cargo-warp", "config", "init", "--force"])
            .expect("Expected valid config init command with force");

        match cli.command {
            Commands::Config(ConfigCommands::Init { force }) => {
                assert!(force);
            }
            _ => panic!("Expected config init command"),
        }
    }
}
