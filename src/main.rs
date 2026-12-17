mod advent;
mod animation;
mod animation_manager;
mod app;
mod app_state;
mod backup;
mod badges;
mod cache;
mod config;
mod demo;
mod diagnostic;
mod error;
mod feedback;
mod geolocation;
mod holiday;
mod hud;
mod inventory;
mod invocation;
mod overlay;
mod potager;
mod progress;
mod prompt;
mod rain_alert;
mod real_time;
mod release_notes;
mod remote_weather;
mod render;
mod scene;
mod season_scene;
mod settings;
mod story;
mod travel;
mod updater;
mod views;
mod weather;
mod welcome;

use clap::{CommandFactory, Parser};
use clap_complete::{Shell, generate};
use config::Config;
use crossterm::{
    cursor, execute,
    style::ResetColor,
    terminal::{LeaveAlternateScreen, disable_raw_mode},
};
use render::TerminalRenderer;
use std::{io, num::NonZeroU16, panic, path::PathBuf};

const LONG_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\n\nWeather data provided by Open-Meteo.com (https://open-meteo.com/)\n",
    "Data licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)\n\n",
    "Geocoding powered by Nominatim/OpenStreetMap (https://nominatim.openstreetmap.org/)\n",
    "Data \u{00a9} OpenStreetMap contributors, ODbL (https://www.openstreetmap.org/copyright)"
);

fn open_renderer() -> TerminalRenderer {
    let mut renderer = match TerminalRenderer::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("\n{}\n", e.user_friendly_message());
            std::process::exit(1);
        }
    };

    if let Err(e) = renderer.init() {
        eprintln!("\n{}\n", e.user_friendly_message());
        std::process::exit(1);
    };
    renderer
}

fn info(silent: bool, msg: &str) {
    if !silent {
        println!("{}", msg);
    }
}

const ABOUT: &str = concat!(
    "Terminal-based ASCII weather application\n\n",
    "Weather data provided by Open-Meteo.com (https://open-meteo.com/)\n",
    "Data licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)\n\n",
    "Geocoding powered by Nominatim/OpenStreetMap (https://nominatim.openstreetmap.org/)\n",
    "Data \u{00a9} OpenStreetMap contributors, ODbL (https://www.openstreetmap.org/copyright)"
);

#[derive(Parser)]
#[command(version, long_version = LONG_VERSION, about = ABOUT, long_about = None)]
struct Cli {
    #[arg(
        short,
        long,
        value_name = "CONDITION",
        help = "Simulate weather condition (clear, rain, drizzle, snow, etc.)"
    )]
    simulate: Option<String>,

    #[arg(
        short,
        long,
        help = "Simulate night time (for testing moon, stars, fireflies)"
    )]
    night: bool,

    #[arg(short, long, help = "Enable falling autumn leaves")]
    leaves: bool,

    #[arg(long, help = "Simulate Christmas Day (tree and presents)")]
    christmas: bool,

    #[arg(long, help = "Simulate July 14th fireworks (at night)")]
    fireworks: bool,

    #[arg(long, help = "Simulate the neighbours' party (table in the garden)")]
    neighbours: bool,

    #[arg(long, help = "Simulate June 21st Music Day (notes from the windows)")]
    music: bool,

    #[arg(
        long = "chandeleur",
        help = "Simulate February 2nd Candlemas (a giant crêpe in the sky)"
    )]
    candlemas: bool,

    #[arg(
        long = "muguet",
        help = "Simulate May 1st (a giant lily of the valley in the sky)"
    )]
    may_day: bool,

    #[arg(long, help = "Cycle through every weather scene, 1 second each")]
    demo: bool,

    #[arg(long, hide = true)]
    arcane: bool,

    #[arg(
        long,
        value_name = "N",
        help = "Preview the story on day N in a fresh game, without touching your save"
    )]
    day: Option<NonZeroU16>,

    #[cfg(feature = "dev-date")]
    #[arg(long, value_name = "AAAA-MM-JJ", hide = true)]
    today: Option<chrono::NaiveDate>,

    #[cfg(feature = "dev-date")]
    #[arg(
        long,
        help = "Play the end of season 1 then the opening of season 2, without touching your save"
    )]
    animation: bool,

    #[arg(long, help = "Auto-detect location via IP (uses ipinfo.io)")]
    auto_location: bool,

    #[arg(long, help = "Hide location coordinates in UI")]
    hide_location: bool,

    #[arg(long, help = "Hide HUD (status line)")]
    hide_hud: bool,

    #[arg(
        long,
        conflicts_with = "metric",
        help = "Use imperial units (°F, mph, inch)"
    )]
    imperial: bool,

    #[arg(
        long,
        conflicts_with = "imperial",
        help = "Use metric units (°C, km/h, mm)"
    )]
    metric: bool,

    #[arg(long, help = "Run silently (suppress non-error output)")]
    silent: bool,

    #[arg(long, value_name = "SHELL", value_enum)]
    pub completions: Option<Shell>,

    #[arg(
        long,
        help = "Update weathr from its git repository, then rebuild and reinstall it"
    )]
    update: bool,

    #[arg(
        long,
        help = "Check git, cargo, the source clone, the network and file rights, then say what to fix"
    )]
    diagnostic: bool,

    #[arg(
        long,
        help = "Send your opinion, an idea or a problem to the weathr team"
    )]
    feedback: bool,

    #[arg(
        long,
        value_name = "FICHIER",
        conflicts_with = "import",
        help = "Save your progress and settings to a backup file, to move to another Mac"
    )]
    export: Option<PathBuf>,

    #[arg(
        long,
        value_name = "FICHIER",
        help = "Restore the progress and settings saved by --export (close weathr first)"
    )]
    import: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, cursor::Show, ResetColor);
        default_hook(info);
    }));

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let err_str = err.to_string();
            if err_str.contains("--simulate") && err_str.contains("value is required") {
                eprintln!("{}", err);
                eprintln!();
                eprintln!("Available weather conditions:");
                eprintln!();
                eprintln!("  Clear Skies:");
                eprintln!("    clear              - Clear sunny sky");
                eprintln!("    partly-cloudy      - Partial cloud coverage");
                eprintln!("    cloudy             - Cloudy sky");
                eprintln!("    overcast           - Overcast sky");
                eprintln!();
                eprintln!("  Precipitation:");
                eprintln!("    fog                - Foggy conditions");
                eprintln!("    drizzle            - Light drizzle");
                eprintln!("    rain               - Rain");
                eprintln!("    freezing-rain      - Freezing rain");
                eprintln!("    rain-showers       - Rain showers");
                eprintln!();
                eprintln!("  Snow:");
                eprintln!("    snow               - Snow");
                eprintln!("    snow-grains        - Snow grains");
                eprintln!("    snow-showers       - Snow showers");
                eprintln!();
                eprintln!("  Storms:");
                eprintln!("    thunderstorm       - Thunderstorm");
                eprintln!("    thunderstorm-hail  - Thunderstorm with hail");
                eprintln!();
                eprintln!("Examples:");
                eprintln!("  weathr --simulate rain");
                eprintln!("  weathr --simulate snow --night");
                eprintln!("  weathr -s thunderstorm -n");
                std::process::exit(1);
            } else {
                err.exit();
            }
        }
    };

    #[cfg(feature = "dev-date")]
    if let Some(today) = cli.today {
        real_time::set_today(today);
    }

    if let Some(shell) = cli.completions {
        let mut cmd = Cli::command();
        let mut out = io::stdout();
        generate(shell, &mut cmd, "weathr", &mut out);
        return Ok(());
    }

    if cli.diagnostic {
        if !diagnostic::run().await {
            std::process::exit(1);
        }
        return Ok(());
    }

    #[cfg(feature = "dev-date")]
    if cli.animation {
        let mut renderer = open_renderer();
        let result = season_scene::replay(&mut renderer);
        renderer.cleanup()?;
        return result;
    }

    if cli.feedback {
        feedback::run();
        return Ok(());
    }

    if cli.update {
        if !updater::update_now() {
            std::process::exit(1);
        }
        return Ok(());
    }

    if let Some(file) = &cli.export {
        if !backup::export(file) {
            std::process::exit(1);
        }
        return Ok(());
    }

    if let Some(file) = &cli.import {
        if !backup::import(file) {
            std::process::exit(1);
        }
        return Ok(());
    }

    if !cli.silent {
        updater::offer_update().await;
    }

    let mut config = match Config::load() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            eprintln!("\nFix or recreate it at:");
            eprintln!(
                "  Linux: ~/.config/weathr/config.toml (or $XDG_CONFIG_HOME/weathr/config.toml)"
            );
            eprintln!("  macOS: ~/Library/Application Support/weathr/config.toml");
            eprintln!("  Windows: %APPDATA%\\weathr\\config.toml");
            eprintln!("\nExample config.toml:");
            eprintln!("  [location]");
            eprintln!("  latitude = 52.52");
            eprintln!("  longitude = 13.41");
            eprintln!("  auto = false  # Set to true to auto-detect location");
            eprintln!();
            Config::default()
        }
    };

    // CLI Overrides
    if cli.auto_location {
        config.location.auto = true;
    }
    if cli.hide_location {
        config.location.hide = true;
    }
    if cli.hide_hud {
        config.hide_hud = true;
    }
    if cli.imperial {
        config.units = weather::WeatherUnits::imperial();
    }
    if cli.metric {
        config.units = weather::WeatherUnits::metric();
    }
    if cli.silent {
        config.silent = true;
    }

    let lat_from_env = std::env::var(config::ENV_LATITUDE).is_ok();
    let lon_from_env = std::env::var(config::ENV_LONGITUDE).is_ok();
    if lat_from_env || lon_from_env {
        info(
            config.silent,
            &format!(
                "Location overridden via environment: ({:.4}, {:.4})",
                config.location.latitude, config.location.longitude
            ),
        );
    }

    if !config.location.auto
        && config.location.latitude == config::default_latitude()
        && config.location.longitude == config::default_longitude()
        && !lat_from_env
        && !lon_from_env
    {
        eprintln!("Warning: No location set, defaulting to Berlin (52.52, 13.41).");
    }

    let mut launch_location = None;
    // Auto-detect location if enabled
    if config.location.auto {
        info(config.silent, "Auto-detecting location...");
        match geolocation::detect_location().await {
            Ok(detected) => {
                let geo_loc = &detected.location;
                if let Some(city) = &geo_loc.city {
                    info(
                        config.silent,
                        &format!(
                            "Location detected: {} ({:.4}, {:.4})",
                            city, geo_loc.latitude, geo_loc.longitude
                        ),
                    );
                } else {
                    info(
                        config.silent,
                        &format!(
                            "Location detected: {:.4}, {:.4}",
                            geo_loc.latitude, geo_loc.longitude
                        ),
                    );
                }
                config.location.latitude = geo_loc.latitude;
                config.location.longitude = geo_loc.longitude;
                config.location.city = geo_loc.city.clone();
                launch_location = Some(detected);
            }
            Err(e) => {
                eprintln!("{}", e.user_friendly_message());
            }
        }
    }

    // Resolve city name via reverse geocoding when needed but not yet known
    if config.location.city.is_none()
        && !config.location.hide
        && matches!(
            config.location.display,
            config::LocationDisplay::City | config::LocationDisplay::Mixed
        )
    {
        info(config.silent, "Resolving city name...");
        if let Some(city) = geolocation::reverse_geocode(
            config.location.latitude,
            config.location.longitude,
            &config.location.city_name_language,
        )
        .await
        {
            info(config.silent, &format!("City resolved: {}", city));
            config.location.city = Some(city);
        }
    }

    let mut renderer = open_renderer();

    let (term_width, term_height) = renderer.get_size();

    let mut app = app::App::new(
        &config,
        app::SimulationOptions {
            condition: cli.simulate,
            night: cli.night || cli.fireworks,
            holiday: if cli.christmas {
                Some(holiday::Holiday::christmas())
            } else if cli.fireworks {
                Some(holiday::Holiday::national_day())
            } else if cli.neighbours {
                Some(holiday::Holiday::neighbours_party())
            } else if cli.music {
                Some(holiday::Holiday::music_day())
            } else if cli.candlemas {
                Some(holiday::Holiday::candlemas())
            } else if cli.may_day {
                Some(holiday::Holiday::may_day())
            } else {
                None
            },
            demo: cli.demo,
            day: cli.day,
            arcane: cli.arcane,
        },
        launch_location.as_ref(),
        cli.leaves,
        term_width,
        term_height,
    );

    let result = tokio::select! {
        res = app.run(&mut renderer) => res,
        _ = tokio::signal::ctrl_c() => {
            Ok(())
        }
    };

    renderer.cleanup()?;

    if let Err(e) = result {
        eprintln!("Application error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_flag_parses_positive_days() {
        let cli = Cli::try_parse_from(["weathr", "--day", "12"]).unwrap();
        assert_eq!(cli.day.map(NonZeroU16::get), Some(12));
    }

    #[test]
    fn test_day_flag_refuses_zero() {
        assert!(Cli::try_parse_from(["weathr", "--day", "0"]).is_err());
    }

    #[test]
    fn test_day_flag_refuses_huge_days() {
        assert!(Cli::try_parse_from(["weathr", "--day", "100000000"]).is_err());
    }

    #[test]
    fn test_help_lists_day_flag() {
        let help = Cli::command().render_help().to_string();
        assert!(help.contains("--day <N>"));
    }

    #[test]
    fn test_arcane_flag_parses_but_stays_out_of_help() {
        let cli = Cli::try_parse_from(["weathr", "--arcane"]).unwrap();
        assert!(cli.arcane);
        let help = Cli::command().render_long_help().to_string();
        assert!(!help.contains("arcane"));
    }

    #[test]
    fn test_help_hides_today_flag() {
        let help = Cli::command().render_long_help().to_string();
        assert!(!help.contains("--today"));
    }

    #[cfg(not(feature = "dev-date"))]
    #[test]
    fn test_today_flag_is_unknown_without_dev_date() {
        let err = Cli::try_parse_from(["weathr", "--today", "2026-12-01"])
            .err()
            .unwrap();
        assert_eq!(err.kind(), clap::error::ErrorKind::UnknownArgument);
    }

    #[cfg(not(feature = "dev-date"))]
    #[test]
    fn test_animation_flag_is_unknown_without_dev_date() {
        let err = Cli::try_parse_from(["weathr", "--animation"])
            .err()
            .unwrap();
        assert_eq!(err.kind(), clap::error::ErrorKind::UnknownArgument);
        let help = Cli::command().render_long_help().to_string();
        assert!(!help.contains("--animation"));
    }

    #[cfg(feature = "dev-date")]
    #[test]
    fn test_animation_flag_parses() {
        let cli = Cli::try_parse_from(["weathr", "--animation"]).unwrap();
        assert!(cli.animation);
        assert!(!Cli::try_parse_from(["weathr"]).unwrap().animation);
    }

    #[cfg(feature = "dev-date")]
    #[test]
    fn test_help_lists_animation_flag() {
        let help = Cli::command().render_help().to_string();
        assert!(help.contains("--animation"));
    }

    #[cfg(feature = "dev-date")]
    #[test]
    fn test_today_flag_parses_a_date() {
        let cli = Cli::try_parse_from(["weathr", "--today", "2026-12-01"]).unwrap();
        assert_eq!(cli.today, chrono::NaiveDate::from_ymd_opt(2026, 12, 1));
    }

    #[cfg(feature = "dev-date")]
    #[test]
    fn test_today_flag_refuses_an_invalid_date() {
        let err = Cli::try_parse_from(["weathr", "--today", "2026-13-01"])
            .err()
            .unwrap();
        assert_eq!(err.kind(), clap::error::ErrorKind::ValueValidation);
    }
}
