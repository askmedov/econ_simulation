"""Statistical parity between the Rust engine and the Python model.

    python scripts/parity.py setup              # starting states, 200 seeds per setting
    python scripts/parity.py village            # the village settings, 100 seeds each
    python scripts/parity.py region             # the region settings
    python scripts/parity.py village --only drought --runs 300

Both engines run the same config (written from Python's to a JSON file the
Rust engine reads) over the same number of seeds; the draws differ, so the
runs are compared in distribution: for each measure, the mean over runs in
each engine, the difference, and Welch's t (the difference over its
standard error). A measure passes when |t| is at most 3 (or, when neither
engine varies, when they agree exactly). Prints a table per setting;
`--markdown` prints it for PLAN.md. Exit code 1 if anything fails.

Needs the Rust engine built: cargo build --release (in rust/).
"""

from __future__ import annotations

import argparse
import dataclasses
import io
import json
import math
import os
import subprocess
import sys
import tempfile
from dataclasses import replace
from multiprocessing import Pool
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from econ_sim import households as households_module  # noqa: E402
from econ_sim.config import Config, CouncilConfig, LordConfig, MigrationConfig, ScheduledEvent, TownConfig, VillageConfig  # noqa: E402
from econ_sim.geography import RegionSettings, region  # noqa: E402
from econ_sim.metrics import flat  # noqa: E402
from econ_sim.simulation import Simulation  # noqa: E402

RUST = ROOT / "rust" / "target" / "release" / "econ-sim"


# ---------------------------------------------------------------------------
# Settings


@dataclasses.dataclass
class Setting:
    name: str
    config: Config
    forced: tuple[ScheduledEvent, ...] = ()
    runs: int = 100


def village_settings() -> list[Setting]:
    base = Config()
    return [
        Setting("default village", base),
        Setting("drought@4, paired", base, (ScheduledEvent("drought", 4),)),
        Setting("no council", replace(base, council=CouncilConfig(enabled=False))),
        Setting("no lord", replace(base, lord=LordConfig(enabled=False))),
        Setting("no town", replace(base, town=TownConfig(enabled=False))),
        Setting("no migration", replace(base, migration=MigrationConfig(enabled=False))),
        Setting("small village", replace(base, villages=(VillageConfig(population=100, land=35),))),
        Setting("40 years", replace(base, months=480), runs=40),
        # Without random events the runs vary far less (no plague or famine in
        # some seeds and not others), so these are the sharpest checks of the
        # month itself, and of what a drought alone does.
        Setting("no random events, 5 years", replace(base, months=60, random_events=False)),
        Setting("drought@4 alone, paired", replace(base, random_events=False), (ScheduledEvent("drought", 4),)),
    ]


def region_settings() -> list[Setting]:
    base = Config()
    region20 = region(RegionSettings(villages=20, mean_size=300), base)
    city = region(RegionSettings(villages=45, mean_size=250, towns=3, seed=3), base)
    region100 = region(RegionSettings(villages=100, seed=1), base)
    return [
        Setting("region of 20 villages", region20, runs=60),
        Setting("region of 20, 10 years", replace(region(RegionSettings(villages=20, mean_size=300, seed=2), base),
                                                  months=120), runs=30),
        Setting("region with a city and 3 towns", city, runs=40),
        Setting("100 villages, drought over the west", region100, (ScheduledEvent("drought", 4, near=(0.0, 12.0, 11.0)),),
                runs=30),
        # On a map the weather is nearly one draw for the whole region, so a
        # few region-wide droughts or cold years dominate the runs above;
        # without random events the map's own workings are compared sharply.
        Setting("region of 20, no random events", replace(region20, random_events=False), runs=100),
        Setting("city and 3 towns, no random events", replace(city, random_events=False), runs=40),
        Setting("100 villages, drought over the west alone", replace(region100, random_events=False),
                (ScheduledEvent("drought", 4, near=(0.0, 12.0, 11.0)),), runs=60),
    ]


def setup_settings() -> list[Setting]:
    base = Config()
    return [
        Setting("default village", base, runs=200),
        Setting("small village", replace(base, villages=(VillageConfig(population=100, land=35),)), runs=300),
        Setting("region with a city and 3 towns", region(RegionSettings(villages=45, mean_size=250, towns=3, seed=3), base),
                runs=60),
    ]


# ---------------------------------------------------------------------------
# Running both engines


def write_config(config: Config) -> str:
    """The config for the Rust engine, with its families following the rules,
    no garrison in the stronghold, no crafts beyond the village's four,
    neither town lenders nor a moving interest rate, no better ways of
    working found, no wages tied by trade, merchants who pay a village its
    own price, no limit to the people beyond, no coal, no price on thin
    woods, no longer lives for the rich, no planned families and no new
    villages or towns: this model has none of them, so parity is checked without
    them."""
    handle = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False)
    rules = replace(
        config,
        minds=replace(config.minds, enabled=False),
        state=replace(config.state, garrison=0.0),
        crafts=replace(config.crafts, enabled=False),
        finance=replace(config.finance, enabled=False),
        technology=replace(config.technology, enabled=False),
        town=replace(config.town, wage_ties=False, merchants_bid=False),
        around=replace(config.around, enabled=False),
        coal=replace(config.coal, enabled=False),
        lives=replace(config.lives, enabled=False),
        planning=replace(config.planning, enabled=False),
        settling=replace(config.settling, enabled=False),
        new_towns=replace(config.new_towns, enabled=False),
        dues=replace(config.dues, enabled=False),
        environment=replace(config.environment, thin_woods_cost=False),
    )
    json.dump(json.loads(json.dumps(dataclasses.asdict(rules))), handle)
    handle.close()
    return handle.name


def event_text(e: ScheduledEvent) -> str:
    return f"{e.event}@{e.month}" + (f"@{e.near[0]},{e.near[1]},{e.near[2]}" if e.near else "")


def rust(command: str, setting: Setting) -> str:
    if not RUST.exists():
        raise SystemExit(f"{RUST} not found: build it with `cargo build --release` in rust/")
    path = write_config(setting.config)
    try:
        args = [str(RUST), command, "--config", path, "--runs", str(setting.runs)]
        for e in setting.forced:
            args += ["--event", event_text(e)]
        return subprocess.run(args, check=True, capture_output=True, text=True).stdout
    finally:
        os.unlink(path)


def python_state(world) -> dict:
    """The world's starting state, as the Rust engine dumps it."""
    pop, hh = world.population, world.households
    return {
        "population": {k: getattr(pop, k).tolist() for k in
                       ("count", "age_months", "female", "health", "skill", "location", "household", "job", "married", "couple")},
        "households": {k: getattr(hh, k).tolist() for k in ("location", "money", "land", "grain", "animals", "debt", "lent", "kin")},
        "land": world.land.tolist(), "prices": world.prices.tolist(), "wage_level": world.wage_level.tolist(),
        "stock": world.stock.tolist(), "cash": world.cash.tolist(), "tools": world.tools.tolist(),
        "orders": world.orders.tolist(),
        "council": {"formed": world.council.formed.tolist(), "treasury": world.council.treasury.tolist(),
                    "reserve": world.council.reserve.tolist()},
        "town_level": world.town.level, "woods": world.woods.tolist(), "woods_capacity": world.woods_capacity.tolist(),
        "dealers_grain": world.dealers_grain.tolist(), "dealers_cash": world.dealers_cash.tolist(),
    }


def _python_world(config: Config) -> dict:
    return python_state(Simulation(config).world)


def _python_records(job) -> tuple[list[dict], list[dict]]:
    """One seed's records (and per-place series), both arms if paired."""
    config, forced = job
    rows, places = [], []
    for arm, c in [("base", config)] + ([("event", replace(config, scheduled_events=config.scheduled_events + forced))]
                                       if forced else []):
        sim = Simulation(c)
        sim.run()
        rows += [{"arm": arm, "seed": c.seed, **flat(r)} for r in sim.records]
        places.append({"arm": arm, "seed": c.seed, "places": {k: v.tolist() for k, v in sim.place_series().items()}})
    return rows, places


def python_worlds(setting: Setting) -> list[dict]:
    configs = [replace(setting.config, seed=setting.config.seed + i) for i in range(setting.runs)]
    with Pool() as pool:
        return pool.map(_python_world, configs)


def python_runs(setting: Setting) -> tuple[list[dict], list[dict]]:
    """Every month of every run, and each run's per-place series."""
    jobs = [(replace(setting.config, seed=setting.config.seed + i), setting.forced) for i in range(setting.runs)]
    with Pool() as pool:
        results = pool.map(_python_records, jobs, chunksize=1)
    return [row for rows, _ in results for row in rows], [p for _, places in results for p in places]


def python_records(setting: Setting) -> list[dict]:
    return python_runs(setting)[0]


def rust_places(setting: Setting) -> list[dict]:
    return [json.loads(line) for line in rust("places", setting).splitlines()]


def rust_records(setting: Setting) -> list[dict]:
    import csv

    reader = csv.DictReader(io.StringIO(rust("records", setting)))
    rows = []
    for row in reader:
        rows.append({k: (v if k in ("arm", "events") else float(v)) for k, v in row.items()})
    return rows


# ---------------------------------------------------------------------------
# Measures


def gini(values: np.ndarray) -> float:
    values = np.sort(np.maximum(values, 0.0))
    if values.sum() <= 0:
        return 0.0
    n = len(values)
    return float((2 * np.arange(1, n + 1) - n - 1).dot(values) / (n * values.sum()))


def setup_measures(state: dict, config: Config) -> dict[str, float]:
    """What a starting state looks like, in numbers that should agree in distribution."""
    pop = {k: np.asarray(v) for k, v in state["population"].items()}
    hh = {k: np.asarray(v, dtype=np.float64) for k, v in state["households"].items()}
    count = pop["count"].astype(np.float64)
    years = pop["age_months"] // 12
    people = count.sum()
    size = np.bincount(pop["household"], weights=count, minlength=len(hh["location"]))
    living = size > 0
    adults = years >= 18
    holders = living & (hh["land"] > 0)
    jobs = pop["job"]
    nb = len(config.businesses)
    working = (jobs >= 0) & (jobs < nb)
    out = {
        "people": people,
        "mean age": float((years * count).sum() / people),
        "children (under 15)": float(count[years < 15].sum() / people),
        "old (60 and over)": float(count[years >= 60].sum() / people),
        "women": float(count[pop["female"].astype(bool)].sum() / people),
        "households": float(living.sum()),
        "household size": float(size[living].mean()),
        "largest household": float(size.max()),
        "people living alone": float((size == 1).sum() / living.sum()),
        "adults married": float(count[adults & pop["married"].astype(bool)].sum() / count[adults].sum()),
        "couples": float(len(np.unique(pop["couple"][pop["couple"] >= 0]))),
        "families with kin": float((hh["kin"][living] >= 0).mean()),
        "landless families": float(1.0 - holders.sum() / living.sum()),
        "plots per holder": float(hh["land"][holders].mean()),
        "land gini": gini(hh["land"][living]),
        "animals": float(hh["animals"].sum()),
        "animals gini": gini(hh["animals"][living]),
        "coins": float(hh["money"].sum()),
        "coins gini": gini(hh["money"][living]),
        "grain": float(hh["grain"].sum()),
        "grain gini": gini(hh["grain"][living]),
        "wage": float(np.mean(state["wage_level"])),
        "town level": float(state["town_level"]),
        "woods": float(np.sum(state["woods"])),
        "treasury": float(np.sum(state["council"]["treasury"])),
        "reserve": float(np.sum(state["council"]["reserve"])),
        "dealers' grain": float(np.sum(state["dealers_grain"])),
        "business cash": float(np.sum(state["cash"])),
        "officials": float(count[jobs == nb].sum()),
        "healers": float(count[jobs == nb + 1].sum()),
    }
    for b, spec in enumerate(config.businesses):
        out[f"share {spec.name}"] = float(count[jobs == b].sum() / max(count[working].sum(), 1.0))
    for p, spec in enumerate(config.products):
        out[f"price {spec.name}"] = float(np.mean(np.asarray(state["prices"])[:, p]))
    return out


RUN_MEASURES = (
    "population at the end", "births", "deaths", "emigrants", "immigrants", "weddings", "grain price", "wage", "ration",
    "poorest fifth's ration", "landless ration", "underfed share", "health", "treasury", "reserve", "food in store",
    "debt at the end", "animals at the end", "land sold", "coins in families' hands", "lowest ration", "highest grain price",
)


def run_measures(rows: list[dict]) -> dict[str, float]:
    """One run's totals and monthly means."""
    def col(name):
        return np.array([float(r[name]) for r in rows])

    pop = col("population")
    return {
        "population at the end": pop[-1],
        "births": col("births").sum(),
        "deaths": col("deaths").sum(),
        "emigrants": col("emigrants").sum(),
        "immigrants": col("immigrants").sum(),
        "weddings": col("weddings").sum(),
        "grain price": col("food_price").mean(),
        "wage": col("wage").mean(),
        "ration": col("ration").mean(),
        "poorest fifth's ration": col("poorest_fifth_ration").mean(),
        "landless ration": col("landless_ration").mean(),
        "underfed share": (col("underfed") / np.maximum(pop, 1)).mean(),
        "health": col("avg_health").mean(),
        "treasury": col("treasury").mean(),
        "reserve": col("food_reserve").mean(),
        "food in store": col("food_stock").mean(),
        "debt at the end": col("debt")[-1],
        "animals at the end": col("animals")[-1],
        "land sold": col("land_sold").sum(),
        "coins in families' hands": col("savings").mean(),
        "lowest ration": col("ration").min(),
        "highest grain price": col("food_price").max(),
        "town people": col("town_people").mean(),
        "town ration": col("town_ration").mean(),
        "grain sent to town": col("grain_exported").sum(),
        "wool coins": col("wool_sold").sum(),
        "grain between towns": col("grain_between_towns").sum(),
    }


def paired_measures(base: list[dict], event: list[dict]) -> dict[str, float]:
    def col(rows, name):
        return np.array([float(r[name]) for r in rows])

    return {
        "extra deaths": (col(event, "deaths") - col(base, "deaths")).sum(),
        "fewer births": (col(base, "births") - col(event, "births")).sum(),
        "population change": col(event, "population")[-1] - col(base, "population")[-1],
        "price peak with": col(event, "food_price").max(),
        "lowest ration with": col(event, "ration").min(),
        "extra emigrants": (col(event, "emigrants") - col(base, "emigrants")).sum(),
    }


def place_groups(config: Config, forced: tuple[ScheduledEvent, ...]) -> dict[str, np.ndarray]:
    """Groups of places to compare: villages and towns, villages by
    terrain, and with a drought over part of the map, where it struck."""
    kind = np.array([v.kind for v in config.villages])
    terrain = np.array([v.terrain for v in config.villages])
    x = np.array([v.x for v in config.villages])
    y = np.array([v.y for v in config.villages])
    groups = {"villages": kind == "village", "towns": kind == "town"}
    for t in dict.fromkeys(terrain[kind == "village"]):
        groups[f"{t} villages"] = (kind == "village") & (terrain == t)
    struck = np.zeros(len(kind), dtype=bool)
    for e in forced:
        if e.near is not None:
            struck |= np.hypot(x - e.near[0], y - e.near[1]) <= e.near[2]
    if struck.any() and not struck.all():
        groups["struck places"] = struck
        groups["places elsewhere"] = ~struck
    return {name: mine for name, mine in groups.items() if mine.any()}


def place_measures(runs: list[dict], config: Config, forced: tuple[ScheduledEvent, ...]) -> list[dict[str, float]]:
    """Per run (and pair): deaths, the worst month, the grain price, leavers,
    grain sent to town and wool coins, for each group of places."""
    groups = place_groups(config, forced)
    start = np.array([v.population for v in config.villages], dtype=np.float64)
    by_seed: dict[tuple[str, float], dict] = {(r["arm"], float(r["seed"])): r["places"] for r in runs}
    out = []
    for (arm, seed), series in sorted(by_seed.items()):
        if arm != "base":
            continue
        s_ = {k: np.asarray(v, dtype=np.float64) for k, v in series.items()}
        m: dict[str, float] = {}
        for name, mine in groups.items():
            people = s_["population"][:, mine]
            w = np.maximum(people, 1e-9)
            per_1000 = 1000.0 / start[mine].sum()
            m[f"deaths per 1,000, {name}"] = s_["deaths"][:, mine].sum() * per_1000
            m[f"people at the end, {name}"] = people[-1].sum()
            m[f"worst month, {name}"] = ((s_["ration"][:, mine] * w).sum(axis=1) / w.sum(axis=1)).min()
            m[f"grain price, {name}"] = ((s_["food_price"][:, mine] * w).sum(axis=1) / w.sum(axis=1)).mean()
            m[f"left per 1,000, {name}"] = s_["left"][:, mine].sum() * per_1000
            if "town" not in name:
                years = s_["sent"].shape[0] / 12
                m[f"grain sent per head a year, {name}"] = s_["sent"][:, mine].sum() / start[mine].sum() / years
                m[f"wool coins per head a year, {name}"] = s_["wool"][:, mine].sum() / start[mine].sum() / years
            if forced:
                e = {k: np.asarray(v, dtype=np.float64) for k, v in by_seed[("event", seed)].items()}
                m[f"extra deaths per 1,000, {name}"] = (e["deaths"][:, mine].sum() - s_["deaths"][:, mine].sum()) * per_1000
        out.append(m)
    return out


def by_run(rows: list[dict]) -> dict[tuple[str, float], list[dict]]:
    runs: dict[tuple[str, float], list[dict]] = {}
    for r in rows:
        runs.setdefault((r["arm"], float(r["seed"])), []).append(r)
    return runs


def measures_of(rows: list[dict], paired: bool) -> list[dict[str, float]]:
    runs = by_run(rows)
    out = []
    for (arm, seed), base in sorted(runs.items()):
        if arm != "base":
            continue
        m = run_measures(base)
        if paired:
            m.update(paired_measures(base, runs[("event", seed)]))
        out.append(m)
    return out


# ---------------------------------------------------------------------------
# Comparing


MONTHLY = ("population", "births", "deaths", "ration", "food_price", "wage", "avg_health", "food_stock", "savings",
           "debt", "animals", "emigrants")


def monthly(rows: list[dict]) -> dict[str, np.ndarray]:
    """Each of the MONTHLY series as (runs x months), baseline runs only."""
    runs = [r for (arm, _), r in sorted(by_run(rows).items()) if arm == "base"]
    return {name: np.array([[float(m[name]) for m in run] for run in runs]) for name in MONTHLY}


def compare_monthly(python: dict[str, np.ndarray], rust_: dict[str, np.ndarray]) -> tuple[int, int, list[str]]:
    """Month by month: how many (measure, month) means differ by more than
    3 standard errors, of how many, and which."""
    beyond, total, which = 0, 0, []
    for name in MONTHLY:
        for month in range(python[name].shape[1]):
            a, b = python[name][:, month], rust_[name][:, month]
            if not a.any() and not b.any():
                continue
            total += 1
            t = welch(a, b)
            if abs(t) > 3:
                beyond += 1
                which.append(f"{name} month {month + 1} (t {t:+.1f})")
    return beyond, total, which


def welch(a: np.ndarray, b: np.ndarray) -> float:
    """Welch's t of the difference in means; 0 when the means agree to
    rounding (a measure that doesn't vary from run to run, such as a
    starting price, differs only in its last bits)."""
    if np.isclose(a.mean(), b.mean(), rtol=1e-9, atol=1e-12):
        return 0.0
    se = math.sqrt(a.var(ddof=1) / len(a) + b.var(ddof=1) / len(b))
    return float((b.mean() - a.mean()) / se) if se > 0 else math.inf


def compare(python: list[dict[str, float]], rust_: list[dict[str, float]], skip_zero: bool = True) -> list[tuple]:
    rows = []
    for key in python[0]:
        a = np.array([m[key] for m in python], dtype=np.float64)
        b = np.array([m[key] for m in rust_], dtype=np.float64)
        if skip_zero and not a.any() and not b.any():
            continue
        t = welch(a, b)
        rows.append((key, a.mean(), b.mean(), t, abs(t) <= 3.0))
    return rows


def show(title: str, rows: list[tuple], runs: int, markdown: bool) -> int:
    failed = sum(not ok for *_, ok in rows)
    status = "ok" if not failed else f"{failed} FAIL"
    if markdown:
        print(f"\n**{title}** ({runs} runs each): {status}\n")
        print("| Measure | Python | Rust | t |")
        print("|---|---|---|---|")
        for key, a, b, t, ok in rows:
            print(f"| {key} | {a:.4g} | {b:.4g} | {t:+.1f}{'' if ok else ' **fail**'} |")
    else:
        print(f"\n{title} ({runs} runs each): {status}")
        print(f"  {'measure':<30}{'Python':>12}{'Rust':>12}{'t':>8}")
        for key, a, b, t, ok in rows:
            print(f"  {key:<30}{a:>12.4g}{b:>12.4g}{t:>+8.1f}{'' if ok else '  FAIL'}")
    return failed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("what", choices=["setup", "village", "region"])
    parser.add_argument("--only", default="", help="settings whose name contains this")
    parser.add_argument("--runs", type=int, default=None, help="runs per setting (default: each setting's)")
    parser.add_argument("--markdown", action="store_true", help="tables for PLAN.md")
    args = parser.parse_args()
    chosen = {"setup": setup_settings, "village": village_settings, "region": region_settings}[args.what]()
    chosen = [s for s in chosen if args.only.lower() in s.name.lower()]
    failed = 0
    for setting in chosen:
        if args.runs:
            setting = replace(setting, runs=args.runs)
        if args.what == "setup":
            python = [setup_measures(state, setting.config) for state in python_worlds(setting)]
            rust_ = [setup_measures(json.loads(line), setting.config) for line in rust("world", setting).splitlines()]
            rows = compare(python, rust_, skip_zero=False)
        else:
            python_rows, python_places = python_runs(setting)
            rust_rows = rust_records(setting)
            rows = compare(measures_of(python_rows, bool(setting.forced)), measures_of(rust_rows, bool(setting.forced)))
            if args.what == "region":
                rows += compare(place_measures(python_places, setting.config, setting.forced),
                                place_measures(rust_places(setting), setting.config, setting.forced))
        failed += show(setting.name, rows, setting.runs, args.markdown)
        if args.what != "setup":
            # Monthly means: by chance about 0.3% lie beyond 3 standard
            # errors; months follow each other, so they come in runs.
            beyond, total, which = compare_monthly(monthly(python_rows), monthly(rust_rows))
            share = beyond / max(total, 1)
            ok = share <= 0.02
            failed += not ok
            note = f"  monthly means: {beyond} of {total} beyond 3 standard errors ({share:.1%})"
            print(note + ("" if ok else "  FAIL") + (f": {', '.join(which[:6])}" if which else ""))
    print(f"\n{'all measures agree' if not failed else f'{failed} measures differ'} (|t| <= 3)")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
