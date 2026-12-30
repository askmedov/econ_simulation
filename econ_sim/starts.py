"""Starting points: the state a region starts from, as changes to its settings.

Every run starts from the settings in `Config`. A starting point changes
some of them: how many people the land holds, what is in the barns, how
much coin there is, who holds the land and what they owe, how worn the
land is, what the lords and the state take, how open the region is. Each
is a list of changes: `set` a parameter to a value, or `scale` it by a
factor. A parameter is named by its path in the config ("lord.demesne");
a path through a list changes every item in it ("villages.population":
every place), or the one with that name ("events.plague.chance"). Scaling
keeps whole numbers whole, and a town's zero store a zero.

The Rust engine reads them from rust/configs/starts.json: `econ-sim --start
NAME` runs from one (with `--set` and `--scale` for changes of your own),
and `econ-sim starts` runs several from the same seeds and compares them.
Python's model does not read them yet.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Start:
    name: str
    about: str
    set: tuple[tuple[str, object], ...] = ()
    scale: tuple[tuple[str, float], ...] = ()


STARTS: tuple[Start, ...] = (
    Start("standard", "The standard settings, as every run starts"),
    Start(
        "after-plague",
        "A plague has just carried off a third of the people: land to spare, labour scarce",
        scale=(("villages.population", 2 / 3),),
    ),
    Start(
        "crowded",
        "Half as many people again as the land feeds well; the soil tired, the woods thinned",
        set=(("environment.initial_soil", 0.85), ("environment.initial_woods", 0.7)),
        scale=(("villages.population", 1.5),),
    ),
    Start(
        "lean-barns",
        "After a bad harvest: a month of food in store, and half the usual savings",
        scale=(("villages.initial_food_months", 0.2), ("money.initial_savings_months", 0.5)),
    ),
    Start(
        "full-barns",
        "After a run of good harvests: a year of food in store",
        scale=(("villages.initial_food_months", 2.4),),
    ),
    Start(
        "short-of-coin",
        "Coin is scarce: a third of the usual savings and business cash",
        scale=(("money.initial_savings_months", 1 / 3), ("money.initial_business_cash_per_worker", 1 / 3)),
    ),
    Start(
        "heavy-lords",
        "The lords and the state take twice as much: twice the demesne and labour days, twice the tax",
        scale=(
            ("lord.demesne", 2.0),
            ("lord.labour_service", 2.0),
            ("state.hearth_tax_months", 2.0),
            ("state.land_tax", 2.0),
        ),
    ),
    Start(
        "free-peasants",
        "No lords, half the tax, and more families holding land",
        set=(("lord.enabled", False), ("land.landless_share", 0.15)),
        scale=(("state.hearth_tax_months", 0.5), ("state.land_tax", 0.5)),
    ),
    Start(
        "unequal",
        "Land in few hands: half the families landless, the rest's holdings more uneven",
        set=(("land.landless_share", 0.5), ("land.holding_spread", 1.2)),
    ),
    Start(
        "in-debt",
        "Landholding families owe a year and a half's wage to the biggest landholders, and have half the usual savings",
        set=(("credit.initial_debt_months", 18.0),),
        scale=(("money.initial_savings_months", 0.5),),
    ),
    Start(
        "war-torn",
        "After a war: a seventh of the people gone, the rest weakened, barns and herds plundered",
        set=(("health.initial", (55.0, 90.0)), ("livestock.initial_herds", 0.5)),
        scale=(("villages.population", 0.85), ("villages.initial_food_months", 0.4)),
    ),
    Start(
        "worn-land",
        "Soil worn out and woods cut back by generations of crowding",
        set=(("environment.initial_soil", 0.75), ("environment.initial_woods", 0.5)),
    ),
    Start(
        "open-trade",
        "Good roads and rivers: carting costs halved, twice the grain trade beyond the region",
        scale=(
            ("map.handling", 0.5),
            ("map.road_per_km", 0.5),
            ("map.river_per_km", 0.5),
            ("town.outside_capacity", 2.0),
        ),
    ),
    Start(
        "closed",
        "No grain trade with the world beyond the region",
        set=(("town.outside_capacity", 0.0),),
    ),
    Start(
        "no-garrison",
        "The state spends none of its tax in the city",
        set=(("state.garrison", 0.0),),
    ),
    Start(
        "few-ironworkers",
        "A mine flooded and a fever went through the iron hills: a quarter of the usual ironworkers",
        scale=(("crafts.businesses.ironworks.initial_share", 0.25),),
    ),
    Start(
        "village-crafts",
        "Only the village's four crafts: no iron, salt, pots, lead or coal, no crafts sold beyond the region",
        set=(("crafts.enabled", False),),
    ),
    Start(
        "village-credit",
        "Only neighbours lend, at one rate: no moneylenders in the towns, and interest of 20% a year everywhere",
        set=(("finance.enabled", False),),
    ),
    # Eras: the same region with the technique, literacy, health, drink and
    # culture of a later England (rough figures), and its people.
    Start(
        "era-1500",
        "England around 1500: after the plagues, fewer people; a fifth more output a worker, more who read",
        set=(
            ("technology.initial_level", 1.2),
            ("technology.village_literacy", 0.06),
            ("technology.town_literacy", 0.25),
            ("technology.schooling", 0.04),
            ("technology.openness", 0.3),
            ("technology.ale_share", 0.75),
            ("technology.disease_burden", 0.38),
            ("lives.initial_works", 0.05),
        ),
        scale=(("villages.population", 0.6),),
    ),
    Start(
        "era-1650",
        "England around 1650: printing, schools and new science; half as much output again, a quarter who read",
        set=(
            ("technology.initial_level", 1.5),
            ("technology.village_literacy", 0.25),
            ("technology.town_literacy", 0.5),
            ("technology.schooling", 0.15),
            ("technology.openness", 0.55),
            ("technology.ale_share", 0.6),
            ("technology.disease_burden", 0.35),
            ("lives.initial_works", 0.15),
            ("technology.outside_growth", 0.004),
        ),
        scale=(("villages.population", 1.1),),
    ),
    Start(
        "era-1750",
        "England around 1750: new farming and the Enlightenment; nearly twice the output, half who read, tea for ale",
        set=(
            ("technology.initial_level", 1.9),
            ("technology.village_literacy", 0.45),
            ("technology.town_literacy", 0.65),
            ("technology.schooling", 0.3),
            ("technology.openness", 0.8),
            ("technology.ale_share", 0.45),
            ("technology.disease_burden", 0.3),
            ("lives.initial_works", 0.25),
            ("technology.outside_growth", 0.006),
        ),
        scale=(("villages.population", 1.3),),
    ),
    # One driver at a time, from 1300.
    Start(
        "schools-for-all",
        "A school in every village: half the children learn to read",
        set=(("technology.schooling", 0.5),),
    ),
    Start(
        "clean-water",
        "Clean wells and drains: fewer fevers, longer lives, and water to drink instead of ale",
        set=(("technology.ale_share", 0.2), ("technology.disease_burden", 0.2)),
    ),
    Start(
        "open-minds",
        "A culture that welcomes new ways and new knowledge",
        set=(("technology.openness", 0.8),),
    ),
    Start(
        "enlightened",
        "All three: a school in every village, clean water instead of ale, and a culture open to new ways",
        set=(
            ("technology.schooling", 0.5),
            ("technology.ale_share", 0.2),
            ("technology.disease_burden", 0.2),
            ("technology.openness", 0.8),
        ),
    ),
    Start(
        "fixed-technique",
        "Nobody finds a better way: every trade works as in 1300",
        set=(("technology.enabled", False),),
    ),
    Start(
        "endless-world",
        "The world beyond never runs out of people: as many come as care to",
        set=(("around.enabled", False),),
    ),
    Start(
        "no-coal",
        "No coal under the hills: every fire burns wood",
        set=(("coal.enabled", False),),
    ),
    Start(
        "short-lives",
        "However rich people get, they die as young as in 1300",
        set=(("lives.enabled", False),),
    ),
    Start(
        "own-salt",
        "The world beyond sells the region no salt, only grain",
        set=(("crafts.imports", ()),),
    ),
    Start(
        "no-new-villages",
        "Empty land stays empty: nobody founds a village",
        set=(("settling.enabled", False),),
    ),
    Start(
        "no-new-towns",
        "A region keeps the market towns it starts with: nobody founds another",
        set=(("new_towns.enabled", False),),
    ),
    Start(
        "lenders-stay",
        "New market towns have no moneylenders: the old towns' go on lending there",
        set=(("new_towns.lenders", False),),
    ),
    Start(
        "no-dues",
        "Lords found villages and towns for nothing, and take no rents or tolls there",
        set=(("dues.enabled", False),),
    ),
    Start(
        "large-families",
        "However many of their children live, couples take all who come",
        set=(("planning.enabled", False),),
    ),
)
