//! The options of a run, as in Python's command line (`python -m econ_sim`),
//! turned into a config.

use clap::Args;
use econ_core::config::{configs_dir, default_config, standard_region, Config, ScheduledEvent, Standard};
use econ_core::quarters::Every;
use econ_core::starts;

/// Years a run covers unless --years, --months or a --config says otherwise.
pub const YEARS: i64 = 10;

/// How often results are shown (`quarters::Every`).
#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Each quarter: what happened in it added up, what there is as it ends,
    /// prices and shares averaged
    Quarter,
    /// Each month, as the simulation goes
    Month,
}

/// The size of the standard region.
#[derive(clap::ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// About a million people (2,460 villages, 98 market towns)
    #[default]
    #[value(name = "1m")]
    Million,
    /// About 100,000 people (240 villages, 10 market towns): quicker
    #[value(name = "100k")]
    HundredThousand,
    /// About 10,000,000 people (24,600 villages, 984 market towns), read from
    /// rust/configs/regions/region10m.json: export it first with
    /// `python scripts/export_config.py --large` (7 MB, so not kept in git)
    #[value(name = "10m")]
    TenMillion,
}
use econ_core::region::{region, RegionSettings};

#[derive(Args, Clone, Debug, Default)]
pub struct RunArgs {
    /// A config exported from Python (scripts/export_config.py), such as a
    /// region; default: the standard region (or one village, with
    /// --population or --land)
    #[arg(long, value_name = "FILE")]
    pub config: Option<String>,
    /// The standard region's size, when no config is given
    #[arg(long, value_enum, default_value_t = Size::Million)]
    pub size: Size,
    /// How many years to simulate, e.g. 10, 50 or 100 (default: 10; a run of
    /// more years begins with the same ones)
    #[arg(long, conflicts_with = "months", value_parser = clap::value_parser!(i64).range(1..=1000))]
    pub years: Option<i64>,
    /// How many months to simulate, instead of years
    #[arg(long)]
    pub months: Option<i64>,
    /// Show and write results each quarter or each month (default: quarter;
    /// for `records` and `places`, month). People make their decisions every
    /// month either way
    #[arg(long, value_enum)]
    pub every: Option<Step>,
    /// Repeat with this many seeds and average
    #[arg(long, default_value_t = 1)]
    pub runs: usize,
    /// Random seed of the first run (default: the config's, 42)
    #[arg(long)]
    pub seed: Option<i64>,
    /// Calendar month to start in, 1-12
    #[arg(long)]
    pub start_month: Option<i64>,
    /// Force an event, e.g. drought@4; in a region, drought@4@20,10,8 strikes
    /// the places within 8 km of (20, 10) km on the map; repeatable
    #[arg(long = "event", value_name = "NAME@MONTH[@X,Y,KM]")]
    pub events: Vec<String>,
    /// Only the forced events happen
    #[arg(long)]
    pub no_random_events: bool,
    /// The village never has a council (no taxes, reserve or relief)
    #[arg(long)]
    pub no_council: bool,
    /// The council gives no famine relief
    #[arg(long)]
    pub no_relief: bool,
    /// The council employs no healers
    #[arg(long)]
    pub no_healthcare: bool,
    /// No council at the start; one forms once the village has had 500 people for 6 months
    #[arg(long)]
    pub council_forms_later: bool,
    /// No lord: no demesne, labour services or barn
    #[arg(long)]
    pub no_lord: bool,
    /// The lord opens his barn to the hungry in a famine
    #[arg(long)]
    pub lord_charity: bool,
    /// The state takes no tax
    #[arg(long)]
    pub no_state_tax: bool,
    /// The state remits its tax in a famine year
    #[arg(long)]
    pub remit_tax: bool,
    /// No merchants: grain neither leaves for nor comes from the town
    #[arg(long)]
    pub no_town: bool,
    /// Nobody leaves the village or comes to it
    #[arg(long)]
    pub no_migration: bool,
    /// Kin don't give each other grain
    #[arg(long)]
    pub no_kin_help: bool,
    /// A drought (or good year) doesn't make another the next year likelier
    #[arg(long)]
    pub no_drought_runs: bool,
    /// Families have minds of their own: traits, memory and expectations
    /// (Rust only; see MindsConfig), instead of all following the rules
    #[arg(long)]
    pub minds: bool,
    /// On a map with towns: townsfolk help in the villages' fields at
    /// harvest and come home with grain (Rust only; see HarvestHandsConfig)
    #[arg(long)]
    pub harvest_hands: bool,
    /// On a map with towns: families fleeing a famine go to the towns, where
    /// crowding brings fevers (Rust only; see RefugeesConfig)
    #[arg(long)]
    pub refugees: bool,
    /// Villagers at the start, in one village instead of the standard region;
    /// with --region, people in an average village of the plain
    #[arg(long)]
    pub population: Option<i64>,
    /// Farmland in plots (one village, not a region)
    #[arg(long)]
    pub land: Option<f64>,
    /// A region of this many villages on a map, with hills, woods, a river,
    /// market towns and roads (laid out by the Rust engine: the same kind of
    /// region as Python's, not the same map; for Python's map use --config)
    #[arg(long, value_name = "VILLAGES")]
    pub region: Option<usize>,
    /// Market towns in the region (default: one for every 25 villages)
    #[arg(long)]
    pub towns: Option<usize>,
    /// Lay out a different region
    #[arg(long, default_value_t = 1)]
    pub map_seed: i64,
    /// Months of food in store at the start
    #[arg(long)]
    pub food_months: Option<f64>,
    /// Start from this starting point (econ-sim starts --list shows them)
    #[arg(long, value_name = "NAME")]
    pub start: Option<String>,
    /// Set a parameter, e.g. --set lord.demesne=0.4; a path through a list
    /// changes the item named, or every item (--set villages.City.population=20000,
    /// --set events.plague.chance=0); repeatable
    #[arg(long = "set", value_name = "PATH=VALUE")]
    pub sets: Vec<String>,
    /// Scale a parameter, e.g. --scale villages.population=0.8 (every place);
    /// repeatable
    #[arg(long = "scale", value_name = "PATH=FACTOR")]
    pub scales: Vec<String>,
    /// How much the log (log.txt) tells: 1, only what touched much of the
    /// region (and forced events); 2, also notable events and towns; 3, also
    /// single places; 4, everything
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=4))]
    pub log_level: u8,
    /// Threads to run the runs on (default: all cores)
    #[arg(long)]
    pub workers: Option<usize>,
    /// Folder for the CSV files
    #[arg(long, default_value = "output")]
    pub out: String,
    /// Show the events that can happen, then exit
    #[arg(long)]
    pub list_events: bool,
}

impl RunArgs {
    /// The config these options describe (the forced events not included).
    pub fn config(&self) -> Result<Config, String> {
        // The standard region, unless a config is given or the options lay
        // out something else from the one village.
        let one_village = self.population.is_some() || self.land.is_some() || self.region.is_some();
        let mut config = match &self.config {
            Some(path) => Config::from_file(path).map_err(|e| e.to_string())?,
            None if one_village => default_config(),
            None => match self.size {
                Size::Million => standard_region(Standard::Million),
                Size::HundredThousand => standard_region(Standard::HundredThousand),
                Size::TenMillion => {
                    let path = configs_dir().join("regions").join("region10m.json");
                    Config::from_file(&path)
                        .map_err(|e| format!("{e}; export it with: python scripts/export_config.py --large"))?
                }
            },
        };
        match (self.years, self.months) {
            (Some(y), _) => config.months = 12 * y,
            (None, Some(m)) => config.months = m,
            (None, None) => {}
        }
        if let Some(s) = self.seed {
            config.seed = s;
        }
        if let Some(s) = self.start_month {
            config.start_month = s;
        }
        if let Some(villages) = self.region {
            if self.land.is_some() {
                return Err("--land sets one village's land; in a region each village has land for its size".into());
            }
            let settings = RegionSettings {
                villages,
                towns: self.towns,
                seed: self.map_seed,
                mean_size: self.population.map_or(RegionSettings::default().mean_size, |p| p as f64),
                ..RegionSettings::default()
            };
            // Villages get land at the usual density for their size.
            let mut usual = default_config().villages[0].clone();
            if let Some(f) = self.food_months {
                usual.initial_food_months = f;
            }
            config.villages = vec![usual];
            config = region(&settings, &config)?;
        } else if self.population.is_some() || self.land.is_some() {
            if config.villages.len() != 1 {
                return Err(
                    "--population and --land set one village's size; in a region each village has its own".into()
                );
            }
            let village = &mut config.villages[0];
            if let Some(p) = self.population {
                village.population = p;
            }
            if let Some(l) = self.land {
                village.land = l;
            }
        }
        if let Some(f) = self.food_months {
            for village in config.villages.iter_mut().filter(|v| v.kind == "village") {
                village.initial_food_months = f;
            }
        }
        if self.no_random_events {
            config.random_events = false;
        }
        if self.no_council {
            config.council.enabled = false;
        }
        if self.no_relief {
            config.council.relief = false;
        }
        if self.council_forms_later {
            config.council.established_at_start = false;
        }
        if self.no_healthcare {
            config.healthcare.enabled = false;
        }
        if self.no_lord {
            config.lord.enabled = false;
        }
        if self.lord_charity {
            config.lord.charity_in_famine = true;
        }
        if self.no_state_tax {
            config.state.enabled = false;
        }
        if self.remit_tax {
            config.state.remit_in_famine = true;
        }
        if self.no_town {
            config.town.enabled = false;
        }
        if self.no_migration {
            config.migration.enabled = false;
        }
        if self.no_kin_help {
            config.work.kin_share = 0.0;
        }
        if self.minds {
            config.minds.enabled = true;
        }
        if self.harvest_hands {
            config.harvest_hands.enabled = true;
        }
        if self.refugees {
            config.refugees.enabled = true;
        }
        if self.no_drought_runs {
            for event in config.events.iter_mut() {
                event.repeat_chance = None;
            }
        }
        // Last, the starting point and the changes asked for, which may
        // change any of the above.
        if let Some(name) = &self.start {
            config = starts::apply(&config, &starts::find(name)?)?;
        }
        self.changed(config)
    }

    /// `config` with the --set and --scale changes made.
    pub fn changed(&self, config: Config) -> Result<Config, String> {
        let sets = self.sets.iter().map(|s| starts::parse_set(s)).collect::<Result<Vec<_>, _>>()?;
        let scales = self.scales.iter().map(|s| starts::parse_scale(s)).collect::<Result<Vec<_>, _>>()?;
        if sets.is_empty() && scales.is_empty() {
            return Ok(config);
        }
        starts::change(&config, &sets, &scales)
    }

    /// `config` over `YEARS`, unless the options say how long to run.
    pub fn over_the_years(&self, mut config: Config) -> Config {
        if self.years.is_none() && self.months.is_none() {
            config.months = 12 * YEARS;
        }
        config
    }

    /// How often to show results: as --every says, or `usual`.
    pub fn every_or(&self, usual: Every) -> Every {
        match self.every {
            Some(Step::Quarter) => Every::Quarter,
            Some(Step::Month) => Every::Month,
            None => usual,
        }
    }

    /// The forced events.
    pub fn forced(&self) -> Result<Vec<ScheduledEvent>, String> {
        self.events.iter().map(|text| parse_event(text)).collect()
    }
}

/// NAME@MONTH or NAME@MONTH@X,Y,KM.
pub fn parse_event(text: &str) -> Result<ScheduledEvent, String> {
    let expected = || format!("--event {text:?}: expected NAME@MONTH, e.g. drought@4, or NAME@MONTH@X,Y,KM");
    let mut parts = text.splitn(3, '@');
    let name = parts.next().unwrap_or("").trim().replace(' ', "_");
    let month = parts.next().ok_or_else(expected)?;
    if month.is_empty() || !month.chars().all(|c| c.is_ascii_digit()) {
        return Err(expected());
    }
    let near = match parts.next() {
        Some(place) => {
            let values: Vec<f64> = place
                .split(',')
                .map(|p| p.trim().parse::<f64>())
                .collect::<Result<_, _>>()
                .map_err(|_| format!("--event {text:?}: expected a place as X,Y,KM, e.g. drought@4@20,10,8"))?;
            if values.len() != 3 {
                return Err(format!("--event {text:?}: expected a place as X,Y,KM, e.g. drought@4@20,10,8"));
            }
            Some((values[0], values[1], values[2]))
        }
        None => None,
    };
    Ok(ScheduledEvent { event: name, month: month.parse().map_err(|_| expected())?, village: None, near })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_read_with_its_month_and_place() {
        let e = parse_event("drought@4").unwrap();
        assert_eq!((e.event.as_str(), e.month, e.near), ("drought", 4, None));
        let e = parse_event("drought@4@20,10,8").unwrap();
        assert_eq!(e.near, Some((20.0, 10.0, 8.0)));
        assert!(parse_event("drought").is_err());
        assert!(parse_event("drought@x").is_err());
        assert!(parse_event("drought@4@1,2").is_err());
    }

    #[test]
    fn options_change_only_what_they_name() {
        let args = RunArgs { no_council: true, months: Some(12), ..Default::default() };
        let config = args.config().unwrap();
        let default = default_config();
        assert!(!config.council.enabled);
        assert_eq!(config.months, 12);
        assert_eq!(config.lord, default.lord);
    }

    #[test]
    fn a_run_covers_the_years_asked_for_or_ten() {
        let months = |args: RunArgs| args.over_the_years(args.config().unwrap()).months;
        assert_eq!(months(RunArgs { years: Some(100), ..Default::default() }), 1200);
        assert_eq!(months(RunArgs { months: Some(7), ..Default::default() }), 7);
        assert_eq!(months(RunArgs::default()), 120);
        assert_eq!(RunArgs::default().every_or(Every::Quarter), Every::Quarter);
        let by_month = RunArgs { every: Some(Step::Month), ..Default::default() };
        assert_eq!(by_month.every_or(Every::Quarter), Every::Month);
    }
}
