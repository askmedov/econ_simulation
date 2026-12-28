"""The map: where villages lie, the country around them, the roads and
rivers to their market towns, and the weather that falls on it.

Each village trades grain with its market town (the one it can reach most
cheaply). Carting grain costs a share of its price for loading, tolls, dues
and the merchant's margin, plus so much a km: by road, more across hills
and through woods; by boat on a river, about half as much. So villages near
a town or on the river sell their grain and buy in a dearth; remote ones
live off their own.

The weather is a smooth random field over the map, drawn afresh each season:
neighbouring villages share their droughts, good years and hard winters,
and the weather changes over a few hundred km, so a region suffers a dearth
together while a province may have a drought in the east and a good year in
the west. Each village still has its usual chance of each kind of season.

`region` lays out a region from a few settings: villages on a rough grid,
hills on one side, a river across it with a market town on its bank, woods,
and roads to each village's nearest neighbours and towns.
"""

from __future__ import annotations

import heapq
import math
import zlib
from dataclasses import dataclass, replace

import numpy as np

from econ_sim.config import Config, MapConfig, VillageConfig

WEATHER_FEATURES = 256  # waves summed to make a weather field
ROUTE_NEIGHBOURS = 6  # each town's routes to its nearest towns (trade beyond them never pays)


@dataclass
class Routes:
    """The cheapest routes between neighbouring market towns, each pair once."""

    a: np.ndarray  # place number of one town
    b: np.ndarray  # and of the other
    cost: np.ndarray  # share of the grain price it costs to cart grain between them, handling included
    water: np.ndarray  # share of that cost on rivers

    @classmethod
    def none(cls) -> Routes:
        empty = np.zeros(0, dtype=np.int64)
        return cls(empty, empty.copy(), np.zeros(0), np.zeros(0))


KINDS = ("village", "town")


@dataclass
class Geography:
    """Where each place (village or market town) lies and what its country is like."""

    x: np.ndarray  # km east
    y: np.ndarray  # km north
    terrain: np.ndarray  # index into MapConfig.terrains
    transport: np.ndarray  # share of the grain price it costs to cart grain to or from its market town (0 for a town)
    market: np.ndarray  # each place's market town, by place number (a town is its own; -1: none it can reach)
    pasture: np.ndarray  # animals it can winter, against the usual
    woods: np.ndarray  # woods it can hold, against the usual
    forage: np.ndarray  # famine foods to be found, against the usual
    on_map: bool  # False: no map (every village the same distance from a town outside, with its own weather)
    town: np.ndarray | None = None  # True for a market town
    border: np.ndarray | None = None  # True for a town that trades with the world beyond the region
    routes: Routes | None = None  # between neighbouring towns
    arable: np.ndarray | None = None  # farmland per person at the usual density, against the plain's
    to_border: np.ndarray | None = None  # per place: share of a good's price to cart it to a border town (inf: none)

    def __post_init__(self) -> None:
        n = len(self.x)
        if self.town is None:
            self.town = np.zeros(n, dtype=bool)
        if self.border is None:
            self.border = np.zeros(n, dtype=bool)
        if self.routes is None:
            self.routes = Routes.none()
        if self.to_border is None:
            self.to_border = np.full(n, np.inf)
        if self.arable is None:
            self.arable = np.ones(n)

    def usual_land(self, land: np.ndarray) -> np.ndarray:
        """Farmland as it counts at the usual density (hill fields count for more)."""
        return land / self.arable

    @property
    def has_towns(self) -> bool:
        """Market towns are places of their own (on a map)."""
        return bool(self.on_map and self.town.any())

    def distances(self, origins: np.ndarray) -> np.ndarray:
        """Km as the crow flies from each of `origins` to every village (origins x villages)."""
        return np.hypot(self.x[None, :] - self.x[origins, None], self.y[None, :] - self.y[origins, None])

    def near(self, point: tuple[float, float, float]) -> np.ndarray:
        """Villages within `point[2]` km of (point[0], point[1])."""
        x, y, km = point
        return np.hypot(self.x - x, self.y - y) <= km


def build(config: Config) -> Geography:
    villages, cfg = config.villages, config.map
    names = [t.name for t in cfg.terrains]
    for village in villages:
        if village.terrain not in names:
            raise ValueError(f"{village.name}: unknown terrain {village.terrain!r}; choose from: {', '.join(names)}")
        if village.kind not in KINDS:
            raise ValueError(f"{village.name}: unknown kind of place {village.kind!r}; choose from: {', '.join(KINDS)}")
        if (village.kind == "town" or village.border) and not cfg.enabled:
            raise ValueError(f"{village.name}: a market town (or a border) needs a map (MapConfig.enabled)")
        if village.border and village.kind != "town":
            raise ValueError(f"{village.name}: only a town can trade across the border")
    x = np.array([v.x for v in villages], dtype=np.float64)
    y = np.array([v.y for v in villages], dtype=np.float64)
    terrain = np.array([names.index(v.terrain) for v in villages], dtype=np.int64)
    specs = cfg.terrains
    town = np.array([v.kind == "town" for v in villages], dtype=bool)
    border = np.array([v.border for v in villages], dtype=bool)
    routes, to_border = Routes.none(), np.full(len(villages), np.inf)
    if cfg.enabled:
        transport, market = carriage(config)
        a, b, cost, water = legs(config)
        routes = town_routes(len(villages), a, b, cost, water, np.flatnonzero(town), cfg.wholesale_handling)
        if border.any():
            best, _ = cheapest(len(villages), a, b, cost, np.flatnonzero(border))
            to_border = np.where(np.isfinite(best), cfg.handling + best, np.inf)
            to_border[border] = cfg.handling
    else:
        transport, market = np.full(len(villages), config.town.transport), np.zeros(len(villages), dtype=np.int64)
    return Geography(
        x=x, y=y, terrain=terrain, transport=transport, market=market,
        pasture=np.array([specs[t].pasture for t in terrain]),
        woods=np.array([specs[t].woods for t in terrain]),
        forage=np.array([specs[t].forage for t in terrain]),
        on_map=cfg.enabled, town=town, border=border, routes=routes, to_border=to_border,
        arable=np.array([specs[t].arable for t in terrain]),
    )


def links(config: Config) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Every road and river leg as (from, to, cost as a share of the grain
    price); places are numbered as in `Config.villages`."""
    a, b, cost, _ = legs(config)
    return a, b, cost


def legs(config: Config) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    """Every road and river leg as (from, to, cost as a share of the grain
    price, True for a river leg)."""
    cfg, villages = config.map, config.villages
    x = np.array([v.x for v in villages], dtype=np.float64)
    y = np.array([v.y for v in villages], dtype=np.float64)
    carriage = np.array([cfg.terrains[cfg.terrain_index(v.terrain)].carriage for v in villages])
    ends, costs, water = [], [], []
    for links_, per_km, by_road in ((cfg.roads, cfg.road_per_km, True), (cfg.rivers, cfg.river_per_km, False)):
        if not links_:
            continue
        pairs = np.array(links_, dtype=np.int64)
        if pairs.min() < 0 or pairs.max() >= len(x):
            raise ValueError(f"a road or river joins place {pairs.max()}, but there are only {len(x)}")
        a, b = pairs[:, 0], pairs[:, 1]
        km = np.hypot(x[a] - x[b], y[a] - y[b])
        cost = per_km * km * (0.5 * (carriage[a] + carriage[b]) if by_road else 1.0)
        ends.append(pairs)
        costs.append(cost)
        water.append(np.full(len(pairs), not by_road))
    if not ends:
        empty = np.zeros(0, dtype=np.int64)
        return empty, empty.copy(), np.zeros(0), np.zeros(0, dtype=bool)
    pairs = np.concatenate(ends)
    return pairs[:, 0], pairs[:, 1], np.concatenate(costs), np.concatenate(water)


def town_routes(n_places: int, a: np.ndarray, b: np.ndarray, cost: np.ndarray, water: np.ndarray,
                towns: np.ndarray, handling: float, nearest: int = ROUTE_NEIGHBOURS) -> Routes:
    """The cheapest route from each town to its `nearest` towns along the
    links (a search from each town that stops once it has reached them),
    with the share of its cost on rivers; each pair once, the cheaper way."""
    if len(towns) < 2:
        return Routes.none()
    neighbours: list[list[tuple[int, float, float]]] = [[] for _ in range(n_places)]
    for i, j, c, w in zip(a.tolist(), b.tolist(), cost.tolist(), water.tolist()):
        neighbours[i].append((j, c, c if w else 0.0))
        neighbours[j].append((i, c, c if w else 0.0))
    is_town = np.zeros(n_places, dtype=bool)
    is_town[towns] = True
    found: dict[tuple[int, int], tuple[float, float]] = {}
    for start in towns.tolist():
        best = {start: 0.0}
        by_water = {start: 0.0}
        done = set()
        queue = [(0.0, start)]
        reached = 0
        while queue and reached < nearest:
            so_far, place = heapq.heappop(queue)
            if place in done:
                continue
            done.add(place)
            if place != start and is_town[place]:
                reached += 1
                pair = (min(start, place), max(start, place))
                if pair not in found or so_far < found[pair][0]:
                    found[pair] = (so_far, by_water[place])
            for other, c, w in neighbours[place]:
                if so_far + c < best.get(other, np.inf):
                    best[other] = so_far + c
                    by_water[other] = by_water[place] + w
                    heapq.heappush(queue, (so_far + c, other))
    if not found:
        return Routes.none()
    pairs = np.array(list(found), dtype=np.int64)
    totals = np.array([v[0] for v in found.values()])
    on_water = np.array([v[1] for v in found.values()])
    return Routes(
        pairs[:, 0], pairs[:, 1], handling + totals,
        np.divide(on_water, totals, out=np.zeros(len(totals)), where=totals > 0),
    )


def cheapest(n_places: int, a: np.ndarray, b: np.ndarray, cost: np.ndarray, sources: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Cheapest cost from any of `sources` to every place along the links
    (both ways), and which source it comes from (-1 if none reaches it)."""
    neighbours: list[list[tuple[int, float]]] = [[] for _ in range(n_places)]
    for i, j, c in zip(a.tolist(), b.tolist(), cost.tolist()):
        neighbours[i].append((j, c))
        neighbours[j].append((i, c))
    best = np.full(n_places, np.inf)
    origin = np.full(n_places, -1, dtype=np.int64)
    queue = []
    for k, s in enumerate(sources.tolist()):
        best[s], origin[s] = 0.0, k
        queue.append((0.0, s, k))
    heapq.heapify(queue)
    while queue:
        so_far, place, k = heapq.heappop(queue)
        if so_far > best[place]:
            continue
        for other, c in neighbours[place]:
            if so_far + c < best[other]:
                best[other], origin[other] = so_far + c, k
                heapq.heappush(queue, (so_far + c, other, k))
    return best, origin


def carriage(config: Config) -> tuple[np.ndarray, np.ndarray]:
    """(transport, market) per place: the share of the grain price it
    costs to cart grain between it and its cheapest market town, and that
    town (-1, and no trade, if no road or river reaches one). A town is
    its own market, at no cost."""
    cfg = config.map
    n = len(config.villages)
    towns = np.flatnonzero([v.kind == "town" for v in config.villages])
    a, b, cost = links(config)
    best, origin = cheapest(n, a, b, cost, towns)
    transport = np.where(np.isfinite(best), cfg.handling + best, np.inf)
    transport[towns] = 0.0
    market = np.where(origin >= 0, towns[np.maximum(origin, 0)] if len(towns) else -1, -1)
    return transport, market


def weather(geo: Geography, scale_km: float, rng: np.random.Generator, features: int = WEATHER_FEATURES) -> np.ndarray:
    """A season's weather at each village, as a share between 0 (the worst
    season) and 1 (the best): uniform at each village, and alike at villages
    close together (a smooth Gaussian random field whose correlation falls
    to a half at about 1.2 x `scale_km`, from random Fourier features)."""
    waves = rng.normal(0.0, 1.0 / scale_km, size=(features, 2))
    phase = rng.uniform(0.0, 2.0 * np.pi, size=features)
    field = np.sqrt(2.0 / features) * np.cos(np.outer(geo.x, waves[:, 0]) + np.outer(geo.y, waves[:, 1]) + phase).sum(axis=1)
    return normal_share(field)


def normal_share(z: np.ndarray) -> np.ndarray:
    """The standard normal distribution function."""
    return 0.5 * np.vectorize(math.erfc, otypes=[np.float64])(-np.asarray(z) / math.sqrt(2.0))


# ---------------------------------------------------------------------------
# Laying out a region


@dataclass(frozen=True)
class Deposit:
    """Where a resource is found: in `share` of the villages of these
    `terrains`, where it runs richest, in patches about `patch_km` across."""

    name: str
    terrains: tuple[str, ...]
    share: float
    patch_km: float


@dataclass(frozen=True)
class RegionSettings:
    """A few settings for `region`."""

    villages: int = 30
    mean_size: float = 400.0  # people in a village of the plain, on average
    size_spread: float = 0.5  # spread of village sizes (sd of their log)
    smallest: int = 40
    spacing_km: float = 3.0  # between neighbouring villages
    towns: int | None = None  # market towns; None: one for every 25 villages
    town_share: float = 0.12  # share of the region's people who live in its towns
    smallest_town: int = 300
    # With several towns, the one on the river (or by the sea) is the region's
    # city and stronghold, this many times the size (it draws grain from the
    # other towns too), and in a big region at least this share of all its
    # people: a market town lives on its countryside, a city on what the
    # state spends in it (its garrison and officials: StateConfig.garrison).
    city: float = 1.5
    city_share: float = 0.015
    # Towns trading with the world beyond, the river town first and the others
    # spread along the region's edge; None: one for every 150 km of the edge.
    outlets: int | None = None
    upland: float = 0.2  # share of villages in the hills (to the west)
    forest: float = 0.15  # share of the rest in the woods
    # Where each resource is found (VillageConfig.resources), each drawn
    # from a field of its own.
    deposits: tuple[Deposit, ...] = (
        Deposit("iron", ("upland",), 0.3, patch_km=30.0),
        Deposit("lead", ("upland",), 0.15, patch_km=30.0),
        # brine springs, where salt is boiled
        Deposit("salt", ("plain", "valley", "coast"), 0.03, patch_km=15.0),
        Deposit("clay", ("valley", "plain"), 0.15, patch_km=10.0),
        # (last, so that a region's other resources lie where they did)
        Deposit("coal", ("upland",), 0.3, patch_km=30.0),
    )
    river: bool = True  # a river across the region, west to east
    coast: bool = False  # a coast along the east side
    seed: int = 1


# Villages are bigger where the land is richest, smaller in hills and woods.
SIZE_BY_TERRAIN = {"plain": 1.0, "valley": 1.3, "upland": 0.6, "forest": 0.7, "coast": 0.9}


def region(settings: RegionSettings = RegionSettings(), base: Config | None = None) -> Config:
    """A region laid out from `settings`, on top of `base` (its other settings)."""
    base = base or Config()
    s = settings
    if s.villages < 1:
        raise ValueError("a region needs at least one village")
    rng = np.random.default_rng([s.seed, zlib.crc32(b"region")])
    n = s.villages
    k = math.ceil(math.sqrt(n))
    side = s.spacing_km * k
    cells = rng.choice(k * k, size=n, replace=False)
    x = (cells % k + 0.2 + 0.6 * rng.random(n)) * s.spacing_km
    y = (cells // k + 0.2 + 0.6 * rng.random(n)) * s.spacing_km

    # Hills to the west, a river from west to east, woods here and there,
    # perhaps a coast to the east.
    terrain = np.full(n, "plain", dtype=object)
    height = _smooth(x, y, side / 2, rng) + 1.5 * (1.0 - x / side)
    woods = _smooth(x, y, side / 3, rng)
    bend, wiggle = rng.uniform(0, 2 * np.pi), rng.uniform(0.8, 1.6)

    def river_y(at: np.ndarray) -> np.ndarray:
        return side / 2 + side / 6 * np.sin(2 * np.pi * wiggle * at / side + bend)

    on_river = (np.abs(y - river_y(x)) < 0.6 * s.spacing_km) if s.river else np.zeros(n, dtype=bool)
    hills = (height >= np.quantile(height, 1.0 - s.upland)) if s.upland > 0 else np.zeros(n, dtype=bool)
    terrain[hills] = "upland"
    rest = ~hills & ~on_river
    if s.forest > 0 and rest.any():
        terrain[rest & (woods >= np.quantile(woods[rest], 1.0 - s.forest))] = "forest"
    terrain[on_river] = "valley"
    if s.coast:
        terrain[x > side - s.spacing_km] = "coast"

    size_factor = np.array([SIZE_BY_TERRAIN.get(t, 1.0) for t in terrain])
    sizes = s.mean_size * size_factor * np.exp(s.size_spread * rng.normal(size=n) - s.size_spread**2 / 2)
    sizes = np.maximum(np.round(sizes), s.smallest).astype(int)

    # Market towns where the people are, each the size of its share of the
    # countryside around it; the first on the river, which carries goods to
    # and from the world beyond (or, without a river, the one nearest the
    # east), and on a coast, the one nearest the sea is a port; a big region
    # has more, spread along its edge.
    m = s.towns or max(1, round(n / 25))
    towns = _centres(np.column_stack([x, y]), sizes.astype(np.float64), min(m, n), rng)
    m = len(towns)
    border = np.zeros(m, dtype=bool)
    if s.river:
        first = int(np.argmin(np.abs(towns[:, 1] - river_y(towns[:, 0]))))
        towns[first, 1] = river_y(towns[first, :1])[0]
    else:
        first = int(np.argmax(towns[:, 0]))
    border[first] = True
    if s.coast:
        border[int(np.argmax(towns[:, 0]))] = True
    tx, ty = towns[:, 0], towns[:, 1]
    outlets = s.outlets if s.outlets is not None else max(1, round(4 * side / 150.0))
    _spread_outlets(tx, ty, side, s.spacing_km * math.sqrt(n / m), border, outlets)
    nearest = np.argmin(np.hypot(x[:, None] - tx[None, :], y[:, None] - ty[None, :]), axis=1)
    around = np.bincount(nearest, weights=sizes, minlength=m)
    town_sizes = np.maximum(np.round(s.town_share / (1.0 - s.town_share) * around), s.smallest_town).astype(int)
    is_city = m > 1 and s.city > 1
    if is_city:
        people = int(sizes.sum() + town_sizes.sum())
        town_sizes[first] = max(int(round(town_sizes[first] * s.city)), int(round(s.city_share * people)))

    # Roads to each village's nearest neighbours and from each town to its
    # nearest villages, joined up so every place can be reached.
    px, py = np.concatenate([x, tx]), np.concatenate([y, ty])
    roads = set()
    for i in range(n):
        d = np.hypot(x - x[i], y - y[i])
        d[i] = np.inf
        for j in np.argsort(d)[: min(3, n - 1)]:
            roads.add((min(i, int(j)), max(i, int(j))))
    for t in range(len(towns)):
        d = np.hypot(x - tx[t], y - ty[t])
        for j in np.argsort(d)[: min(4, n)]:
            roads.add((int(j), n + t))
    roads = _join_up(px, py, roads)
    # The river links the villages on its banks, and its town, in order downstream.
    rivers = []
    if s.river:
        river_town = np.abs(ty - river_y(tx)) < 0.6 * s.spacing_km
        banks = np.concatenate([np.flatnonzero(on_river), n + np.flatnonzero(river_town)])
        order = banks[np.argsort(px[banks])]
        rivers = [(int(a), int(b)) for a, b in zip(order[:-1], order[1:])]

    # Each resource where a smooth field of it runs richest, in villages of
    # its terrains (drawn last, so the rest of the region is as before); a
    # town whose villages have it works it too.
    found: list[tuple[str, ...]] = [() for _ in range(n)]
    found_in_town: list[tuple[str, ...]] = [() for _ in range(m)]
    for deposit in s.deposits:
        fit = np.isin(terrain, deposit.terrains)
        if deposit.share <= 0 or not fit.any():
            continue
        field = _smooth(x, y, deposit.patch_km, rng)
        here = fit & (field >= np.quantile(field[fit], 1.0 - deposit.share))
        for i in np.flatnonzero(here):
            found[i] += (deposit.name,)
        for t in np.flatnonzero(np.bincount(nearest[here], minlength=m) > 0):
            found_in_town[t] += (deposit.name,)

    village = base.villages[0]
    per_person = village.land / village.population
    arable = {t.name: t.arable for t in base.map.terrains}
    villages = tuple(
        VillageConfig(
            name=f"{str(terrain[i]).title()} {i + 1}", population=int(sizes[i]),
            land=round(per_person * sizes[i] * arable.get(str(terrain[i]), 1.0), 1),
            initial_food_months=village.initial_food_months, x=round(float(x[i]), 2), y=round(float(y[i]), 2),
            terrain=str(terrain[i]), resources=found[i],
        )
        for i in range(n)
    )
    on_bank = np.abs(ty - river_y(tx)) < 0.6 * s.spacing_km if s.river else np.zeros(m, dtype=bool)
    villages += tuple(
        VillageConfig(
            name="City" if t == first and is_city else f"Town {t + 1}", population=int(town_sizes[t]), land=0.0,
            initial_food_months=0.0,
            x=round(float(tx[t]), 2), y=round(float(ty[t]), 2), terrain="valley" if on_bank[t] else "plain",
            kind="town", border=bool(border[t]), stronghold=bool(t == first and is_city),
            resources=found_in_town[t],
        )
        for t in range(m)
    )
    world_map = replace(base.map, enabled=True, roads=tuple(sorted(roads)), rivers=tuple(rivers))
    return replace(base, villages=villages, map=world_map)


def _smooth(x: np.ndarray, y: np.ndarray, scale: float, rng: np.random.Generator) -> np.ndarray:
    """A smooth random surface over the villages (standard normal at each)."""
    waves = rng.normal(0.0, 1.0 / scale, size=(64, 2))
    phase = rng.uniform(0.0, 2.0 * np.pi, size=64)
    return np.sqrt(2.0 / 64) * np.cos(np.outer(x, waves[:, 0]) + np.outer(y, waves[:, 1]) + phase).sum(axis=1)


def _spread_outlets(tx: np.ndarray, ty: np.ndarray, side: float, apart: float, border: np.ndarray, outlets: int) -> None:
    """Mark more towns as trading beyond the region, up to `outlets` in all:
    each the town near the edge (within `apart`, about the distance between
    towns) farthest from those already trading, so they spread around it."""
    edge = np.minimum.reduce([tx, side - tx, ty, side - ty])
    near_edge = edge <= apart if (edge <= apart).any() else np.ones(len(tx), dtype=bool)
    while border.sum() < outlets and (near_edge & ~border).any():
        d = np.min(np.hypot(tx[:, None] - tx[border], ty[:, None] - ty[border]), axis=1)
        border[int(np.argmax(np.where(near_edge & ~border, d, -1.0)))] = True


def _centres(points: np.ndarray, weights: np.ndarray, m: int, rng: np.random.Generator) -> np.ndarray:
    """`m` centres of the weighted `points` (k-means, started far apart)."""
    middle = points.mean(axis=0)
    chosen = [int(np.argmin(np.hypot(*(points - middle).T)))]
    d = np.full(len(points), np.inf)  # from each point to the nearest chosen
    for _ in range(m - 1):
        d = np.minimum(d, np.hypot(points[:, 0] - points[chosen[-1], 0], points[:, 1] - points[chosen[-1], 1]))
        chosen.append(int(np.argmax(d)))
    centres = points[chosen].copy()
    for _ in range(20):
        d = np.hypot(points[:, None, 0] - centres[None, :, 0], points[:, None, 1] - centres[None, :, 1])
        nearest = d.argmin(axis=1)
        for c in range(m):
            mine = nearest == c
            if mine.any():
                centres[c] = np.average(points[mine], axis=0, weights=weights[mine])
    return centres


def _join_up(x: np.ndarray, y: np.ndarray, roads: set[tuple[int, int]]) -> set[tuple[int, int]]:
    """Add the shortest roads needed so that every place can be reached."""
    n = len(x)
    parent = list(range(n))

    def root(i: int) -> int:
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for a, b in roads:
        parent[root(a)] = root(b)
    while True:
        groups = np.array([root(i) for i in range(n)])
        first = groups == groups[0]
        if first.all():
            return roads
        inside, outside = np.flatnonzero(first), np.flatnonzero(~first)
        d = np.hypot(x[inside, None] - x[None, outside], y[inside, None] - y[None, outside])
        i, j = np.unravel_index(np.argmin(d), d.shape)
        a, b = int(inside[i]), int(outside[j])
        roads.add((min(a, b), max(a, b)))
        parent[root(a)] = root(b)


def describe(config: Config, geo: Geography) -> str:
    """One line about the map: villages, towns, people, terrain, carriage."""
    cfg: MapConfig = config.map
    villages = [v for v in config.villages if v.kind == "village"]
    towns = [v for v in config.villages if v.kind == "town"]
    village = ~geo.town
    kinds = [cfg.terrains[t].name for t in geo.terrain[village]]
    counts = ", ".join(f"{kinds.count(t.name)} {t.name}" for t in cfg.terrains if kinds.count(t.name))
    reachable = geo.transport[village & np.isfinite(geo.transport)]
    cost = f"{reachable.min():.0%}-{reachable.max():.0%}" if len(reachable) else "none reach a town"
    town_people = sum(v.population for v in towns)
    border = sum(v.border for v in towns)
    biggest = max(towns, key=lambda v: v.population, default=None)
    city = f"; {biggest.name} {biggest.population:,}" if biggest is not None and len(towns) > 1 else ""
    return (
        f"Region of {len(villages)} villages ({sum(v.population for v in villages):,} people: {counts}) and "
        f"{len(towns)} market town{'s' * (len(towns) != 1)} ({town_people:,} people{city}, {border} trading beyond the "
        f"region, {len(geo.routes.a)} routes between towns); carting grain to market costs {cost} of its price"
    )
