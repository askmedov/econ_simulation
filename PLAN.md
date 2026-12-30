# Plan

## Goal

A month-by-month economic simulation for asking **"what happens over the
next 12–36 months (60 at most) if this event hits?"** It starts as a village
of 100 people with basic needs, and is built so it can grow into a country of
millions with many kinds of events and businesses.

Long runs (decades) are only a sanity check that the model doesn't explode or
collapse. The product is the near-term what-if.

## Design principles

1. **People live in a table, not as objects.** One array per attribute (age,
   sex, health, skill, location). Each row has a `count`: today every row is
   1 person, later a row can stand for thousands of similar people. Every rule
   is written against counts, so batching is a data change, not a rewrite.
2. **Rules work on whole columns at once.** "How many of this row die" is a
   single binomial draw, which is statistically the same as rolling once per
   person. A row with count 1 is just an ordinary roll.
3. **Groups split when an event hits some of their members** (30 of 5,000
   fall ill → two rows). Merging similar rows back together comes later, when
   we actually batch people.
4. **One random stream per rule**, all derived from the seed. Adding a rule
   doesn't change other rules' draws, and paired what-if runs share the same
   luck until the event starts (see below).
5. **Events are data**: scope (village or person), chance, season, duration,
   group (mutually exclusive events) and effects as multipliers or deltas.
   The 50th event is a new entry, not new code.
6. **Everything has a location** (village index today; region and country
   later). Events and food stores are per village.
7. **Totals, not per-person logs.** Monthly statistics are sums and averages
   over the table.
8. **All numbers live in `econ_sim/config.py`.**

Later, at scale: trade goes through markets (everyone posts supply and
demand, a price clears it) rather than pairwise matching, and business types
are recipes (inputs → outputs) defined as data.

## How a what-if works

- A **scenario** forces events at given months (e.g. a drought in month 4).
- Each scenario run is **paired** with a baseline run on the same seed. Both
  share the same random draws until the forced event starts, so the
  difference between them is the event's effect, not luck. If the baseline
  happened to get the same event anyway, the pair shows no effect, which is
  the right counterfactual.
- Repeating over many seeds gives the **average effect and its range**
  (10th–90th percentile).
- The starting calendar month is configurable: a drought before the harvest
  is very different from one after it.

## Phase 1: a village that feeds itself (built)

- **People:** age, sex, health (0–100), skill, village.
- **One good, food,** counted in rations (one adult for one month); children
  eat 0.6.
- **Production:** working-age people (15–59) farm. Output = base × season ×
  events × labour^0.7 × land^0.3: diminishing returns on fixed land cap the
  population. Most food comes at the autumn harvest, so stores must last the
  winter. Weak people work less.
- **Shared granary per village,** 2% spoilage a month.
- **Rationing with foresight:** each month the village eats the largest
  steady ration that keeps its stock (which keeps spoiling) plus expected
  harvests from running out over the next 12 months. Expected harvests are
  what today's workers would grow in normal health, times the effect of
  events already under way (villagers see a drought ruining this year's
  crop, but don't expect one next year). The plan also allows for hungry
  workers growing less.
- **Health** drifts toward a level set by the ration (full rations → 100,
  40% rations or less → 0), gaining up to 10 a month and losing faster the
  worse the shortage.
- **Deaths:** yearly risk by age, plus extra risk below health 50.
- **Births:** women 16–45, fewer when health is poor and when the land can
  barely feed everyone (people marry later: the "preventive check"). This
  keeps the village from growing until a drought tips it into famine.
- **Events:** good weather / drought (April, one or the other), harsh winter,
  disease, granary fire, personal accidents. Any village event can also be
  forced at a chosen month.
- **Default village:** 100 people on 35 plots with 5 months of food. In normal
  years it roughly holds steady and is rarely short of food, so shocks show
  clearly.

### What a drought does (default village, April drought, 200 runs)

Short rations start in summer and last about 13 months (lowest ration
about 86%), average health falls from about 99 to 76 and there are slightly
fewer births, but hardly any extra deaths: one bad harvest is hardship, not
famine. It takes a drought on top of disease, or two bad years in a row, to
push rations below half.

### Sanity checks

`scripts/sanity_check.py` runs hundreds (`--full`: thousands) of seeds
across settings: short and century-long runs, all twelve start months, tiny
and big villages, too little and too much land, every bad event at once,
empty granaries. It fails on impossible values (negative food, broken
accounting), on nonsense (hunger with a full granary, a year of hunger with
no cause, implausible birth rates, lopsided sex ratios), and on disasters
(starvation rations, 30% dying in a year) that happen more often than the
setting allows.

Fixed after the first sweep:
- Villagers judged next year's harvest by recent bad ones and kept
  themselves hungry long after a drought ended (a poverty trap).
- Planning ignored spoilage and how little weak workers grow, so granaries
  ran dry before the harvest.
- Population grew until people were already malnourished, so every century
  run ended in a famine that killed a third of the village.
- Starting villages could be lopsided between men and women by chance.

### Known simplifications

- The village shares food equally; no households or private stores yet.
- No coping beyond rationing (no wild foods, selling livestock or help
  from neighbours).
- Hunger risk doesn't depend on age (famines really hit infants and the old
  hardest).
- The starting state is generated, not taken from real data.
- Parameters are plausible guesses, not calibrated to historical data.

## Phase 2: a village economy (built)

A village of 1,000 people with families, money, several businesses, a
council that forms once the village is big enough, and basic healthcare.
The near-term what-if stays the main output, now with new questions: how
far do food prices rise after a drought, which families go hungry, does the
council's reserve help, does healthcare blunt an epidemic?

### Build order

Each step is its own branch on top of the previous one, and each leaves a
working, tested simulation. The order follows dependencies: markets need
families with money, taxes need money, healers need someone to pay them.

| Step | Branch | Adds |
|---|---|---|
| 1 | `claude/village-of-1000` | 1,000 people in families; jobs |
| 2 | `claude/money-and-markets` | coins, wages, a food market with a moving price |
| 3 | `claude/businesses-and-products` | firewood, clothing, tools; people move to better-paid trades |
| 4 | `claude/village-administration` | a council forms: taxes, officials, food reserve, famine relief |
| 5 | `claude/basic-healthcare` | healers paid by the council treat the sickest |
| 6 | `claude/phase2-reporting` | prices, wages, inequality and public finances in the CLI, chart and checks |

### 1. A village of 1,000 in families (built)

- People get two new columns: `household` and `job`.
- **Families at the start:** each married woman aged 18–64 heads a
  household; men pair with women of similar age; children, and young
  people not yet married, join a woman old enough to be their mother;
  older people live with a family. About 200 households of around 5.
- **Marriage:** each month a single woman of 17–34 marries with a chance
  of 1 in 48 (on average at about 21), to a single man of 19–39 from
  another family. The first of a family to marry stays with their spouse
  as its heir; later brothers and sisters set up a household of their own,
  taking their share of the family's savings. People wait to marry when a
  wage can barely feed a family (see births below).
- Newborns join their mother's household. When a household has nobody
  left, its savings pass to the remaining families (or the council, once
  there is one).
- **Jobs:** working-age people (15–59) have a job; children and the elderly
  don't. Young people pick a trade when they turn 15.
- Land is scaled so 1,000 people sit at the same food margin as the
  100-person village.

### 2. Money and a food market (built)

- **Families hold coins.** Each month they are paid wages and buy food at
  the market price.
- **Farms** (all farmers together, as one business for now) own the
  harvest store. Each month they offer what the existing rationing plan
  allows, so a poor harvest means less on the market. They pay out their
  takings as wages, by skill and health.
- **Families buy what they need if they can afford it.** If food is short,
  everyone gets the same share of what they asked for; if a family runs
  out of money, it eats less. Each person's health follows their family's
  food, so in the same drought some families go hungry and others don't.
- **Neighbours help:** families with more than two months of food money
  saved give a quarter of the excess each month to families who can't
  afford food. Without this, families with many children and few earners
  went hungry next to full purses even in normal years.
- Money is never created or destroyed: the total is checked every month.

### 3. Businesses and products (built)

Products and business types are data, like events:

| Business | Makes | Notes |
|---|---|---|
| Farming | food | land, seasons, tools raise output |
| Woodcutting | firewood | tools raise output |
| Weaving | clothing | |
| Smithing | tools | burns firewood |

- **Needs:** food every month; firewood for cooking and, mostly, winter
  heating (cold harms health without it); clothing is a comfort.
- **Families spend in order:** food, then firewood; they keep about three
  months of those costs as savings and spend 30% of anything above that
  on clothing each month. Comforts are open-ended: the better off the
  village, the more it buys.
- **Tools** make farmers and woodcutters more productive and wear out, so
  those businesses buy new ones from smiths. Businesses set aside a
  month's cost of supplies and tools before paying wages.
- **Prices** are a fair price (a customary wage over output per worker,
  plus supplies) times a mark-up between half and triple. For most goods
  the mark-up rises when orders outrun what is made and falls when goods
  pile up. Grain follows how well stores plus expected harvests cover the
  coming year, by the King–Davenant law (a harvest 10% short raises grain
  prices ~30%, 20% short ~80%).
- **Who works where:** each trade aims for workers in proportion to the
  work its orders need, nudged up when its goods sell dear and down when
  cheap; necessities (food, firewood, tools) are staffed first and
  comforts share whoever is left. A few percent of the gap moves each
  month. Businesses also work less when unsold goods pile up.
- **Births** come from married women, so they follow marriage, and
  marriage follows the real wage: how much food a month's pay buys,
  against the food need per worker. Dear grain or crowded land lowers it,
  and at worst a fifth as many people marry. (Europe's "preventive check".)
- Events can hit one business: a drought hits farming, a new forest fire
  hits woodcutting, a harsh winter raises the need for firewood.

Simpler rules were tried first and failed the sanity checks: pure
supply-and-demand prices compounded into 20x swings and collapses, and
workers chasing the best pay stampeded into whichever trade was briefly
dear (once leaving the village to starve). The rules above are the stable
ones.

### 4. A council forms (built)

- **When:** after the village has had 500 or more people for 6 months. A
  village already that big at the start has had a council for years:
  officials in place, a full reserve and a working treasury. A 100-person
  village never forms one; a 520-person village forms one in its sixth month.
- **Officials:** about 4 per 1,000 people, hired from the trades and paid
  20% above the average wage.
- **Taxes:** 10% of wages, only while the treasury holds less than six
  months of running costs, and never in a famine year (grain on hand plus
  expected harvests short of the year's need).
- **Food reserve:** filled by a grain levy (a tithe in kind) of 5% of each
  harvest, until it holds 2 months of the village's needs; no levy in a
  famine.
- **Famine relief:** families who can't buy enough food get the rest free
  from the reserve; families who can't afford food and firewood get coins
  from whatever the treasury holds beyond two months of running costs.
- **Savings** of families who die out go to the council.
- What-if levers: `--no-council`, `--no-relief`, `--council-forms-later`
  (start without one and watch it form), and in config the tax rate, levy
  and reserve size.

First versions failed instructively: a council that kept taxing through a
famine to fill its reserve (valued at famine prices) hoarded half the
village's money while the poor starved, and one that bought its reserve
with coins sat on a third of the money for months. Suspending taxes in
famine and filling the reserve in kind fixed both.

**What it does** (April drought, 36 months, 30 runs): with the council,
about 2 extra deaths, 5 fewer births, the poorest fifth's worst month at
92% of need and 2 hungry months; without it, about 6 extra deaths, 17 fewer
births (people put off marrying), 69% and 16 months.

### 5. Basic healthcare (built)

- **Healers** are hired and paid by the council: about 5 per 1,000 people,
  paid like officials. No council, no healers.
- **Triage:** each healer can see about 30 patients a month, and they see
  the people most likely to die first: infants, the old, the starving and
  anyone hit by an outbreak. (Seeing the sickest by health first missed
  most outbreak victims, whose risk rises before their health falls.)
- **Treatment** adds 10 health and cuts that month's risk of dying by 15%
  (it was 40%, which made a pre-industrial village nearly modern; healers
  before vaccines and clean water saved few lives).
- What-if lever: `--no-healthcare`.

**What it does** (24 months, 40 runs): deaths of about 25.5 against 27.6 per
1,000 a year in normal years, and 29.3 against 32.0 with an epidemic.

### New measures (built)

Every month records, besides Phase 1's: the price of each product, workers
in each trade, the average wage, money held by families, businesses and
the council, taxes, the grain reserve and relief given, healers and people
treated, how warm families kept, clothing bought, how much food a wage
buys, how well stores cover the coming year, and how the poorest fifth of
people ate compared with the village. The overview chart shows food in
store, food price, health, food need met for the village and for its
poorest fifth, and deaths; comparisons report the peak food price, the
poorest fifth's worst month, relief given and people treated.

### Kept simple for now

- Each business type is one business per village (individual firms later).
- No rents yet (land holding and lending came in Phase 2b).
- The council's rules are fixed policies, not decisions.

## Stress test: does anything drift over decades? (built)

The what-ifs look 1–5 years ahead, but a slow drift there is a fast one
somewhere else, so `scripts/stress_test.py` runs 55 scenarios (baselines,
repeated shocks, policies, starting conditions, and every key setting
halved and doubled) for 40 years with 6 seeds each (`--full`: 100 years, 16
seeds) and flags any measure that leaves a plausible range, ends far from
where it started, or keeps trending: population, births, deaths and
weddings per 1,000, prices in days of work, how much food a wage buys,
rations for the village and its poorest fifth, warmth, health, the mix of
trades, how money is spread, food stores and family sizes.

**First run: 52 of 53 scenarios drifted.** What it found, and the fixes:

| Drift | Cause | Fix |
|---|---|---|
| Births and deaths of 12–19 per 1,000: a modern village, not an old one | Mortality too low, and healers cut the risk of the infants and old people they saw by 40% every month | A pre-industrial life table (a fifth of babies die in their first year, life expectancy at birth about 35); treatment cuts risk by 15% |
| Households never split: 195 families became 100, averaging 7 and up to 34 people | Nobody ever left home | Marriage: young people marry (women at about 21) and the first of a family to marry stays as its heir; the rest set up new households. Births come from married women |
| Population halves when the village starts with little money | Prices were reckoned in a fixed customary wage, so they could never fall to fit the money there was | The customary wage moves with the money: up while families hold more than 3 months of the village's earnings, down while they hold less |
| Families short of firewood every late winter, worse as the village grows | Woodcutters worked to this month's orders, and the summer's growing stock looked like a glut, so they cut back before winter | Woodcutters stock up ahead of winter (a seasonal buffer), plan by the year's average need, and price by whether the stock is on track; families who can't buy firewood gather up to half their need |
| Tool prices swinging between 1.3 and 13 | Smiths could spend only half the cash they had set aside for firewood, and farms counted the same missing tools as new orders every month | Businesses may spend what they set aside; farms order replacements plus a quarter of any gap |

Two fixes needed a second try. Letting the customary wage follow what work
actually paid made prices climb forever once land got crowded (grain sells
above its cost, so pay outruns the wage, so prices rise, so pay rises); and
tying it to families' savings against their food bill made prices sink
forever as the village got poorer, since no price level can make a real
shortage go away. Tying it to money against earnings (the quantity of money
sets the price level) has neither problem.

**Now: 0 of 55 scenarios drift.** Four flags are expected and reported as
such: without neighbourly help large poor families can't afford firewood;
with neither help nor a council they also go hungry and the village shrinks
by 40% over 40 years; on crowded land people marry late (births 24 per
1,000); with plenty of land the village grows 65%. The near-term sanity
sweep still passes.

**What the long runs show.** The village now behaves like a
pre-industrial one. Births of about 30 and deaths of about 25 per 1,000
make it grow just under 1% a year until land runs short, about 1,400 people
on today's 350 plots. Then grain gets dear, people marry later, more
people farm and the weavers all but disappear, as nobody has a coin to
spare. With repeated droughts or crowded land, deaths overtake births. Bad
years bring a mortality crisis: in a century-long run a third of seeds see
rations below half at least once, decades in.

This growth matters for what-ifs too: the baseline village grows about 4%
over 5 years, so an event's effect should always be read against the
paired baseline, as the CLI does.

## What a real village of 1,000 had that this one doesn't

Villages of this size have existed for some 9,000 years: a Neolithic
farming village in the Levant, a Mesopotamian or Egyptian village, a
Roman-era or Han Chinese village, a medieval English manor. Next to any of
them ours is a small modern market town in costume: everyone works for a
business for wages and buys everything with coins.

The big miss is structural. A real village was a set of farming households
inside a larger political economy. What decided how a bad year played out
over the next few years was **who held what** (land, seed, animals, grain,
debts) and **who took what** (rent, tax, tribute), more than prices. The
gaps below are ranked by how much they would change a 12–60 month what-if.

### 1. Families farmed their own land and ate their own grain

Most output never reached a market. A peasant family farmed its own (or
rented) plot with its own labour, kept its grain in its own store, spun
and wove its own cloth and gathered its own fuel; perhaps a tenth to a
third of output was sold. Markets mattered for the landless, the
craftsmen and the surplus.

Why it matters for a what-if: it decides **who goes hungry**. In a drought
a smallholder eats less of their own harvest whatever the price; the
landless labourer and the craftsman are hit twice, as grain gets dear and
demand for their work falls (Sen's "entitlement failure": the 1943 Bengal
famine happened with food in the region). In our model everyone meets a
drought through prices, so the vulnerable are simply the poorest in coins.
The stress test shows where a pure wage economy leads: without a council
or neighbours' help, families with many children and few earners starve
next to full granaries, and the village shrinks by 40% in 40 years.

### 2. Land: who holds it, who inherits it, who rents it

Land was the main asset, held by families, lords, temples or the
community (open fields; periodic redistribution in the Russian commune).
Rents or shares (a third to a half of the harvest for sharecroppers),
inheritance rules (one heir or split between sons), and "no holding, no
marriage" decided how many households there could be. Our land is one
number per village, and our marriage brake is a wage threshold standing
in for "a couple needs a holding".

### 3. Most of the surplus left the village

Tribute, rent, tithes, taxes in kind and labour service (corvée) to a
lord, temple, palace or state commonly took a fifth to half of the
harvest, and it left: to a town, an army, a court. Our council is a benign
local body taking 10% of wages and 5% of the grain and spending it all at
home. The real levers in a crisis were outside the village: rent
remission, tax postponement, a lord or temple opening its granary, or not.

### 4. Seed grain and livestock make shocks last

In rain-fed Europe yields were 3–6 grains harvested per grain sown, so a
fifth to a third of every harvest had to be kept as seed (irrigated
Mesopotamia did far better). A hungry family that eats its seed, or sells
its oxen, shrinks next year's harvest: one reason famines often ran two
or three years. Livestock were also the plough team, the manure that
kept fields fertile, and the family's savings account. Our harvest does
not depend on last year's choices, so recovery is too quick.

### 5. Debt, distress sales and bondage

In a bad year families borrowed grain (at a third interest, the legal
limit in Hammurabi's laws), then sold animals, then land, then labour, and
sometimes themselves or their children into debt bondage. Kings
periodically cancelled debts (Hammurabi's edicts, Solon's
"shaking off of burdens"). This is the main way a one-year shock turns
into lasting inequality. We have no borrowing; neighbours simply give.

### 6. The village was never alone

Metal, salt and pottery came from outside; surplus grain went to a town
market; prices were regional. A local drought raises prices less if grain
can come in, and more if roads are bad or soldiers requisition it. Young
people left to serve in other households or move to town; raids, wars and
disease came in from outside. Our villages trade with nobody and nobody
migrates.

### 7. The year had a shape, and so did the family's work

Harvest needed every hand, women and children included; winter was for
crafts, repairs and building. Women's work (spinning, weaving, brewing,
food processing, childcare) was as large as men's and almost entirely
unpaid. Children worked from about seven. Our people hold one job all
year, children don't work and men and women are interchangeable. One
result: when land gets crowded every worker goes to farming and our
village stops making cloth altogether, where a real one kept spinning and
weaving at home.

### 8. Insurance was social, not financial

Kin networks, reciprocity between neighbours, patrons, temple or church
charity, scattered strips of land in several fields (so hail never
ruined one family completely) and household grain stores of a year or
more. We have a community granary run by "the farming business",
neighbourly gifts in coin, and a council.

### 9. Money was scarce and came from outside

Many ancient villages used little coin: barley or silver by weight as the
unit of account, payments in kind, tallies of credit. Coin came in when
surplus was sold to a town and left as taxes; a tax demanded in coin
forced peasants to sell grain at harvest when it was cheapest. Our money
is a fixed, closed stock: prices now adjust to it, but coin never arrives
by selling grain to a town or leaves as taxes.

### 10. Environment

Soil fertility and fallow, irrigation and salt (Mesopotamia), woods that
shrink when cut (ours regrow without limit), multi-year droughts and
volcanic winters (our weather has no memory).

### Already closer than before

The stress test pushed the demography toward a pre-industrial one: a fifth
of babies die in their first year, life expectancy at birth is about 35,
births run about 30 and deaths about 25 per 1,000 in ordinary years with
crisis years far higher, people marry around 21 and later when times are
hard, and healers save few lives. Ancient villages were often harsher
still (life expectancy 20–30), which the life table can be set to.
(Phase 2b's step 2 then made it a high-pressure demography: births and
deaths near 45 per 1,000, life expectancy about 25.)

### What to build next

Built as Phase 2b, below. Two of these change near-term what-ifs the most and fit together:
**peasant households that farm their own plots** (with land held by
households, seed kept back, and the landless working for wages) and
**debt and distress sales** (grain loans, then selling animals and land).
Then a **lord or state** that takes rent and tax out of the village, and
**a regional market** for grain with a transport cost. Choosing a time and
place would let parameters come from records: medieval or early modern
England has the best data (prices and wages, manorial accounts, parish
registers), Roman Egypt has census returns and contracts, Old Babylonian
Mesopotamia has loan and land contracts.

## Phase 2b: a peasant village (built)

The gaps above, built into the Phase 2 village one branch at a time, each
tested, sanity-checked and stress-tested:

| Step | Branch | Adds |
|---|---|---|
| 1 | `claude/peasant-farms` | families hold land and grain; the harvest is shared out in kind; a grain market among families (built) |
| 2 | `claude/seed-and-livestock` | seed kept back from each harvest; plough animals, herds and their losses; a high-pressure demography (built) |
| 3 | `claude/debt-and-distress` | loans, foreclosure, distress land sales, a debt jubilee (built) |
| 4 | `claude/lord-and-state` | a lord's land and rent in kind, taxes in coin, the lord's granary, armies and raiders (built) |
| 5 | `claude/regional-market` | a town grain price with a transport cost; coins that flow with trade; people leave and arrive (built) |
| 6 | `claude/household-work` | everyone at harvest, women's spinning and weaving at home, kin who help (built) |
| 7 | `claude/environment` | woods that shrink when cut, soil that tires, droughts that come in runs (built) |

### 1. Families hold land and grain (built)

- **Land:** at the start 30% of families hold none; the others' holdings
  are spread log-normally (a few big farms, many small ones), larger for
  families with more adults. The heir keeps the holding
  (`LandConfig.partible` splits it among children instead). A holding left
  vacant goes to a landless family, usually a young couple.
- **The harvest is shared out in kind.** The fields are still farmed as
  one, but each month's harvest goes into families' own grain stores: the
  labour share (70%) to the families of those who worked the fields, by
  how much they worked, and the land share (30%) to the families holding
  the land, by their plots. The council's levy comes off the top, and the
  farms keep back enough to sell for new tools.
- **Families live off their store.** Each family plans its own ration
  from its store and its expected share of the coming harvests (the same
  planning the village did, family by family), eats from it, and keeps
  enough to eat fully until its harvests come in plus a month's margin
  (less when grain is dear). It sells the rest on the village market;
  families short of grain buy there with coins. A smith's or a weaver's
  family buys all its food.
- **Coins:** families keep about a year of their coin earnings, since
  most of their income is grain; the customary wage follows that. Taxes
  fall on wages and grain sales.
- **New measures:** food eaten from families' own stores, grain sold,
  people in landless families and how well they ate; the stress test adds
  land and wealth inequality.

**What it changes.** Families eat about 80% of their food from their own
stores. The landless share grows from 30% to about 40% over 40 years as
the village grows and only heirs inherit land. In a drought, who goes
hungry now depends on who holds grain: without a council, the village's
worst month is 71% of need and landless families' 54%, with about 37 extra
deaths in three years. Families with grain keep it for themselves as the
outlook darkens, and grain dries up on the market. With the council's
reserve and relief the worst month is 91% (landless 88%), with about 13
extra deaths.

### 2. Seed grain and livestock (built)

- **Seed.** A quarter of the grain harvest (6 rations a plot) is picked
  as seed at harvest (August to October) before anything is shared out,
  and sown at the end of October; next year's harvests follow the share
  sown. Seed comes first, so a 40% harvest failure leaves families about
  half their grain. But no more than 40% of a month's harvest goes to seed
  (people sow less rather than starve now), and landholders make up a
  short store from their own grain at sowing if they can. A village sows
  only the plots that repay their seed, so a village thinned by famine
  farms less land, more intensively. Half the seed gives about 80% of a
  harvest (the labour goes on the plots that were sown), so sowing
  recovers within a year or two.
- **Livestock.** Families (landholders, at the start) hold plough
  animals: a full set (a quarter of a livestock unit a plot) raises farm
  output 30%, and the owners get that share of the harvest (hiring out a
  plough team). Herds grow 15% a year, are thinned each November to what
  can be fed through winter (the meat goes into the owners' stores), and
  die off in droughts and hard winters. Families with no food and no
  coins slaughter their animals; families short of coins sell them to
  families with coins to spare, and when many must sell at once the price
  collapses (to a fifth of an animal's worth at worst).
- **Famine foods.** Families still hungry find roots, greens, nuts and
  fish for up to 15% of their need (more in summer, less in a drought).

**A high-pressure demography.** As in most villages of this size before
modern times (and unlike north-western Europe's late marriage), women
marry young (about 18) and nearly all do; married women bear about six
children; more than a quarter of babies die in their first year and life
expectancy at birth is about 25. Births run about 45 and deaths about 40
per 1,000 in ordinary years. People put off marriage only a little in hard
times; what holds the village to its land is deaths: hunger, epidemics,
and now **plague** (about once a generation, killing a tenth to a fifth).
Couples are tracked, so widows and widowers are known: only women whose
husband is alive bear children, and widows up to 45 and widowers up to 55
remarry, the new spouse moving in with them and their children.

**What it changes.** Bad years now cast a shadow: a drought that eats
into the seed shrinks the next harvest too. Without a council, an April
drought costs about 23 extra deaths and 15 fewer births in three years;
landless families fall to 54% of their need in the worst month. With the
council, about 7 extra deaths and 91% for the landless. Three droughts in
a row cost a quarter to two-fifths of the village, which recovers slowly
over decades; a few runs in a hundred years see a third of the village
die in a year. Some villages never recover, as historically.

**Bugs the stress test caught on the way:** seed set aside from every
month's harvest until the store was full took the whole spring harvest
while people starved; seed sized by the village's full labour force grew
as weak survivors harvested less; and seed for all the land meant the
survivors of a famine could never sow enough, so villages died out to the
last person. Each was a rule no farmer would follow.

### 3. Debt, distress sales and a land market (built)

- **Help is mostly credit.** Neighbours' gifts cover at most half of what
  a family is short for its food; for the rest it sells animals, then
  borrows, then sells land. Firewood is gathered (up to 80% of the need)
  rather than borrowed for.
- **Loans** come from families with coins to spare (half of their spare),
  at 20% a year, up to half of what the borrower's land and animals are
  worth plus two months' wages on its word, and only for food. Loans are
  pooled in each village: every borrower owes the village's lenders, who
  share repayments by their claims. Borrowers pay half their coin income
  toward their debts, and half of any grain beyond two months' food in
  kind (borrow in spring, repay at harvest).
- **Foreclosure.** A debt that passes 90% of what a family's animals and
  land are worth is settled by taking them, animals first; the biggest
  creditors take them. Debt beyond twice what a family could ever borrow
  is written off, a loss to the lenders.
- **Land sales.** Families still short sell land to the families with the
  most coins to spare; land is worth 15 years of its rent at the usual
  grain price, and when many must sell at once its price falls, to 30% of
  its worth at worst.
- **Jubilee:** a `debt_jubilee` event cancels all debts (`--event
  debt_jubilee@MONTH`), the what-if of Hammurabi's edicts and Solon's
  "shaking off of burdens".
- **New measures:** debt, families in debt, interest, borrowing and
  repayment, land sold and foreclosed, animals foreclosed, land price.

**What it changes.** Borrowing follows the hungry gap each spring and
summer, and bad years leave debts behind. Over 40 years a seventh to a
quarter of the land changes hands through debt, the land Gini rises from
about 0.63 to 0.75-0.85, and the landless share (also swelled by younger
sons founding households of their own) rises from about 30% to between 30%
and 65%, depending on the run's bad years: the slow polarisation that
debt cancellations were meant to stop. A three-year what-if is mostly
unchanged by credit: in a drought, without a council, about 18 extra
deaths and landless families at 54% of their need in the worst month.

### 4. A lord and the state (built)

- **The lord's demesne.** A lord holds a quarter of the land. Its land
  share of each harvest goes to his barn, and tenants owe him labour days:
  a tenth of the labour share goes to him too. A fifth of the barn is
  carted to his hall each month; his steward offers 30% of the rest on the
  village market, and the coins go into his purse, outside the village.
  His household spends a little of the purse (5% a month) on the
  village's cloth, the only way his coins come back.
- **The state's tax** is collected in coin each November: a hearth tax of
  half a month's customary wage on every household and a land tax of a
  tenth of a year's rent on every plot families hold. Families without the
  coins have grain seized at the market price; what they still can't pay
  is let go.
- **Armies and raiders** (`army`, `raid`) take a fifth to two-fifths
  (raiders a tenth to three-tenths, and lives) of all grain and animals,
  the families', the farms' and the lord's.
- **Levers:** `--lord-charity` (the lord opens his barn to the hungry in a
  famine), `--remit-tax` (the state remits its tax in a famine year),
  `--no-lord`, `--no-state-tax`.
- **New measures:** grain to the lord (rent), carted away and sold by his
  steward, his barn and purse; the state's tax in coin and grain seized;
  grain requisitioned.

**What it changes.** About a ninth of the gross harvest (an eighth after
seed) goes to the lord, three-fifths of it carted out of the village; the
state takes a few weeks of each household's coin earnings a year. The
village needs a better harvest per farmer to carry that (farming output
was raised by a tenth, as estates bring the fields up to what can feed
the lord too). And both drain coins: before the regional market, prices
deflated for decades as coins left with taxes and the lord's sales and
nothing brought them back.

### 5. A regional market, migration and money that is metal (built)

- **The town's grain price.** In a normal year it sits where the
  village's grain is just worth carting there (the town price less 30%
  transport). It is dearest in June (10% above the year's average,
  cheapest after harvest), swings at random (a slow drift of a few
  percent), and rises with the region's harvest: a drought in the village
  is a dearth in the region too, at 40% of the local shortfall.
- **Merchants** buy the village's grain when it is cheaper than the town
  price less transport, and bring grain when the village price is above
  the town price plus transport, at most 15% of the village's monthly
  need a month either way (a cartload or two). Imports sell first on the
  village market after the farm store; exports are bought after families.
- **Money is metal.** Coins here are silver (or shells, or barley by
  weight): nobody prints them. They come in when the village sells grain
  to the town and leave when it buys grain there, pays its tax in coin or
  buys from its lord; half a percent of them is lost or buried each year.
  A `debasement` event (`--event debasement@MONTH`) cuts the coinage's
  worth by a quarter: the town asks a third more coins for its grain, and
  the village's coins buy less outside it. Prices in the village follow
  the coins it holds (the customary wage drifts with how many months of
  earnings families hold), not a printing press. Every coin is accounted
  for: the village's, the lord's and state's purses, the town's net
  purse, and coins lost.
- **Migration.** Young single people leave for the town (about 2% a year,
  up to three times that when a wage can't feed a family); in a famine
  whole families eating less than half their need leave together (5% a
  month), taking their coins and grain and leaving their land and debts.
  When hands are short (a wage buys more than 1.3 times a family's food,
  or land is plentiful), young people come from the region and join
  landholding families as servants. Young people marry sooner when land
  or wages can feed a family.
- **Levers:** `--no-town`, `--no-migration`.
- **New measures:** the town's price, grain exported and imported, the
  town's net purse, coins lost, emigrants and immigrants, grain they took.

**Recalibration.** With the lord, the state and the town all taking a
share, the village was rebalanced to stay near its size over a century:
farming output (above), partible inheritance by default (younger children
take a share of land and animals, as in Roman, Chinese, Islamic and
Frankish law; England's single heir is `LandConfig(partible=False)`),
interest at 20% a year on loans that are repaid partly in grain at
harvest, and a foreclosure that settles the debt.

**What it changes.** In an ordinary decade about 5% of the harvest is
carted to the town, coins flow in to pay for the lord's and the state's
take, and prices stay level instead of deflating. A few people leave and
arrive each year (about 3 and 2 per 1,000). In a famine the village price
rises until merchants bring grain, but only a cartload or two a month, so
a drought is still a famine; and families flee it. Births and deaths run
about 47 per 1,000 in ordinary years.

An April drought, 200 paired runs over three years:

| | With the council | Without |
|---|---|---|
| Extra deaths | 12 (80% of runs: -10 to +22) | 16 (-10 to +61) |
| Fewer births | 6 | 9 |
| Village smaller at the end (deaths, fewer births, people gone) | 37 | 47 |
| Highest grain price (normal year about 1.7) | 2.7 | 2.5 |
| Worst month, village | 90% of need | 86% |
| Worst month, landless families | 86% | 71% |

A third to a half of the loss is people leaving rather than dying: young
people go to the town when a wage no longer feeds a family, and the
hungriest families flee. Grain from the town tops the village up when its
price is high, so the drought costs fewer lives than in step 3, but the
village is smaller for years.

**Checks.** None of the stress test's 55 scenarios drifts over 40 years
(the village grows about a sixth in 40 years, with births and deaths
both near 47 per 1,000; three droughts in a row cost a fifth of it, and a
drought every other year halves it, as expected). The sanity check's 733
runs pass; a hamlet of 20 starving out or being abandoned in a famine now
counts as a rare disaster, as many did, rather than nonsense.

### 6. Everyone at harvest, cloth made at home, kin who help (built)

- **All hands at harvest.** From July to October smiths, weavers and
  woodcutters spend 30% of their days in the fields (their trades make
  that much less), and children of 10 to 14 and people of 60 to 69 glean,
  bind and carry at 30% of a worker. Their families earn a share of the
  harvest for it. Help adds about a fifth to the labour in the fields at
  harvest; farming output per farmer was lowered (to 1.72) so the village
  grows as much food as before, from more hands.
- **Homespun.** The rest of the year women of working age spin and weave
  at home in the evenings and slack months, a twentieth of a weaver's
  output each. Families wear their homespun first and spend that much
  less on bought cloth, so a poor family is clothed even when it can buy
  nothing, and the village needs fewer weavers.
- **Kin.** Each family is linked to the family it came from (the groom's,
  for a new household; at the start, a family of the village a
  generation older). Before turning to the neighbours or to a lender, a
  family that can't afford its food gets grain from its kin, both ways
  along the link: parents help their married sons, and sons their old
  parents, each giving up to half of the grain they could spare.
- **Levers:** `--no-kin-help`; `WorkConfig(enabled=False)` turns all of it off.
- **New measures:** homespun cloth, harvest help, grain given by kin;
  cloth worn per person now counts homespun.

**What it changes.** Help at harvest adds about 80-90 workers' worth to
the fields from July to October; craftsmen's families now earn grain at
harvest, and families with children of 10-14 earn more. Homespun is about
a sixth of the cloth worn, so the village keeps a weaver or two fewer. Kin
pass on about 250 rations a year in an ordinary decade, much of it to
young couples and old parents. In a village-wide drought kin help little,
since they are short at the same time: without a council, about 17 extra
deaths with it and 18 without, and 5.6 against 6.7 months on short
rations. Kin matter most for a family's own misfortune (a dead
breadwinner, a burned store), which a village-wide what-if doesn't show.
With the council, an April drought now costs about 11 extra deaths.

**Checks.** The stress test's 62 scenarios (seven new: no kin help, no
household work, no lord, no state tax, a charitable lord with tax
remitted, no town, no migration) show no drift beyond what each scenario
is meant to do. Without the town, the village's coins drain away with its
coin taxes and the lord's sales and nothing brings them back: prices sink
to a twentieth over 40 years, the logic of metal money in a closed
village. The sanity check's 733 runs pass.

### 7. Woods, soil and weather with a memory (built)

- **Droughts come in runs.** A drought (or a good year) makes another the
  next April likelier: 30% instead of about 8% (or 12% for a good year).
  In the long run they are no more frequent than before (10% and 15% of
  years), but they cluster, as dry spells and wet spells do. A forced
  drought in a what-if raises the chance of another in the year after.
- **Cold years.** About once in two centuries (`cold_years`) a great eruption
  veils the sun: two cold summers with harvests 30% short and more
  firewood needed, as in 536 or 1816.
- **Woods** are a stock of standing wood that regrows logistically, 15% a
  year at its fastest (coppice is cut every 10-20 years); untouched they
  would hold 40 years of the village's firewood. A village starts with its
  woods in balance with its cutting and gathering, and they can bear about
  half again as much for good. Beyond that they thin, and as they thin a
  day's work cutting or gathering wood goes less far (with the square root
  of the wood standing). Forest fires burn a few percent of the woods a
  month while they last, which takes years to grow back. Half of what
  families gather isn't wood (dung, straw, furze), so it doesn't depend on
  the woods.
- **Soil** fertility heads toward 1 - 0.2 x (crowding - 1), where crowding
  is people per plot against the default village's 2.9, between 0.6 and
  1.1, closing a tenth of the gap a year. Crowded land is cropped without
  enough fallow and tires; land left to rest after a famine recovers.
  Plough animals still add their 30% at once; soil is the slow part.
- **New measures:** woods (against the start), wood burned, soil fertility.

**What it changes.** Little in three years: the woods and soil move over
decades, so a near-term what-if is changed mostly by droughts that now
come in runs (after a forced April drought, 30% of runs have another the
next April, against 10%) and by the rare cold years. Two cold years cost
a quarter of the village within a decade (its rested soil then yields 3%
more), and 40 years later it is still smaller than it was. Over decades
the woods and soil put limits on growth that weren't there: a village
with land enough to double in 40 years cuts its woods to under two-fifths
of what they were, still falling; a village on crowded land loses 3-5% of
its harvests to tired soil. In the default village the woods stay within
a few percent of where they started, and the soil within 2%.

**Checks.** The stress test's 65 scenarios (three new: no woods or soil
limits, droughts without runs, two cold years) show no drift beyond what
each is meant to do. The landless share's trend is now checked in points
a decade, since it is often small: it falls after deaths free up holdings
and rises again as the village grows. The sanity check's 733 runs pass;
its 10-run settings now allow a single disaster, which is a 10% share by
luck alone.

## Checking Phase 2b (built)

Before growing the model, a round of checks on the finished village:

- **Invariants every month.** `econ_sim/checks.py` checks the state for
  things that must always hold: land conserved (families' plus the
  lord's), debts and the claims on them balanced in every village, nothing
  held negative, everyone in a household of their own village, couples of
  one man and one woman, kin links within a village. They hold every month
  across eight settings (several villages, no council, one disaster after
  another, heirs keeping the land, a hamlet, crowded land, many arrivals),
  and are now part of the tests and of every sanity-check run; tests break
  a world on purpose to show each check fires. Money and food were
  already checked.
- **Pairing.** For every village event, a run with the event forced in
  month 7 matches its baseline exactly until then.
- **A code review** found seven bugs, all fixed with regression tests:
  in harvest months the year's food supply counted the seed about to be
  picked as food, so a drought harvest was rarely seen as a famine (the
  council kept levying grain, famine levers didn't trigger); a run
  starting in November or December began with a year's seed made from
  nothing; a family whose last member married out was treated as dead
  (its debts written off, its loans cancelled, and under an heir-takes-all
  rule its land handed to strangers); grain from kin was spread over the
  year instead of eaten when needed; borrowers with coins to spare didn't
  pay off their debts as documented; the state taxed households with
  nobody left; and a village with no households misdirected the savings
  of the dead. Long-run outcomes barely moved.
- **Final runs:** the full sanity check's 2,930 runs all pass, and none of
  the stress test's 65 scenarios drifts over 100 years and 16 seeds
  beyond what each is meant to show.
- **The headline what-if moved.** An April drought now costs about 35
  extra deaths over three years with the council (80% of runs: -9 to
  +144) and 48 without (-10 to +184). Most of the rise since step 6 is
  step 7's droughts in runs: in 30% of runs the forced drought brings a
  second the next year, and two in a row is a great famine. With
  `--no-drought-runs` it costs 15 and 22. Since this village's multi-year
  famines are too deadly (see below), the larger numbers are likely too
  high until calibration.
- **The full sanity check** (2,930 runs) found two more problems, both in
  century-long runs, both fixed: after a plague halved a village a wage
  briefly bought four or five families' food and newcomers poured in, a
  quarter of the village a year (now at most about 6%); and after a
  century, rounding left over from large debts tripped the debt check's
  tolerance (now a thousandth of a coin). The century setting then shows
  only disasters, within what it allows.
- **The 100-year stress test** (16 seeds) found a monetary death spiral:
  a village that stopped selling grain to the town (or had none) paid its
  coin tax every year and got no coin back; the wage level that prices are
  reckoned in can fall only about 11% a year, so the tax took nearly all
  the coins each year, prices deflated a thousandfold, trade seized, and
  the village died out within 50-90 years. The state now takes coins only
  beyond what a family keeps for food and firewood, and grain for the
  rest (where coin is scarce, the tax is paid in kind). Its take is
  unchanged; a village without a town now deflates but lives.
- **Speed.** Two parts of setup grew with the square of the population,
  and three monthly steps scanned everyone once per village; fixed, with
  identical results: a million people in 1,000 villages now take 1.7
  seconds a month (4.9 before) and 19 seconds to set up; 200,000 people
  take 2 seconds to set up (13 before).
- **Plausibility.** Against a high-pressure pre-industrial population
  (12 runs, years 6-30):

| Measure | Model | Historical range |
|---|---|---|
| Births / deaths per 1,000 | 48 / 44 | 40-50 / 30-45, crisis years far higher |
| Infant deaths per 1,000 births | 253 | 200-300 |
| Life expectancy at birth / at 5 | 23 / 37 | 20-35 / 40-45 at the same e0 |
| Women's mean age at first marriage | 18.0 | 16-20 (east of the Hajnal line) |
| Women 20-24 married | 91% | 75-95% |
| Under 15 / over 60 | 38% / 5% | 35-40% / 5-8% |
| Household size | 4.4 | 4.5-5.5 |
| Landless families' members | 22% | 20-50% |
| Seed, as a share of the harvest | 15% (yield 7:1) | 20-33% (3-5:1 in medieval Europe) |
| Lord, state and council's take | 15% of the harvest | 25-50%, with the tithe |
| Grain price, June over October | +4% | +10-25% |
| A labourer's wage, in families fed | 0.93 | about 1 |

Most of it fits. Yields are high, the take is low (there is no tithe),
grain prices barely rise before the harvest (prices look a year ahead,
and nothing yet makes peasants sell at harvest to pay their rent and
tax), adults die a little fast, after a plague the real wage jumps too far
(four or five times, where England's roughly doubled over decades after
the Black Death), and three droughts in a row cost about two-thirds of
the village (a third flee, the rest die), where the Great Famine of
1315-17 killed perhaps 10-15%: Phase 3's calibration step addresses these.

## Phase 3: from a village to a region, then a country (planned)

Phase 2 built one village of about 1,000 people in rich detail. The
questions worth asking next are regional: a drought over half a province,
plague coming up the roads from a port, a tax demanded in coin in a bad
year, an army marching through, a ban on grain exports. Answering them
needs many villages and their market towns, linked by roads, trade,
migration and a state, at 10,000 to 1,000,000 people first, and up to
10 million later. The horizon stays 12–60 months, and every step stays
paired, tested, sanity-checked and stress-tested.

### Where we start (measured)

One month of simulation, on one core:

| People | Villages | Per month | Setup | Memory |
|---|---|---|---|---|
| 1,000 | 1 | 0.01 s | 0.1 s | |
| 20,000 | 1 | 0.03 s | 0.4 s | |
| 50,000 | 50 | 0.07 s | 1 s | |
| 200,000 | 200 | 0.4 s | 2 s | |
| 1,000,000 | 1,000 | 1.7 s | 19 s | 300 MB |

So a paired three-year what-if takes about 15 seconds at 100,000 people
and two minutes at a million; 100 paired runs (for the average effect and
its range) take about 25 minutes at 100,000 people and three and a half
hours at a million on one core (a quarter of that on four). At 10 million a single run would take about 10 minutes, which is
too slow, and the per-person detail (couples, heirs, kin) assumes one person
per row.

**Targets.** Region (~100,000 people, ~100 villages, a few towns): 100
paired three-year runs in under 10 minutes on 4 cores. Province (~1
million): one paired run in under a minute, 20 runs in under 20 minutes.
Country (~10 million): one paired run in under 5 minutes.

**How.** First, remove what doesn't scale: the remaining loops over
villages (event rolls, weddings, land and animals changing hands, holdings
left vacant, arrivals) become group-by operations on rows sorted by place;
rows are compacted once a month instead of each time someone dies, is born
or leaves; setup is vectorised; seeds run in parallel. That should bring a
million people under a second a month. For 10 million there are two ways,
and the plan is to try the first:

1. **A sample with weights.** Simulate one person in ten (or a hundred) and
   let each stand for ten: every rule and every family detail keeps working,
   and only totals are scaled. Check it against a full million: averages
   and what-if effects should match within their noise. Small places need a
   larger share sampled, or they behave like the 20-person hamlet.
2. **Cohort rows.** Rows that each stand for many similar people (the
   `count` column was built for this), with marriages, heirs and kin as
   flows between groups. Faster, but a rewrite of the household rules.

### What a region adds

1. **A map.** Places with coordinates and terrain (arable plain, upland
   pasture, river valley, forest, coast), linked by roads and rivers; moving
   a cartload costs more by road than by river, and more uphill. Weather
   falls on the map: a drought covers a region and fades with distance,
   rather than hitting each village on its own.
2. **Market towns and a city as places of their own.** Artisans, merchants,
   a weekly market, a town council and its granary; towns die faster than
   they are born and live on migrants. The town grain price is set by what
   the villages bring and the town eats, not given from outside; only the
   region's border or port faces an outside price.
3. **Trade along the network.** Grain, animals, cloth, tools and wood move
   between places where the price gap beats the cost of carriage, up to what
   carts and boats can carry. Upland villages sell animals and wool and buy
   grain; villages near towns sell grain; prices converge along good roads.
4. **People move across the region:** young people to towns or to villages
   with land, harvest labour in season, families fleeing famine to towns
   (where they die of fevers), settlers clearing new land.
5. **Epidemics that travel.** Disease spreads within a place by contact and
   between places along trade and migration (each place with its own sick,
   recovered and dead). Plague arriving at a port reaches the hinterland in
   months; quarantine and closing markets are levers.
6. **The state.** Provinces and their tax quotas (fixed sums or shares,
   which behave very differently in a bad year), a treasury, officials and
   soldiers to pay; public granaries that buy cheap and sell dear; famine
   policies as levers (tax remission, relief, export bans, price caps,
   moving grain between provinces); armies raised from the villages, which
   march along roads, eat and requisition as they go; debasement as policy.
7. **Lords, the church and mills.** Lords with several manors and an
   absentee lord's steward; the church's tithe (a tenth of the harvest) and
   parish poor relief; mills owned by the lord where peasants must grind.
8. **Money at the scale of a region.** One coin stock flowing between
   places: coin gathers in towns and drains from the countryside at tax
   time; merchants and town lenders lend to villages; prices differ by
   place and season. Where coin runs short, people pay in kind: wages,
   rents and debts in grain, barter between neighbours, so a place drained
   of coin slows down instead of seizing up (the village check found a
   place without coin dying of it).
9. **Firms.** Individual workshops (a smithy, a mill, a weaver's shop) with
   owners, capital and apprentices, that open, fail and pass to heirs,
   instead of one business per trade per village.
10. **Crops and land use.** Several crops (wheat, barley, rye or millet,
    pulses) with their own seasons and yields; fallow and rotations
    (two-field, three-field); pasture against arable; clearing woods for
    new fields when land runs short.
11. **Customs that differ by place.** Inheritance (partible here, one heir
    there), age at marriage, dues to the lord: neighbouring villages under
    different customs diverge, which a region makes visible.

### How it fits together

- **Places, not just villages.** The `location` index becomes a place
  with a kind (village, market town, city, port), coordinates, terrain and
  a province. Everything that is per village today is per place.
- **A network, not all pairs.** Roads and rivers are edges with a cost of
  carriage. Each village trades through its nearest market towns, and
  towns with each other along the network (the central-place pattern), so
  the work grows with the number of roads, not with the square of the
  number of places.
- **Markets clear by place.** Each place posts what it offers and wants;
  merchants move goods along edges where the price gap beats the cost, up
  to what an edge can carry in a month; prices then adjust. One pass a
  month, as today, with the town as the hub.
- **Epidemics as counts per place:** the susceptible, sick and recovered
  in each place, stepped within the month (plague moves in weeks), spread
  between places in proportion to the people and goods that travel. The
  sick are then drawn from the people table as today.
- **Regions from a few settings or from a file.** A generator lays out
  N villages around M towns on a map with terrain; a calibrated run reads
  places, roads and starting holdings from a file.
- **The month stays the step**, and the paired what-if stays the product:
  the same luck in both runs until the event, now with effects reported
  per place as well as in total.

### Calibration: choose a time and place

The village is plausible but not of anywhere. Checked against a
high-pressure pre-industrial population, most of it fits; three things
don't: seed is only a seventh of the harvest (a yield of 7 to 1, where
medieval Europe managed 3 to 5), the lord, the state and the council take
about 15% of the harvest (25-50% was usual, and there is no tithe yet),
grain is only 4% dearer before the harvest than after (10-25% was usual),
adults die a little fast (life expectancy at 5 is 37 years, against 40-45
in model life tables with the same life expectancy at birth), after a
plague food gets too cheap against wages (a wage briefly buys four or
five families' food), and multi-year famines are far too deadly (three
droughts in a row cost two-thirds of the village; the Great Famine, with
harvests 40% short two years running, killed perhaps 10-15%). Phase 3
fixes these by choosing a reference, most likely **England around 1300**
(manorial accounts, prices and wages, the 1279 Hundred Rolls, the poll
taxes, the Great Famine of 1315-17 and the Black Death as tests), and
setting parameters and the starting state from it: age structure,
holdings, yields, rents, prices and wages. The Great Famine and the Black
Death then become validation runs: the model, started in 1314, should get
the famine's toll and prices about right.

### Build order

Each step on its own branch, with tests, invariants, sanity and stress
checks on region settings, and what-if numbers written up here:

| Step | Branch | Adds |
|---|---|---|
| 1 | `claude/phase3-speed` | group-by instead of loops over villages, one compaction a month, parallel seeds, a benchmark script with the targets above (built) |
| 2 | `claude/region-map` | places, terrain, roads and rivers, costs of carriage, weather that falls on the map; regions generated from a few settings (built) |
| 3 | `claude/market-towns` | towns as places; the town price set by supply and demand; grain and goods carried between each village and its town; an outside price at the border (built) |
| 4 | `claude/trade-network` | trade between towns along the network (and a city), what roads and rivers can carry, animals and wool; specialisation by terrain (built) |
| 5 | `claude/regional-migration` | builds on migration by how good a place is (below): distance, towns as destinations, harvest labour, famine refugees (built, in Rust) |
| 6 | `claude/epidemics-spread` | disease spreading within and between places; quarantine |
| 7 | `claude/state-and-war` | provinces, tax quotas, a treasury, public granaries, famine policies, armies on the move |
| 8 | `claude/church-and-manors` | the tithe and parish relief; lords with several manors; mills |
| 9 | `claude/crops-and-fallow` | several crops, rotations, pasture, clearing woods |
| 10 | `claude/firms` | individual workshops instead of one business per trade |
| 11 | `claude/calibration` | England c. 1300 (or another reference); validation against the Great Famine |
| 12 | `claude/ten-million` | a weighted sample (or cohorts) for 10 million people, checked against a full million |
| 13 | `claude/region-dashboard` | maps and side-by-side what-ifs: prices, hunger, disease and migration by place (the map and the paired what-if built in Rust: `econ-sim view`, "Rust engine", section 16) |

Steps 1-5 make a working region; 6-8 add the what-ifs people ask most
(epidemics, wars, policy); 9-10 deepen the economy; 11-13 make it a
calibrated, country-sized tool.

### 1. Speed (built)

`scripts/benchmark.py` times setup and a year of months at 1,000 to
1,000,000 people (regions of 1,000-person villages) and checks the targets.

| | Setup, 1,000,000 people | A month, 1,000,000 | A month, 100,000 |
|---|---|---|---|
| End of Phase 2b (checks branch) | 25 s | 2.3 s | 0.16 s |
| Step 1 | 1.8 s | 1.5 s | 0.12 s |

- **Setup** no longer grows with the square of the population: villages'
  people are put together in one go, ages are worked out once, and
  children join a mother by a sorted search instead of one at a time.
- **The month** does each piece of work once: who works where and how hard
  is worked out once while nobody joins, leaves or changes trade (it was
  done eight times); rows emptied by deaths and departures are dropped
  once at the end of the month, in place, and the table keeps spare room
  so newborns and newcomers don't copy it; loops over villages became one
  sort and a walk over slices (healers, council staff, newcomers, weddings,
  land and animals going to the biggest buyers and creditors, people
  changing trade); births are drawn only for women who can conceive.
  Every change but two gives identical results; the two (newcomers placed
  and people moving trade, both drawn all at once) give the same
  distributions with different draws.
- **Runs go on all cores.** A batch of runs, and both arms of a paired
  what-if, run in parallel processes and return only their records and
  log (`--workers`, or `ECON_SIM_WORKERS`); results are identical however
  many cores. The sanity check runs in parallel too: its 733 runs take under
  two minutes instead of about fifteen.
- **The sanity check's disaster allowance is now a proper test.** A setting
  fails when its number of disasters would happen less than 1% of the time
  at the allowed share; before, two disasters in a 10-run setting (or six
  in 100) failed by luck alone.

Measured on 4 cores:

| Target | Measured |
|---|---|
| Region: 100 paired three-year runs of 100,000 people, under 10 minutes | about 4 minutes (8 pairs in 20 s) |
| Province: one paired run of 1,000,000 people, under a minute | 58 seconds |
| Province: 20 paired runs of 1,000,000, under 20 minutes | 9.6 minutes |

(The 20 province runs also show what a region buys: a drought over all
1,000 villages costs about 18,300 extra deaths in three years, and 80% of
runs fall between 15,800 and 21,000, a far tighter range than one
village's.)

A month at a million people is now a long tail of whole-table passes, none
above a twentieth of the time; the next large step (10 million, step 12)
needs the weighted sample, not more of this.

### Migration by how good a place it is (built)

Small villages do die out: a run of disasters or a poor living, and people
simply move away, as from thousands of England's deserted villages after
1350. Who leaves and who comes now follows how good a place to live a
village is (1 = an ordinary one), `migration.appeal`:

- **Livelihood:** what a wage or a share of the land feeds, against the
  usual (about 1.1 families' food).
- **Safety, as remembered** (over about two years): hunger (the share of
  need not eaten), and danger: deaths beyond what the usual mortality and
  chance would bring (plague, famine, raiders; one death more in a hamlet
  is luck, not danger), a known epidemic even where few have died yet, and
  grain plundered by soldiers.
- **Size:** below 50 people a village is a poorer place (no plough team, no
  church or market, nobody to marry), by the square root of its size.
- **Land to spare:** the land per person against the usual density, to the
  power of the land's share of the harvest (0.3), within 0.7-1.5. A village
  thinned by famine or plague has holdings going begging and draws people
  (as lords after 1350 competed for tenants); a crowded one sends them
  away. Without it a remnant of 150 on land for 1,000 kept losing its young
  and its coins for decades instead of filling up again.
- **The lord's take**, against the usual 11% of the harvest.

People leave more as the place is worse than ordinary: young singles (2.5%
a year in an ordinary village), and now whole families (0.2% a year for the
landless, a fifth of that for landholders), times one plus three times the
shortfall; and people follow those who went before (one plus ten times the
share of the village that left in the past year). In a famine the hungriest
families still flee, and while plague or raiders are about families flee
them (about 1% of families a month in a plague). With several villages, half of those who leave settle
in another village that is a better place (chosen by its people times how
much better), bringing their coins and grain; the rest go to the town or
beyond. Young people come from beyond only to clearly better places (above
1.2), and settlers take up holdings a famine or plague left empty (2% of the
room on the land a year) where the place is safe enough. New measures: how
good a place, families that left, people who moved within the region, empty
villages; a what-if now reports the people who left.

**What it changes** (24 runs each):

| | 60 people | 100 | 300 | 1,000 |
|---|---|---|---|---|
| Ordinary luck, 20 years: size at the end (died out) | 48 (2 of 24) | 88 (0) | 282 (0) | 918 (0) |
| Plague, drought and raid in the first two years: size after 5 years | 18 | 41 | 152 | 528 |
| ... after 20 years (died out) | 6 (5 of 24) | 22 (4) | 205 (0) | 654 (0) |

Large villages lose about a quarter of their people to departures in the
five years after such a run of disasters (on top of the dead) and then
recover, as settlers take up the empty holdings; small ones hollow out,
since their young leave and their size and memory keep newcomers away. A
village of 100 on crowded land under a harsh lord (40% demesne, a quarter
of labour owed) empties in 13 of 24 runs within 40 years, where an ordinary
one empties in 2. In a region of ten villages of 60 to 1,000 people, about
18 people a year move between villages; the smallest dwindles (60 to a
median of 18 in 40 years), and in 1 of 8 runs two villages are empty. A
village of 1,000 with ordinary luck loses about 9 people a year and gains
3 from beyond (the countryside sends its surplus to the towns), and
settles about a tenth below its starting size within ten years, where
land to spare balances the pull of the towns. In a three-year what-if, a
plague in month 4 kills 74 more of 1,000 and drives 47 more away (80 leave
instead of 33); a drought kills 39 more and drives 57 more away.

Later: serfdom as a lever (a lord who can hold his tenants), distance and
towns as destinations (step 5), and news that travels (people hear of a
plague before it arrives).

### 2. A region on a map (built)

Villages now lie on a map (`geography`), and `geography.region` lays a
region out from a few settings: villages about 3 km apart on a rough grid,
hills to the west, a river across it, woods, perhaps a coast; village sizes
spread around a mean (bigger in the valley, smaller in hills and woods);
market towns where the people are (one for every 25 villages, the first on
the river); roads to each village's three nearest neighbours and from each
town to its nearest villages, joined up so every place can be reached. A
calibrated run can give its own places, roads and rivers instead
(`VillageConfig.x`, `y`, `terrain`; `MapConfig.towns`, `roads`, `rivers`).
Without a map (`MapConfig.enabled` False) everything is as before: the same
results, number for number.

- **Carriage.** Each village trades grain with the market town it can
  reach most cheaply. Carting grain costs 15% of its price (loading, tolls,
  dues, the merchant's margin) plus 1% a km by road, more across hills
  (x1.6) and through woods (x1.3), and half that by river (overland
  carriage cost about twice the river rate in 14th-century England); in a
  generated region that comes to 17-31% (it was 30% for every village). A
  remote village starts with cheaper grain and fewer coins, at the margin
  where its grain is worth carting to town; one no road reaches never
  trades.
- **Weather falls on the map.** Each season's weather is a smooth random
  field (random Fourier features, changing over about 250 km): every
  village keeps its usual chance of a drought or a good year, but
  neighbours share them, a drought never borders a good year, and a
  province can have a dry east and a good west. Hard winters likewise; a
  volcano's cold years strike everywhere at once. The town price follows
  the whole region's harvest, not each village's own. Events have a
  `reach` (village, weather, region); plague, fires, armies and disease
  still strike village by village until steps 6-7.
- **Terrain** changes what the country gives: hill pasture winters twice
  the animals, river meadows 30% more; woods hold 2.5 times the usual
  wood, hills 0.7; woods, coast and river give more famine foods (nuts,
  game, fish), hills fewer. A plot is still what one worker farms, so hill
  villages simply hold more acres to the plot.
- **People who move go mostly nearby:** each 15 km farther makes a village
  e times less likely to be chosen (an early piece of step 5).
- **Events over part of the map:** `ScheduledEvent(near=(x, y, km))`, or
  `--event drought@4@X,Y,KM` on the command line.
- **Results by place:** each run keeps population, births, deaths, ration,
  grain price and departures for every village, month by month; a region
  what-if is reported where the events struck and elsewhere, by terrain and
  by distance from market, and `places.csv` has a row per village.
- **Speed:** no cost. A month of 1,000,000 people in 1,000 villages takes
  1.4 s on a map (1.5 s without); laying out 1,000 villages takes 0.1 s,
  5,000 about 5 s.

**Weather on the map makes regional famines possible.** A region of 50
villages (20,565 people), 40 years, 12 runs:

| | Each village its own weather | Weather on the map |
|---|---|---|
| Deaths per 1,000 a year: usual / 1 year in 20 / worst | 47 / 55 / 65 | 45 / 56 / 250 |
| Years the whole region ate under 95% of its need in some month | 2.3% | 12.3% |
| ... under 85% | 0% | 5.2% |
| Grain price peak against the year's average, 1 year in 20 | 1.09 | 1.36 |

With its own weather, one village's drought was offset by its neighbours'
good years, and the region as a whole never went hungry. On the map they
suffer together, as southern and eastern England did in the droughts of
the early 14th century. It also shows, now at the scale of a region, a
flaw already noted under calibration: three droughts in a row (the runs
make that about one year in a hundred) kill 15%, then 25%, then 13% of the
region, where the Great Famine of 1315-17 killed perhaps 10-15%. Step 11
must fix this.

**A drought over part of the region** (50 villages, 40 paired runs over
three years, a single drought in April, no runs of droughts):

| | Extra deaths | Per 1,000 | Worst month (ration) | People who left | Highest grain price |
|---|---|---|---|---|---|
| Over the whole region | +520 | 25 | 98% -> 88% | 546 -> 1,118 | 1.50 -> 2.39 |
| Over the west (19 villages, 7,351 people): there | +170 | 23 | 98% -> 88% | 198 -> 407 | |
| ... elsewhere (31 villages, 13,214) | +7 | 0.5 | 98% -> 98% | 347 -> 353 | 1.50 -> 1.71 (region) |

The struck villages suffer almost as much as in a region-wide drought:
merchants carry at most 15% of a village's need a month, and the region
has no grain trade of its own yet, so the east's harvest barely reaches the
west; twice as many people leave. Distance from market hardly matters yet
for the same reason (in the region-wide drought: 26, 27 and 24 extra
deaths per 1,000 in the nearest, middle and farthest thirds). Terrain does
a little: the valley's meadows and fish help (22 per 1,000), the hills,
with fewer famine foods, fare worst (29). Market towns that set their own
price (step 3) and trade along the roads (step 4) are what will let a
region share a local dearth.

### 3. Market towns (built)

On a map, market towns are places of their own (`VillageConfig.kind`
"town"): people with households, births and deaths, councils and healers,
but no farmland. `geography.region` puts an eighth of the region's people in
them (each town the size of its share of the countryside around it, at
least 300), and the town on the river trades with the world beyond. The
step-2 map's towns were only points that villages carted grain to; now:

- **Townsfolk** work in crafts, a third more skilled than villagers, buy
  their grain and firewood (a town has little woodland), die a quarter
  faster than villagers (crowding, dirt, fevers) and live on migrants:
  half of those who leave a village for beyond go to its market town, where
  any family can take in a servant or an apprentice.
- **Grain dealers** keep each town's store (three months of its need at the
  start) and coins. They buy grain from the villages that trade with the
  town when it is cheap enough there to be worth carting, sell it in the
  town, and send it back out to villages in a dearth. **A town's grain
  costs the villages' price plus carriage, marked up as the dealers' store
  runs below three months**: the town price is set by what the villages
  bring and the town eats. The dealers' earnings (half of their coins
  beyond their working stock, each month) go to the town's families.
- **Merchants carry goods both ways** between each village and its town:
  grain, cloth, tools and firewood, wherever the price gap beats the
  carting (cloth and tools a quarter as dear to cart as grain, firewood
  twice), up to a fifth of the village's monthly need of each, a full load
  once the gap beats the carting by a tenth, less for less. Goods go on
  consignment, sold where they arrive for the business that made them.
- **The rents of the countryside feed the towns.** 40% of the grain carted
  from each lord's barn is sold to the dealers of his market town (the rest
  still goes to a hall, a court or a war far away), and his household
  spends a quarter of his purse there each month: half on townsfolk's
  service (servants, masons, carters, clerks), half on cloth.
- **Only a border town trades with the world beyond**, at the outside price
  (the Phase 2 town price), carting costing 15% of it, up to half the
  town's monthly need either way.
- **Townsfolk live on coins:** a town's wage follows its families' money
  against 2.5 months of their coin earnings (villagers, paid mostly in
  grain: 12).
- Without a map nothing changes, number for number. (One fix applies
  everywhere: a family leaving its village could take in a newcomer the
  same month, who then vanished with it uncounted.)

**Getting the coins to go round.** Each first attempt failed in a way
worth recording: a town price set by a year's cover with a lagging
forecast swung the town between glut and hunger every eight months (fixed
by pricing from the villages' price and the dealers' store, and loads
that grow with the margin); a town whose only income was selling cloth to
villagers starved with grain in the dealers' store (until the lords'
rents came to town); a lord who could only spend on cloth hoarded 80,000
coins while the town's looms ran flat out (until he paid for service
too); and townsfolk with nothing in the countryside to buy hoarded 60,000
while the villages' prices halved, because the wage rule took a town to be
short of coins at 12 months of its earnings (until towns had their own
measure and villages could sell cloth and firewood in town).

**Over 40 years** (25 villages and their town, 8 runs with random events):

| Years | 0-5 | 10-15 | 20-25 | 35-40 |
|---|---|---|---|---|
| Share of people in the town | 12.0% | 12.3% | 12.8% | 11.9% |
| Grain price: town / villages / beyond | 1.67 / 1.28 / 1.59 | 1.12 / 0.79 / 1.56 | 1.44 / 1.05 / 1.55 | 1.47 / 1.02 / 1.60 |
| Town: share of need eaten (worst month) | 98% (78%) | 100% (90%) | 96% (76%) | 96% (64%) |
| Grain carted to the town a month (rations) | 705 | 976 | 831 | 805 |
| Sold beyond the region a month | 19 | 287 | 124 | 122 |

The villages' grain price holds over the decades (its spread across runs,
0.5 to 1.9 by year 40, is the same as on the step-2 map: it follows each
run's weather), and the region sells a little grain beyond. A town's
worst months come in region-wide dearths: villagers keep their grain, the
dealers' store runs dry, and the town goes hungry, once (two droughts
running) to a fifth of its need for a few months.

**A drought** (50 villages and 2 towns, 23,369 people, 40 paired runs over
three years, a single drought in April):

| | Extra deaths | Per 1,000 | Worst month (ration) | People who left |
|---|---|---|---|---|
| Over the whole region: villages | +284 | 14 | 96% -> 88% | 541 -> 844 |
| ... the towns | +240 | 86 | 83% -> 59% | 263 -> 694 |
| Over the west (19 villages and a town, 8,865 people): there | +214 | 24 | 96% -> 88% | 270 -> 493 |
| ... elsewhere (14,504) | +2 | 0.1 | 95% -> 95% | 534 -> 544 |

The towns now suffer most in a dearth, six times the villages' toll per
head, as the urban poor did: the region's grain price peaks at 3.2 (1.8
without), and townsfolk leave. A drought over the west is still borne there: its
villages trade with the town in the west, which the drought struck too,
and towns do not trade with each other yet. That, and grain carried far
along roads and rivers, is step 4.

**Limits found:** a town bigger than about a fifth of its countryside
cannot be fed (carts bring at most a fifth of each village's need); with
only cloth, tools and firewood to make, nine in ten townsfolk become
weavers (more trades come with firms, step 10); only grain crosses the
border.

**Speed:** a month of 1,150,000 people (1,000 villages and 40 towns) takes
2.1 s, about a third more per person than the step-2 map, spread over the
whole month rather than in the towns' own code: a paired three-year run
takes about 80 s on two cores, a little over the one-minute target for a
million.

### 4. A trade network (built)

- **Routes between towns.** Each market town finds the cheapest way to
  its six nearest towns over the roads and rivers (a search from each town
  that stops once it has reached them: 0.2 s for 5,000 villages and 200
  towns), with the share of the way by water.
- **Grain between towns.** A town's dealers buy from a neighbouring town
  cheaper by more than the route costs (bulk dealers pay 5% for loading,
  tolls and dues, against 15% for petty carting between a village and its
  market, plus the way), a full load once the gap beats it by a tenth, up
  to 30% a month of the need of the buying town's market (the town and its
  villages) by road, three times as much by river, from what the selling
  town holds beyond a month of its own need, paid at the seller's price.
  Cloth, tools and firewood go between towns on consignment the same way.
- **A town prices its grain from its cheapest source**: its villages at
  their prices plus carriage, or a neighbouring town plus the route (a
  city amid starving villages no longer prices a full store from their
  hunger). **In a dearth merchants bring a village up to half its need of
  grain a month** (other goods, and grain out of villages, a fifth).
- **A city.** With several towns, the one on the river is half as big again
  as its countryside would make it.
- **Wool.** On a map with a border town, herds are shorn each June and the
  wool sold beyond the region (as English wool went to Flanders and
  Italy), a year's wool from an animal fetching 3 rations' worth at the
  outside grain price, less the carting to the border. A wool slump (the
  markets abroad closed for a year: wool fetches 40%) is a what-if lever.
- **Specialisation by terrain.** Hill villages hold 0.6 of the plain's
  farmland for their people and winter about twice its animals per person
  (and start stocked); river valleys hold 15% more farmland; each
  village's fields count as usual for it (no tired soil, no land to spare).

Over ten years in a region of 100 villages (a year, per person):

| | Grain sent to town (rations) | Wool sold (coins) | Grain price |
|---|---|---|---|
| River valley | 1.10 | 0.60 | 1.34 |
| Plain | 0.98 | 0.36 | 1.30 |
| Woods | 0.92 | 0.37 | 1.32 |
| Hills | 0.66 | 0.91 | 1.36 |

The valleys are the region's granary, the hills its wool country. Wool's
coins (a third to nine-tenths of a coin a head a year) also offset the
coins the state's tax takes out: over 40 years no run of a 25-village
region now deflates below a village grain price of 0.9 (step 3: 0.5), and
the towns of a 50-village region keep 12-13% of its people.

**Does trade between towns share a local dearth?** A drought over the west
of the 100-village region (31 places, 12,041 people, the city among them),
40 paired runs over three years:

| | Extra deaths per 1,000: struck | elsewhere | Struck villages' worst month | Their grain price, months 4-16 (peak) |
|---|---|---|---|---|
| Towns trade with each other | 12.6 | 0.9 | 92% -> 87% | 2.06 (2.42) |
| They don't | 12.2 | 0.2 | 92% -> 85% | 2.16 (2.62) |

Only a little. Trade takes the top off the struck villages' price and their
worst month, and carries a share of the dearth east, but it saves no lives
that the runs can show: grain from the east crosses three legs (village to
town, town to town, town to village), each with its own carting, so the
west's price must reach about twice the east's before any comes, and most
grain stays with the families who grew it. Towns now trade about 800
rations a month in ordinary times, evening out their prices. A wool slump
costs the region a fifth of its wool coins over three years and no lives.
What would save lives in a local dearth is the subject of step 7: a public
granary, relief, a ban on carrying grain out.

Speed is unchanged: a month of 1,150,000 people (1,000 villages, 40 towns)
takes 2.1 s.

### 5. Regional migration (built, in Rust; off by default)

The first Phase 3 step built in the Rust engine only. Distance and towns
as destinations came with the map (step 2, and Rust milestone 4). This
step adds the other two: **harvest hands** and **famine refugees**. Both
are switched off by default, like minds, so the ported model stays in
parity with Python. Their settings are `HarvestHandsConfig` and
`RefugeesConfig` in Python's config, which Python ignores. On the command
line: `--harvest-hands`, `--refugees`, and `econ-sim compare
harvest-hands|refugees` to run each seed without and with them. With
both off, every output is byte for byte what it was.

- **Harvest hands.** In a village everyone helps at harvest; in a town
  nobody did.
  - Now, in the harvest months, a town's families give half the help they
    would give in a village (`town_share`): craftsmen part of their days,
    the young and old their gleaning. They give it in the fields of the
    villages that trade at that town, shared by the villages' land, e
    times fewer hands each 10 km farther (`reach_km`).
  - They are paid as any family is, by their share of the field work (a
    claim on the village's harvest beside its families' and its lord's),
    and carry the grain home.
  - Their trades lose the days they are away, and the harvest outlook
    counts on them, so prices feel them before the harvest.
- **Famine refugees.** Families fleeing a famine who find no better
  village used to go to their market town as often as any leaver (half
  of them) and beyond the region otherwise.
  - Now four in five go to the town (`to_town`), where people crowd in.
  - A town's death rate rises by twice the share of its people who came as
    refugees over the last six months (`fevers`, `memory_months`): famine
    fever.

**What they change** (the region with a city and 3 towns, Python's map,
60 paired runs of three years):

| Harvest hands | Without | With | t |
|---|---|---|---|
| Harvest help over three years | 9,191 | 11,279 | 84 |
| Food produced | 458,359 | 464,609 | 50 |
| Average grain price | 1.26 | 1.23 | −21 |
| Poorest fifth, worst month | 86.2% | 89.3% | 11 |
| Deaths | 1,787 | 1,766 | −4.4 |
| People in towns at the end | 1,522 | 1,574 | 11 |
| Towns' worst month | 80.9% | 84.0% | 8.0 |

| Famine refugees (the drought's effect) | Without | With | t |
|---|---|---|---|
| One drought (month 4): extra deaths | +554 | +567 | 2.7 |
| ... of them in towns | +231 | +241 | 3.3 |
| Two droughts (months 4 and 16): extra deaths | +1,287 | +1,338 | 7.4 |
| ... of them in towns | +368 | +410 | 9.1 |
| ... people in the region at the end | −2,313 | −2,277 | 5.0 |

- Harvest hands feed the towns and the poor a little better in ordinary
  years. They don't soften a drought: its deaths are the same (544
  against 554, t −1.3), and its price spike a little higher (+1.57
  against +1.52).
- Refugees change nothing in ordinary years. In a famine they turn
  deaths beyond the region into deaths in its towns, more of them:
  people who would have left die of fevers in town, and the region keeps
  more of the rest.
- **Forty years with both on** (two regions, 8 seeds each), against
  without: nothing drifts. The regions keep about 2% more people and
  their towns about 10%, grain is a little cheaper, deaths are about the
  same, and harvest help is 25-30% higher throughout.
- **Checks:** with both off, every output is unchanged. Tests check that
  hands go to their town's villages, more to the near ones, and only at
  harvest, and that they bring grain home. Refugees go to town as set,
  and towns crowded with them bury more. The invariants hold every month
  with both on, money conserved, through two droughts on two maps.
- **Speed:** harvest hands cost 4%; refugees nothing measurable.
- **Not yet:** settlers clearing new land; villages with spare hands
  sending them to the plain (only towns send hands); refugees' charity
  and begging in town; where refugees go beyond their own market town.

### What-ifs Phase 3 should answer

- A drought over the eastern half of a province: where grain flows, which
  villages starve, whether an export ban or a public granary saves lives.
- Plague landing at a port in spring: how fast it reaches each village,
  how many die, what happens to wages and rents afterwards.
- A tax quota fixed in coin in a bad year against one that falls with the
  harvest; a debasement; a war.
- A new road or bridge; a town's growth; a lord who enforces his mill.

### Checks to add

- **Invariants by place:** land, debts, coins and grain balance in every
  place and in transit (carts on the road).
- **Region sanity settings:** many sizes and shapes of region, a region with
  no town, a region cut off, every place starting in famine.
- **Stress scenarios:** a century of a region; spatial droughts; travelling
  plague; war; policies switched on and off; the sample against the full
  population.
- **Plausibility:** the vital rates and shares above, now per place and
  for towns (urban deaths above births, town share of the population),
  price gaps along roads against distance.

### Decisions to make early

- **Reference time and place: England c. 1300 (decided).** It has the best
  data (manorial accounts, prices and wages, the Hundred Rolls, the poll
  taxes) and two natural tests, the Great Famine of 1315-17 and the Black
  Death of 1348-49. Song China, Roman Egypt or Old Babylonian Mesopotamia
  remain alternatives for later.
- **10 million: sample or cohorts.** The plan tries a weighted sample
  first.
- **How open the region is.** A border or port with an outside price, or
  a closed country (a closed one drains its coin through taxes, as the
  village without a town showed).

## Rust engine

The engine is being moved to Rust (`rust/`), so that it runs about ten
times faster and so that households can later have minds of their own
(the hand-off and the reasons: [docs/RUST_HANDOFF.md](docs/RUST_HANDOFF.md)).
The Python model stays the reference the Rust engine is checked against.
Exact agreement number for number is not the goal (numpy's draws can't be
reproduced cheaply); statistical agreement is, plus exact agreement on the
deterministic functions and on the invariants.

### 1. Scaffolding (built)

- **Layout.** A Cargo workspace in `rust/`: `econ-core` (the library: one
  module per Python module, with the same names, so the two can be read
  side by side) and `econ-cli` (the command line). The first pass ported
  every module at once (about 6,000 lines of Rust against 7,300 of
  Python); the milestones after this one are about checking that port.
- **Python stays the one source of numbers.** `scripts/export_config.py`
  writes `dataclasses.asdict(config)` to `rust/configs/`: the default
  village (`village.json`, also built into the engine), the regions the
  checks use (`regions/`), and every setting of the sanity check and the
  stress test with its whole config (`sanity.json`, `stress.json`), so the
  Rust checks run exactly what the Python ones run. The Rust config is a
  serde mirror with `deny_unknown_fields`: a parameter added in Python and
  not in Rust fails loudly, and so does one missing.
  `tests/test_rust_export.py` checks that the checked-in files match a
  fresh export. The parity checks read their regions from these files,
  so both engines run the very same map (`econ-sim --region` lays out its
  own, milestone 5).
- **Randomness.** One stream per rule, with Python's stream names, seeded
  from (seed, crc32(name)): xoshiro256++ through SplitMix64, with
  `rand_distr` for binomial, normal and Poisson draws (a binomial of one
  person is a plain roll). The draws differ from numpy's; their
  distributions don't.
- **Golden fixtures.** `scripts/export_fixtures.py` runs five settings for
  some months (a village at harvest; a village in a famine after two
  droughts, deep in debt; a hamlet of 20; a small region with three towns
  and a city, in a shearing month and later with a drought over part of
  it), then calls every deterministic function on that state the way the
  month calls it, and saves the arguments, what it returned and what it
  changed (`rust/fixtures/`, 9 MB). Plus the map built from every exported
  region (carriage, market towns, the routes between towns and their share
  by water, the cost to the border) and the normal distribution function
  the weather uses. **All 850 cases of 109 functions match Python to a
  relative 1e-9**, and a one-character change to a rule makes them fail.
  Like the configs, the fixtures are checked against a fresh export.
- **Choices.** Numbers are `f64` as in Python; indices `u32`; a row's
  `count` is kept (step 12's weighted sample needs it). Divisions are
  guarded explicitly where Python uses `np.divide(..., where=...)`.
  Results do not depend on threads (each run is one thread; runs go in
  parallel). `cargo fmt` at 120 columns as the Python; `cargo clippy -- -D
  warnings` with index loops allowed (the rules read parallel arrays by
  place or family, as Python does).
- **A Python bug found while porting.** In a shearing month on a map with
  towns, `Simulation.step` names the wool's price per animal `worth`, the
  name it gave the animals' worth, so the foreclosures and the credit
  limit that come after value animals at their wool (about 2-3 coins)
  instead of six months' wage (6 coins or more) that month. The Rust port
  does the same for now, so that the two engines can be compared; it is
  for the user to decide whether to fix it in both (the fix changes
  Python's region results).

### 2. The state and setup (built)

- **The state** is a struct of arrays as in Python: people (`count`,
  `age_months`, `female`, `health`, `skill`, `location`, `household`,
  `job`, `married`, `couple`; 40 bytes a person), families (`location`,
  `money`, `land`, `grain`, `animals`, `debt`, `lent`, `kin`), per-place
  vectors and places x products tables (`Grid`). The farms' grain is the
  food column of the stock, as in Python.
- **`create_world`** is ported step by step (people from the age pyramid,
  families, kin, jobs, land and herds, prices and wages, savings and
  stores, councils, woods, the towns' dealers), drawing from the same
  named streams.
- **Parity of the starting state** (`scripts/parity.py setup`): 38
  measures of each starting state (ages, sexes, households and their
  sizes, marriage and couples, kin, land and its spread, animals, coins,
  grain, wage, prices, woods, treasury and reserve, dealers' grain,
  business cash, officials, healers, the share of each trade), compared
  over many seeds. **All agree** (largest |t|: 1.5 in the default village,
  200 seeds; 1.4 in a village of 100, 300 seeds; 2.3 in the region with a
  city and three towns, 60 seeds). For instance, default village, Python
  against Rust: household size 4.42 / 4.39, adults married 93.3% / 93.4%,
  landless families 30.2% / 30.3%, land Gini 0.619 / 0.617, grain in
  store 4,191 / 4,194. Measures that don't vary from seed to seed (the
  animals, the woods, the starting prices) agree to rounding.
- **Tests ported**: the families at the start and at weddings
  (`tests/households.rs`, 16 tests from `test_households.py`), whole runs
  (`tests/simulation.rs`: the same seed gives the same history, every
  ration and every person accounted for month by month, a century
  survived, a grouped population of rows of 100 keeps its totals, an
  empty village runs on quietly) and the invariants every month in six
  settings, with the checks catching broken states. One Python test is
  pinned to a lucky seed (a village of 100 recovers from a drought, seed
  64); a hamlet of 100 can have a ruinous run of years in either engine,
  so the Rust test asks that most runs recover (Python: 82% of 200 runs
  eat above 80% of their need in every month of their fifth year; Rust:
  87%).

### 3. One village's month (built)

- **The month** (`simulation.rs`) follows `Simulation.step` step by step,
  in the same order, with the same streams, the map's branches kept as in
  Python. The places where Python changes a column of a table in place
  (the farms' grain is a view of the stock) are written back explicitly.
- **Invariants every month** (`tests/simulation.rs`): land conserved,
  debts and claims balance, nothing negative or not-a-number, couples,
  households and kin consistent, and coins conserved, in six settings
  (default, five villages, no council, one disaster after another, heirs
  keep the land, a hamlet); every ration and every person accounted for
  month by month; the same seed gives the same history, and paired runs
  are identical until the event's month. 31 more tests port Python's
  behaviour over whole runs (`tests/scenarios.rs`, `tests/behaviour.rs`:
  a drought raises the price and hits the poorest hardest, a council's
  relief softens it, healers blunt an epidemic, bad years bring debt and
  land sales, a jubilee wipes the slate, a small village with a harsh lord
  can empty out and a big one doesn't, a debasement raises prices in coins,
  results are the same on one thread or four, and so on).
- **Statistical parity** (`scripts/parity.py village`): 22 to 30 measures
  per run (population at the end, births, deaths, leavers and newcomers,
  weddings, grain price, wage, ration, the poorest fifth's and the
  landless ration, underfed share, health, treasury, reserve, food in
  store, debt, animals, land sold, coins, the worst month, the price peak,
  grain sent to town; for paired settings the event's effect), plus the
  monthly means of 12 series month by month. **Every measure agrees in
  every setting** (Python against Rust; |t| is the largest over the
  setting's measures; "monthly" counts month-measures beyond 3 standard
  errors, about 0.3% by chance, more in runs of neighbouring months):

| Setting (runs) | Largest \|t\| | Monthly | Population at the end | Deaths | Grain price | Extra deaths |
|---|---|---|---|---|---|---|
| Default village (100) | 2.0 | 1 of 427 | 948 / 974 | 139 / 128 | 1.22 / 1.19 | |
| Drought in April, paired (100) | 2.0 | 1 of 427 | | | | 29.0 / 37.5 |
| No council (100) | 1.8 | 1 of 428 | 937 / 962 | 152 / 139 | 1.16 / 1.13 | |
| No lord (100) | 2.5 | 0 of 426 | 1,000 / 1,011 | 131 / 128 | 1.12 / 1.09 | |
| No town (100) | 2.0 | 2 of 426 | 969 / 985 | 135 / 127 | 1.10 / 1.07 | |
| No migration (100) | 1.8 | 0 of 391 | 981 / 995 | 143 / 132 | 1.23 / 1.19 | |
| Village of 100 (100) | 2.2 | 0 of 428 | 91.7 / 95.4 | 16.0 / 14.6 | 1.24 / 1.18 | |
| 40 years (40) | 2.8 | 21 of 5,754 | 877 / 909 | 1,618 / 1,572 | 1.02 / 1.00 | |
| No random events, 5 years (100) | 2.3 | 6 of 710 | 1,015 / 1,018 | 187 / 186 | 1.04 / 1.04 | |
| Drought alone, no random events, paired (100) | 1.7 | 0 of 422 | 1,007 / 1,010 | 112 / 111 | 1.04 / 1.04 | -1.8 / -1.0 |

- **Reading these tables: the settings share seeds** (42 to 141), so a
  seed that brings Python an early plague brings it in every setting:
  Python's runs end a little smaller in all of the first eight settings,
  which looks systematic but isn't. With 1,000 fresh seeds (10,000 on) the
  default village agrees on every measure with |t| at most 1.2 (deaths
  131.4 / 133.1, leavers 31.7 / 32.4, population at the end 963 / 960),
  and event starts counted over 16,000 in 200 villages for ten years agree
  kind by kind (|z| at most 1.5). Without random events, where runs differ
  far less, the month agrees as closely: 300 runs over five years, the
  largest |t| over the hundred columns of the record is 2.4.
- **Two artefacts found on the way**: a measure that doesn't vary between
  runs (the first month's grain price, the herds before any event) shows
  enormous t from rounding alone, so means that agree to 1e-9 count as
  equal, and the `records` output carries every digit (Python's CSV
  rounds to 3 decimals).
- **Speed so far**: a 36-month run of the default village takes 20 ms
  (Python: 225 ms).

### 4. The map (built)

- **What is ported**: the map read from the exported region (carriage and
  market towns by Dijkstra, routes between towns with their share by
  water, the cost to the border; checked against Python on every exported
  region, to 1e-9), the weather field (256 random Fourier waves, scale
  `weather_km`), events by reach (village, weather, region) and
  `MAP_ONLY_EFFECTS`, scheduled events `near` a point, market towns (their
  dealers, the delivered price and the store mark-up), consignment carts,
  trade between towns, the border, lords selling grain and spending in
  town, wool in June, terrain, and migration on a map (distance, towns as
  destinations, any town family hosts). The deterministic parts are all in
  the golden fixtures (two of the five states are a region with towns and
  a city, in June and later).
- **Parity** (`scripts/parity.py region`): the 24-28 measures per run of
  the village settings plus, per group of places (villages, towns, each
  terrain, and where a drought struck against elsewhere), deaths per
  1,000, people at the end, the worst month, the grain price, leavers per
  1,000, grain sent to town and wool coins per head a year, and the
  event's extra deaths per 1,000: 66 to 95 measures a setting.

| Setting (runs) | Measures | Largest \|t\| | Monthly | Deaths per 1,000: villages | towns | Grain sent per head a year | Wool coins per head a year |
|---|---|---|---|---|---|---|---|
| Region of 20 villages (60) | 66 | 3.0 | 1 of 429 | 140 / 136 | 171 / 161 | 0.96 / 1.04 | 0.477 / 0.476 |
| Region of 20, 10 years (30) | 66 | 2.7 | 2 of 1,437 | 458 / 456 | 556 / 565 | 1.13 / 1.23 | 0.512 / 0.525 |
| A city and 3 towns (40) | 67 | 2.1 | 2 of 429 | 139 / 137 | 208 / 195 | 1.06 / 1.14 | 0.452 / 0.448 |
| 100 villages, drought over the west (30) | 95 | 2.1 | 3 of 429 | 141 / 136 | 198 / 188 | 1.03 / 1.11 | 0.419 / 0.421 |
| Region of 20, no random events (100) | 66 | 3.0 | 1 of 429 | 117 / 115 | 133 / 134 | 1.05 / 1.05 | 0.494 / 0.496 |
| A city and 3 towns, no random events (40) | 67 | 2.6 | 0 of 429 | 116 / 117 | 148 / 149 | 1.17 / 1.16 | 0.468 / 0.462 |
| 100 villages, drought over the west alone (100) | 95 | 2.5 | 1 of 429 | 116 / 116 | 136 / 136 | 1.14 / 1.14 | 0.438 / 0.440 |

- **One measure of 516 reaches |t| = 3.0** (leavers from the forest
  villages of the 20-village region, 32 / 20 per 1,000), about what chance
  gives for so many; it doesn't recur on the other maps.
- **On a map the weather is nearly one draw for the whole region** (it
  changes over about 250 km; these regions are 15-30 km across), so a
  handful of region-wide droughts and cold years make up much of the
  spread between runs, and the settings share their seeds and with them
  their weather. With random events, Rust's villages sent about 8% more
  grain to town in all four settings, its towns kept a few more people,
  fewer people left; without random events these agree to the percent (the
  three quiet settings). Counting the events themselves: over 40,000
  Aprils of the 20-village region Rust starts a drought in 10.7% (Python:
  10.75% over 4,000), good weather in 15.4% (14.5%) and cold years in
  0.41% (as the chance says); event rolls do not depend on the state, in
  either engine (the same seeds give the same events in a region of ten
  people a place as in the full one). The gaps with random events are the
  luck of a few region-wide disasters, not the map's workings.
- **The drought over the west alone**, where runs differ least, agrees on
  every measure to the percent: struck places 3.1 / 4.2 extra deaths per
  1,000, the grain price 1.180 / 1.180, the struck villages' price peak
  1.517 / 1.517, grain between towns 27,770 / 27,970 rations, wool coins
  46,990 / 46,940. (With 30 runs its population sat 3 standard errors high
  for nine months running, by 0.1%; with 100 runs it doesn't.)

### 5. The runner and CLI (built)

- **The command line** (`econ-sim`, in `rust/econ-cli`) takes Python's
  options (`python -m econ_sim`) under the same names, prints the same
  report (the header, the months or the paired comparison, the effect with
  its 80% range, places by kind, terrain, carting cost and where the forced
  events struck, the outlook, the events) and writes the same files
  (`run1.csv`, `run1_with_event.csv`, `summary.csv`, `log.txt`, and
  `places.csv` on a map), with Python's columns and the csv module's CRLF
  lines. `--config FILE` runs any exported config; `econ-sim config`
  prints the config the options describe, to keep and run again.
  Python's `tests/test_cli.py` is ported (`econ-cli/tests/cli.rs`, 11
  tests). `--plot` is not ported (the chart is Python's matplotlib).
- **Paired what-ifs on threads.** Each seed's two arms run on rayon's
  threads. Every rule draws from its own named stream, seeded from the
  run's seed, so the results don't depend on the thread count: a test
  runs the same seeds on one thread and on four and compares every record
  and the log.
- **Regions laid out in Rust** (`--region N`, `--towns`, `--map-seed`;
  `region.rs`). Python's `geography.region`, step for step, with its
  default settings exported (`region_settings.json`). The draws are Rust's
  own, so a map seed gives the same kind of region, not the same map. I
  checked the layouts over 500 map seeds at 20, 60, 100 and 300 villages,
  on 17 measures each: people in villages and towns, the largest town and
  village, villages by terrain, land per person, roads and their length,
  river legs, the width, the distance to the nearest town. The largest
  \|t\| of the 68 is 2.2. For Python's very map, export it
  (`scripts/export_config.py --region N`) and pass `--config`, as the
  parity checks do.
- **The sanity check** (`econ-sim sanity [--full]`) runs the settings of
  `scripts/sanity_check.py` (exported whole to `sanity.json`) and flags
  what Python's flags. `--full`: 3,010 runs, every setting passes in both
  engines, in 33 s on 4 cores in Rust and 13 min in Python (Python's time
  is inflated: it shared the cores with another check for part of it).
- **The stress test** (`econ-sim stress`, as `scripts/stress_test.py`):
  67 scenarios × 6 seeds × 40 years. 0 of 67 drift in either engine, and
  each flags 9 expected outcomes in its extreme scenarios. Rust takes 41 s
  on 4 cores, Python 8 min 13 s.
  - The two tables differ by more than their own spread suggests: Rust's
    last five years show fewer deaths (45 against 52 per 1,000 averaged
    over the scenarios) and cheaper grain.
  - The six seeds are the same in every scenario, so the tables share
    their luck. Python's baseline seeds, for instance, happen to have bad
    years 37 to 40 (47 to 64 deaths per 1,000, against about 40). Over all 40 years the gaps shrink (deaths 44.1 /
    45.3 per 1,000).
  - Seed by seed (`econ-sim stress --each-seed`), the baseline over 160
    seeds agrees on all 45 yearly measures, both over the 40 years and in
    the last five; the largest \|t\| is 1.5. Money inequality, which at
    40 seeds read 0.02 lower in Rust (\|t\| 1.8), is 0.754 / 0.753.
- **Speed of a what-if**, on this machine (4 cores, 2.8 GHz Xeon):

| What-if | Rust, 1 thread | Rust, 4 | Python, 1 worker | Python, 4 |
|---|---|---|---|---|
| Default village, drought@4, 100 pairs of 36 months | 4.1 s | 1.3 s | 70 s | 24 s |
| Region of 20 villages (Python's map), drought@4, 20 pairs | 4.8 s | 1.3 s | 29 s | 9.0 s |

  A village runs 17 times faster than in Python; the region runs only 6
  times faster, because numpy's whole-array steps pay off on more
  people. Milestone 6 is about that.
  - One bottleneck was in the report: looking up a measure in a month's
    record built the whole 109-field row each time. That took 30% of a
    run; the fix leaves every output byte for byte the same.

### 6. Speed (built)

- **The benchmark** (`econ-sim bench [--quick | --country]`) ports
  `scripts/benchmark.py`: regions of villages of 1,000 without a map, from
  June. It times set-up and a year of months on one thread at each size,
  then two and four runs at once, as paired what-ifs run them. Runs side
  by side share the memory bus, so the targets for paired runs are
  projected from those timings, not from one run alone.

On this machine (4 cores of a 2.8 GHz Xeon, 33 MB of cache, 15 GB), a
year of months at each size:

| People | Python, set-up | Python, a month | Rust, set-up | Rust, a month | Rust, two at once | Rust, peak memory |
|---|---|---|---|---|---|---|
| 1,000 | 0.0 s | 0.008 s | 0.0 s | 0.0004 s | | 5 MB |
| 10,000 | 0.0 s | 0.016 s | 0.0 s | 0.0034 s | | 7 MB |
| 100,000 | 0.1 s | 0.119 s | 0.03 s | 0.037 s | 0.045 s | 32 MB |
| 1,000,000 | 1.4 s | 1.37 s | 0.40 s | 0.41 s | 0.45 s | 277 MB |
| 10,000,000 | 85 s | 28 s (3 months) | 7.7 s | 5.2 s | 6.4 s | 2,336 MB |

| Target (runs of 36 months, 4 cores) | Rust | Python |
|---|---|---|
| Region: 100 paired runs of 100,000 people under 10 min | 1.6 min | 3.6 min |
| Province: a month of 1,000,000 people on one core under 0.2 s | **0.41 s (missed)** | 1.37 s |
| Province: 1 paired run of 1,000,000 under 1 min | 0.3 min | 0.8 min |
| Province: 20 paired runs of 1,000,000 under 20 min | 2.9 min | 8.5 min |
| Country: 1 paired run of 10,000,000 under 5 min | 4.0 min | about 18 min |

- **One target is missed: a month of a million people on one core** takes
  0.41 s against 0.2 s. That is 3.3 times Python, not the ten times hoped
  for; it took 0.59 s at milestone 5. (A village is 20 times Python, and
  ten million people 5 times.) Every target on paired runs is met,
  including the country: a paired three-year run of ten million people
  takes 4.0 min on two cores, against 5 (Python: about 18).
- **Why not faster: memory.** A million people take 40 MB of columns and
  their families 14 MB, more than the 33 MB cache. So every pass over
  them streams from memory, which one core reads at 7 GB/s here (18 GB/s
  from the cache). The month makes about fifty such passes over people
  and families, because each rule is ported on its own, in Python's
  order, as numpy needs. Passes that test things which look random from
  row to row (sex, marriage, age) also pay for mispredicted branches.
  Reaching 0.2 s would need one of these:
  - merge the rules' passes (deaths, births, ageing and the search for
    brides and grooms in one loop over people, say), which gives up
    reading the engine rule by rule against Python;
  - narrower columns (health and skill as 32-bit floats: 32 bytes a
    person instead of 40);
  - a month split across cores by village.
  The hand-off asks to keep the code readable, so I stopped here.
- **What made it faster** (profiled with callgrind and with timers on each
  step of the month at a million people):
  - Grouped sums keep the running total in a register while a group's
    rows last. A family's members and a place's families come together,
    so an addition no longer waits for the last one to be stored.
  - Counting workers by trade reads the rows directly, instead of
    building the whole workforce three times a month.
  - Mortality by age is a table lookup, not a search. Each age band's
    birth chance is worked out once, not a `powf` per woman a month.
  - The poorest fifth is sorted on precomputed coins a head, not two
    divisions per comparison.
  - Emptied rows are dropped in block copies.
  - The family food plan runs its two 12-month sums side by side.
  - Kin help skips the links where nothing can move.
  - Weddings and births test who may marry or conceive without branching.
  - The whole engine is optimised as one unit (fat LTO, one codegen
    unit): about a tenth.
  - Each of these changes leaves every output the same to the last bit.
    I checked that against the milestone-5 binary on five settings
    (village what-ifs, ten years, a region with a drought, a city, a
    hamlet).
- **Three changes keep only the distribution of results**, so the parity
  checks ran again:
  - **Rows are sorted by place and family**, at set-up and once a year.
    Rows had come out of set-up in no family order: 46% of neighbouring
    rows belonged to unrelated families. Row order carries no meaning;
    it only decides which person meets which random draw.
  - **Only young single people roll to leave**, not every row.
  - **Hiring a council's staff picks the few it needs at random** instead
    of shuffling every candidate in the village.

  Parity after these changes:
  - Set-up: all 38 measures agree on each of the three settings (largest
    \|t\| 2.3).
  - Village: all ten settings agree (largest \|t\| 2.4; monthly means
    beyond 3 standard errors at 0 to 0.2%).
  - Region: all seven settings agree, 522 measures (largest \|t\| 2.9).
  - Sanity `--full`: the century setting failed on 2 runs of 60 where the
    population rose by half in 3 years and 1 where a price moved twentyfold.
    These flags are rare in both engines: over 600 century runs the
    milestone-5 binary shows them in 4 and 8 runs, this one in 5 and 13,
    and Python, over 400, in 4 and 9. At 1 to 2% a run, 60 seeds show one about
    half the time, in Python as in Rust: the earlier passes were luck. The
    century setting will fail about every other time it is run with new
    seeds, in either engine. Whether to loosen those two checks for a
    century is a question about the sanity check, not about this port.
  - Stress: "drought every other year", whose village falls to a seventh
    of its size, showed land inequality still trending (6 seeds). With 30
    seeds it doesn't. That scenario's last five years at 30 seeds: people
    168 / 188 / 194 (this binary / Python / milestone 5), deaths 74 / 66 /
    56 per 1,000, ration 0.90 / 0.92 / 0.94. The noise of a hamlet's
    worth of survivors.
- **Ten million people, and this machine's memory.** In the first month
  of a run at ten million, the system spent 10 s clearing pages
  (520,000 faults at 19 µs each). The virtual machine's memory is backed
  by its host on first touch. Later months fault a few thousand times.
  - glibc gives freed blocks over 32 MB back to the system, so arrays of
    a value per person (80 MB at that size) are faulted in afresh each
    month: about 300,000 faults a month.
  - An allocator that keeps freed large blocks made steady months 14%
    faster at ten million (4.4 s against 5.1 to 5.4 s). But it held 1.5
    GB more per run, and on ordinary hardware those faults cost about
    75 ms a month. Not adopted. mimalloc gained nothing.

### 7. Households with minds (built; off by default)

- **A mind is per family** (not per person):
  - Traits drawn at set-up: caution, thrift, nerve, learning, attachment
    to its place, patience. Each multiplies a decision of the rules and
    is drawn as exp(normal(0, 0.3)), so the typical family decides as the
    rules do. A family founded at a wedding takes its parent family's
    traits, each a little changed; a family that moves keeps its mind.
  - A memory: its hunger and its losses on loans, fading over a year,
    and the grain price it last saw.
  - An expectation: the monthly change in the grain price, learned from
    the changes it sees.
  - Settings: `MindsConfig`, in Python's config (Python ignores it) like
    every other number; `minds.rs` in the engine.
- **What a mind decides:**
  - How much grain to hold back: its usual margin times its caution times
    (expected rise over its horizon) ** speculation. It hoards when it
    expects a dearth and sells when it expects plenty.
  - How many months of coins to keep: times its thrift, and more after
    hunger.
  - How much of its spare coins to lend: over its caution, and less after
    losses.
  - Its chance of leaving: over its attachment, times its remembered
    hunger over its nerve. It flees a famine below a share of its need
    that depends on its nerve.
  - Still by the rules: buying and selling animals and land, borrowing
    when short, and where people go.
- **One interface.** Both kinds decide through `Deciding`: `Rules` (every
  family alike, the config's numbers, the default) and `Minds`; the
  families give theirs with `households.decide()`. `--minds` switches a
  run; `econ-sim minds` runs each seed four ways (rules and minds, without
  and with the forced events) and compares them seed by seed.
- **Checks.**
  - With minds off, every output is byte for byte milestone 6's (five
    settings).
  - Minds with no spread and no responses give the rules' records and
    log, run for run (a test, on a village and a region, both with a
    drought).
  - The invariants hold every month with minds, including one mind for
    each family; money is conserved.
- **What minds change** (paired runs, the same seeds: the drought's
  effect, with it less without it):

| Village, drought in month 4, 200 pairs | Rules | Minds | t |
|---|---|---|---|
| Extra deaths | +35.9 | +31.0 | −5.1 |
| Highest grain price | +1.13 | +1.03 | −9.8 |
| Grain sold in the 6 months from the drought | +337 | +229 | −36.8 |
| Coins lent | +977 | +871 | −8.4 |
| People who left | +51 | +49 | −1.6 |

| Region of 20 villages, drought in month 4, 100 pairs | Rules | Minds | t |
|---|---|---|---|
| Extra deaths | +174 | +160 | −3.5 |
| People who left | +205 | +327 | +10.2 |
| Families who left | +52 | +77 | +9.3 |
| Grain sold in the 6 months from the drought | +297 | −196 | −33.3 |
| Coins lent | +3,444 | +2,885 | −6.9 |
| Highest grain price | +1.33 | +1.32 | −3.7 |

  Without the drought, minds change little in a village. In the region,
  33% more people leave in three years (314 against 198; hunger is
  commoner there, and remembered).
- **Each channel alone** (the village's drought, minds less rules):
  - Hoarding alone: 3.2 fewer deaths (t −4.4), the price peak 0.09 lower,
    104 rations less sold. Twice the speculation: 4.0 fewer deaths, the
    peak 0.14 lower.
  - Fear of losses alone: 33 coins less lent (t −8.9), nothing else; in
    three years almost no debt is written off, so there is little to
    fear.
  - Leaving alone, saving alone, and traits alone: nothing measurable.
- **Did hoarding raise prices in 1315? In this model it can't, and the
  reason is the price, not the minds.**
  - The grain price follows how short the place's whole store looks
    (`supply_cover`, from families' grain, the farms' store and the
    dealers'), not what is offered for sale. Grain a family holds back
    still counts as supply.
  - The families it would have been sold to fall back on the council's
    reserve, which the price doesn't count: in month 6, 112 rations less
    were sold and 114 more were given in relief. Without a council they
    fall back on famine foods (+50 rations in month 6).
  - So holding back makes the place look better stocked. The price peaks
    lower, deaths rise a little in the hungry months (+0.3 in months 6 to
    8, no council) and fall more later (8 fewer over three years), and
    hoarding works as storage.
  - To ask the 1315 question, the price would have to follow what is
    offered for sale (or family stores would count only as offered).
    That changes what every grain price in the model means, so it is the
    user's call.
- **Speed:** minds cost 6% in a village (15.6 ms a run against 14.7) and
  nothing measurable in a region or at a million people.
- **Not the default** at this milestone; the user then made minds the
  default and asked for them to be steadier (section 8).

### 8. Minds by default, 100,000 people, steadier minds (built)

The user's direction: minds are the point, so on by default; work at
100,000 people for now, keeping the decisions as rich as they are; make
the minds steadier; then grow the number of people.

- **On by default.** `MindsConfig.enabled` is true (in Python's config,
  which still ignores it). `--minds` stays and changes nothing now; turn
  minds off in a config to run the rules. The parity checks compare
  Python with the rules (`scripts/parity.py` switches minds off for the
  Rust runs). With minds off, every output is still byte for byte
  milestone 6's, so parity holds as measured there. The sanity check and
  the stress test now run with minds.
- **The standard setting is a region of 100,000 people.** 240 villages and
  10 market towns, 100,570 people, laid out by Python's
  `geography.region` (`rust/configs/regions/region100k.json`). A plain
  `econ-sim` runs it. One village is still the engine's base: used with
  `--population`, `--land` or `--region`, and by the tests.
  - A month takes 0.05 s on one core.
  - A paired three-year drought what-if over 100 seeds takes 2.0 minutes
    on 4 cores.
- **What was unsteady**, at 100,000 people (40 paired seeds, three years):
  - People drained away in ordinary years: 53% more left (5,430 against
    3,538), and the region ended 617 people smaller.
    - A family's remembered hunger pushed it out on top of its place's
      hunger, which the rules already count.
    - Dividing by a trait tilted the average family: the average of 1 / x
      is above 1.
  - Grain sales swung 8% harder from month to month in a drought, as
    hoarding on a price trend switched on and off.
  - Lending fell 16% in a drought.
- **What changed in how minds decide:**
  - **Traits are distances from the typical family,** in standard
    deviations, kept within 2. Each decision multiplies the rules' by a
    factor scaled to average exactly 1 over families. So minds add
    variety, not a lean.
  - **Leaving is shared out, not added.** Hunger beyond a family's
    neighbours' and a weak attachment make it likelier to be one of a
    place's leavers. Each family's factor is divided by its place's
    average, so as many leave as by the rules: the place's conditions
    decide how many go, the minds decide which families. In a famine,
    nerve scales a family's chance of fleeing, not the hunger it flees at.
    Thresholds spread around the rules' had let more families fall under
    them.
  - **Expected prices are anchored.** The trend a family has seen is
    carried forward over its horizon, then pulled back toward the price
    it thinks normal (it follows what the family pays over two years) by
    a quarter of the gap, never beyond ±25%.
  - **Habits:** how much grain a family holds back and how much it lends
    move 30% of the way to what it wants each month.
  - **Fear of losses can halve lending at most**, and saving after hunger
    is gentler (weight 1, not 4).
- **Calibrated at 100,000 people.**
  - A sweep of the pull toward normal (0.5, 0.25, 0.1) and of speculation
    (1, 2) chose a pull of 0.25 and speculation 1. That keeps some
    hoarding in a dearth with swings within 2% of the rules'. A pull of
    0.5 all but removes hoarding; speculation 2 raises the price peak
    (t 4.5).
  - Results, 40 paired seeds, three years:

| | Rules | Old minds | Steady minds |
|---|---|---|---|
| Ordinary years: people who left | 3,538 | 5,430 (t 22) | 3,545 (t 0.3) |
| ... people at the end | 97,934 | 97,317 (t −16) | 97,916 (t −0.8) |
| ... grain price swing, month to month | 3.1% | 3.2% (t 4.0) | 3.1% (t −0.3) |
| ... coins lent | 73,314 | 73,246 | 74,247 (t 5.1) |
| Drought: extra people who left | +6,246 | +7,906 (t 9.6) | +6,362 (t 3.4) |
| ... extra grain sold in the 6 months from it | +9,551 | +2,241 (t −67) | +9,004 (t −15) |
| ... grain sold swing, month to month | 9.1% | 9.8% (t 15) | 9.1% (t 1.5) |
| ... extra coins lent | +64,811 | +54,174 (t −6.0) | +62,556 (t −4.4) |
| ... extra deaths | +4,799 | +4,613 (t −4.3) | +4,818 (t 0.8) |

  In ordinary years the steady minds match the rules on every measure
  within chance, except that 1% more is lent, which is what the variety
  between families adds up to. In a drought, families hoard a little
  (6% less extra grain sold) and lend 3.5% less.
- **Each family still decides for itself.** Halfway through a drought (in
  month 8), the middle 80% of families hold back 0.82-1.53 times the
  rules' grain, keep 0.71-1.36 times the rules' coins, lend 0.73-1.32
  times the rules' share, and are 0.70-1.35 times as likely as their
  place's average family to leave. The typical family expects grain to
  be 21% dearer within its horizon, and holds back 12% more than the
  rules would. In an ordinary August it expects 4%.
- **Forty years at 100,000 people** (8 seeds): minds track the rules
  within about 1% on population (96,451 against 96,446 in year 40),
  prices, deaths, savings and debt, with no drift.
- **Checks:** 123 tests. The stress test with minds: 0 of 67 drifted. The
  sanity check with minds: every setting passes but the century one (1
  run of 60 with a population surge). Its rate over 600 century runs is
  the rules' (5 with minds, 5 by the rules); Python shows the same.
- **Speed:** minds cost 11% at 100,000 people.

### 9. A million people (built)

The standard setting is now a region of a million people: 2,460 villages
and 98 market towns, 999,226 people (878,732 in villages, 120,494 in
towns), laid out by Python's `geography.region`
(`rust/configs/regions/region1m.json`), with minds. A plain `econ-sim`
runs it; `--size 100k` runs the region of 100,000. `econ-sim bench
--config FILE` times any setting: set-up, a month on one thread, a paired
run, and memory.

- **Two costs grew faster than the population**, and both are fixed
  without changing any output:
  - Choosing a newcomer's host family asked, for every family, whether
    the map has towns, which looks through every place: 230,000 times
    2,460, twice a month.
  - Setting up families allocated, for each of the 2,558 places, a flag
    for every person in the region.
  - Before the fixes: set-up 0.81 s, a month 0.82 s. After: 0.4 s and
    0.48-0.50 s.
- **Minds' trait factors are worked out once per family** (when its
  traits are set) instead of nine exponentials and logarithms a month.
  Minds now cost about 5% at a million people (0.48-0.51 s a month
  against 0.45-0.49 s by the rules), and 50 MB of memory (321 MB in all).
- **The million region costs 10.6 times the 100,000 one** (0.50 s a month
  against 0.047 s), so it now grows with the population. A paired run of
  36 months takes about 20 s on two threads, and a paired what-if over
  20 seeds takes 3.2 minutes on 4 cores.
- **Steady at a million** (12 paired seeds, three years):
  - In ordinary years, minds match the rules on every measure within
    chance. People who left: 39,633 against 39,510 (t 1.1). People at the
    end: 971,324 against 971,230.
  - In a drought, families hoard a little (4% less extra grain sold, t
    −9) and lend 3.4% less (t −2.8). As many leave, and the swings are
    the rules'.
- **Forty years at a million** (2 seeds each): minds track the rules
  within 0.1% on population (993,452 against 993,057 in year 40), people
  in towns, prices, deaths, savings and debt.
  - Both, though, show the towns shrinking from 120,000 to 72,000 by year
    20 and grain falling to half its price by year 30. At 100,000 grain
    ends dearer, not cheaper.
  - This is the model at this size, not the minds. Likely causes: coins
    drain away (the state's tax, and a single town trading beyond the
    region), and towns that can't be fed (below).
- **The map at a million is checked against Python's:** the golden
  fixture now holds this region's map, and Rust builds it to 1e-9.
- **A drought over the whole region** (20 paired seeds) kills 45,551 more
  (4.6%, against 4.8% at 100,000). The towns are hit hardest: their worst
  month falls from 83% of their need to 21%, and 199 more per 1,000 die
  there.
  - The region generator was made for 20 to 300 villages. At a million it
    makes 98 small towns (the largest 2,017 people), no city and one
    town trading beyond the region, so a region-wide dearth can't be
    relieved from outside.
  - A province of a million would have a real city and several outlets.
    Setting those is a question of the layout and of calibration.
- **The report's tables are wider**, for numbers of this size.


### 10. A real city and several outlets (built)

At a million people the region generator made 98 small towns (the largest
2,017 people), no city and one town trading beyond the region. Two new
`RegionSettings` fix that, and leave every smaller region as it was: the
parity regions, the test regions and the 100,000 one lay out to the same
places, roads and numbers.

- **Outlets** (`outlets`; by default one for every 150 km of the region's
  edge). The river town trades beyond the region as before. The others are
  the towns near the edge (within the usual distance between towns), each
  the one farthest from those already chosen, so they spread around it.
  The million region now has 4. Carting grain from a town to the nearest
  outlet falls from 76% of its price to 62% (median), and the worst case
  from 152% to 119%.
- **A city** (`city_share`, 1.5%). The river town is now the region's
  **stronghold** (`VillageConfig.stronghold`), at least 1.5% of the
  region's people. In the million region it has 14,978 people, the next
  town 2,017.
- **What keeps a city.** A city of 30,000 (3%) laid out by itself starved:
  it fell to 4,000 within three years. The grain could have reached it:
  with unlimited coins for its grain dealers it stayed fully fed, drawing
  grain from its villages, from other towns and from abroad. What it
  lacked was coins. Towns live on their markets; a city needs a reason to
  exist: a resource it sells beyond its market (iron, say), or defence.
  The second is built now:
  - The state keeps its **garrison** and officials in the stronghold. It
    pays them `StateConfig.garrison` (75%) of the coins its tax brought
    in the last year, a twelfth each month, shared by the stronghold's
    families. In the first year the pay is reckoned from what the tax
    would bring. The other quarter goes to a court or a war far away, as
    all of it did before.
  - It is in the Rust engine only and on by default. `scripts/parity.py`
    sets it to 0, so parity is checked as before.
  - At a million, a garrison paid half the tax lets the city shrink
    slowly (14,962 to 13,250 people in five years), three-quarters keeps
    it steady (to 15,267, never short of food), and all of it makes it
    grow (to 16,729).
- **Forty years at a million** (one seed): prices no longer fall away.
  Grain is at 1.19 in year 37 against 1.12 in year 1 (before, it fell to
  half its price by year 30). The towns hold 119,000 people in year 37
  (before, they shrank to 72,000). The city holds 11,000 to 15,000 outside
  famines, and the coins the state takes out of the region fall to a
  quarter of its tax.
- **A drought over the whole region still starves the towns** (20 paired
  seeds, three years): their worst month falls from 84% of their need to
  24%, and 187 more per 1,000 die there (before: 83% to 21%, 199). Extra
  outlets don't relieve it: what towns lack in a dearth is coins to pay
  three times the usual price, not ways for the grain to come.
  - The city, with its garrison's pay, fares half as badly: 101 more
    deaths per 1,000, its worst month 86% to 34%.
  - The other towns end with 40,000 people instead of 109,000 (more died
    and 4 times as many left), and their grain peaked at about ten times
    its usual price.
  - Villages: 24 more per 1,000, worst month 96% to 85%.
  - That is a question for the towns' economy in a dearth (their dealers'
    coins, a public granary, relief: step 7), not for the layout.
- **The garrison and the layout are checked by tests:** the pay comes
  from the last year's tax, the state brings it from its purse, coins are
  conserved, the whole tax leaves the region without a garrison, and the
  stronghold keeps more people with it. A big region has one stronghold
  and outlets spread along its edge; a small one keeps one outlet. Both
  generators (Python's and the Rust engine's) are checked.

### 11. Ten million people (built)

A region of ten million laid out by Python's generator, run by the Rust
engine with minds, towns, a city and several outlets. It is 10,030,251
people in 24,600 villages and 984 market towns, with 13 towns trading
beyond the region and a city of 148,246 (the next town has 2,495), 471 km
across. `python scripts/export_config.py --large` writes it in 46 s to
`rust/configs/regions/region10m.json` (7 MB, so not kept in git), and
`econ-sim --size 10m` runs it.

- **A paired three-year run takes 4.7 minutes on two threads** (target
  5), and the two runs need 7.7 GB together. It took 6.0 minutes at first;
  two costs grew faster than the people:
  - **Page faults.** At this size every array of a value per person is 80
    MB. glibc gives a block that big back to the system when it is freed
    and asks for fresh pages for the next, and each thread's heap does so
    whatever the threshold. On this machine a first touch of a page costs
    about 4 µs, so the paired run spent 108 s in the system (20.5 million
    page faults). The command line now keeps big blocks on one shared
    heap. That is 3.6 million faults and 40 s, with the same results to
    the last digit and no cost to many runs at once: 20 runs of a million
    on 4 threads take 3m43s, against 3m54s before. That leaves 5.4
    minutes.
  - **Choosing where movers settle** weighed every place for every mover,
    which grows with the square of the region: 0.85 s of a 5.85 s month
    at ten million, 1.5% of a month at a million. Movers now look no
    farther than 10 times `distance_km` (150 km). Beyond it all the
    places together pull less than a two-thousandth of what the nearer
    ones do, since the pull falls by e for every 15 km. The places near
    a mover are found from a grid of the map.
    - A region narrower than 150 km is weighed whole, as before. Every
      region up to 100,000 people, and so every parity region, gives the
      same results to the last digit.
    - The million region (150 km across) changes only in its corners,
      within chance: its 20-seed drought what-if gives 46,124 extra
      deaths against 46,042, and 186.8 more per 1,000 in the towns
      against 186.5.
    - With this, the paired run takes 4.7 minutes.
- **Minds stay steady at ten million** (`econ-sim minds --size 10m`, two
  seeds, two years). With minds, 9,922,420 people are left at the end
  against 9,921,731 by the rules; 268 more die (of 918,000), 604 more
  leave (of 189,000), and 526 more live in towns (of 1.32 million). Food
  in store in the dearest month differs most (−31%), as it did at a
  million, but it swings from seed to seed (t −1.0). Two seeds are too
  few for the t-values to mean much; nothing drifts.
- **A month on one thread** takes 5.85 s at ten million once the arrays
  have grown (11.7 times the million's 0.5 s); the first month takes 12 s,
  as the arrays reach their working size. Set-up takes 4.9 s.
- **What ten million do** (one paired run, three years):
  - In ordinary years the region holds: 10,030,251 people at the start,
    9,988,690 at the end. The villages lose 1.2%, and the towns other than
    the city gain 7%.
  - **The city of 148,246 can't quite be fed at this size:** it ends at
    132,213 (−11%), with one month at 77% of its need, where the city of
    the million region holds steady. Its pay comes as at a million (the
    garrison's share of the tax grows with the region), but its grain
    comes from much farther. A country of ten million would have several
    cities, not one: a question for the layout, and for calibration.
  - **A drought over the whole region** kills 3.6% more (36 per 1,000).
    The villages lose 10 more per 1,000; the towns 199 more (the poorest
    of them down to 9% of their need in their worst month); the city 228
    more, ending at 51,359. As at a million, towns starve in a dearth for
    lack of coins at three times the usual price.

### 12. Starting points (built)

Runs no longer need to be long to be useful: they can start from many
states and go from there. A **starting point** is a named set of changes
to the settings a run starts from, defined in Python
(`econ_sim/starts.py`, exported to `rust/configs/starts.json`).

- **A change** sets a parameter or scales it, named by its path in the
  config (`lord.demesne`). A path through a list changes the item named
  (`events.plague.chance`, `villages.City.population`), or else every item
  (`villages.population`: every place). Scaling keeps whole numbers whole,
  and a town's empty store empty. A path that names no parameter, or a
  value of the wrong kind, is refused.
- **Four new settings** describe a starting state the config couldn't
  before (Rust only; their defaults are the old start):
  - `environment.initial_soil` and `initial_woods`: worn soil, thinned woods;
  - `livestock.initial_herds`: herds plundered or lost;
  - `credit.initial_debt_months`: landholders in debt to the biggest of
    them, the biggest fifth of each place's landholders holding the
    claims by their land, so debts and claims balance in every place.
- **The command line:** `econ-sim --start NAME` runs from a starting
  point. `--set PATH=VALUE` and `--scale PATH=FACTOR` make changes of your
  own, on top. `econ-sim starts` runs every starting point (or `--only
  a,b`) from the same seeds, side by side, for up to ten years, and with
  `--event`, what the event does from each. It writes `starts.csv`.
- **The fifteen starting points:** standard, after-plague (a third of the
  people gone), crowded (half as many again), lean-barns, full-barns,
  short-of-coin, heavy-lords, free-peasants, unequal, in-debt, war-torn,
  worn-land, open-trade, closed (no grain trade beyond the region) and
  no-garrison.
- **Where each leads** (the region of a million, two seeds, five years):

| Start | People at the end | Deaths / births a year per 1,000 | Grain price | Pay covers | Hungry months | Debt a family |
|---|---|---|---|---|---|---|
| standard | 996,457 (−1.6%) | 45.5 / 43.4 | 0.93 | 1.07 | 0 | 1.58 |
| after-plague | 751,135 (+11.3%) | 45.5 / 45.9 | 0.73 | 1.89 | 0 | 0.61 |
| crowded | 1,310,306 (−13.7%) | 55.5 / 35.5 | 2.11 | 0.72 | 43 | 5.35 |
| lean-barns | 931,204 (−8.0%) | 52.2 / 40.0 | 0.73 | 1.36 | 14 | 2.78 |
| full-barns | 1,045,910 (+3.3%) | 45.5 / 45.5 | 1.11 | 1.01 | 0 | 1.02 |
| short-of-coin | 978,542 (−3.3%) | 46.3 / 42.5 | 0.73 | 1.10 | 2.5 | 1.61 |
| heavy-lords | 974,380 (−3.7%) | 48.0 / 41.9 | 1.20 | 1.02 | 7 | 3.20 |
| free-peasants | 1,049,927 (+3.7%) | 45.3 / 44.5 | 0.78 | 1.38 | 0 | 0.58 |
| in-debt | 986,253 (−2.6%) | 45.8 / 42.8 | 0.79 | 1.08 | 0 | 5.18 |
| war-torn | 817,493 (−5.0%) | 47.8 / 40.3 | 0.91 | 1.16 | 13 | 2.42 |
| worn-land | 848,417 (−16.2%) | 60.9 / 35.1 | 1.86 | 0.83 | 40 | 5.64 |

  (unequal, open-trade, closed and no-garrison end within 1% of standard;
  pay covers: food a month's pay buys, over a worker's share of the need)
  - After a plague the survivors have land to spare and labour is dear:
    pay buys nearly twice the food, grain is cheap, and the region grows
    a tenth in five years, as Europe did after 1348.
  - A crowded region or worn land is Malthusian: grain twice the price,
    pay short of the need, 40 hungry months in 60, and a seventh of the
    people gone by year five (deaths, fewer births, and three times as
    many leaving).
  - Free peasants grow; heavy lords' tenants shrink, and more of them end
    landless (45% against 34%).
  - A debt of a year and a half's wage costs landholders 207 plots to
    foreclosure in the first month (100,000 region) and leaves 41%
    landless after five years.
- **What a drought does from each start** (drought in month 4, two seeds,
  three years): extra deaths per 1,000 people.

| Start | Extra deaths per 1,000 | Worst month (without → with) | Highest grain price |
|---|---|---|---|
| full-barns | 25.0 | 99% → 89% | 1.16 → 2.39 |
| after-plague | 57.8 | 100% → 75% | 1.06 → 3.35 |
| free-peasants | 60.1 | 99% → 80% | 1.15 → 3.34 |
| open-trade | 70.3 | 99% → 76% | 1.32 → 3.39 |
| standard | 74.6 | 99% → 75% | 1.35 → 3.52 |
| closed | 77.8 | 99% → 74% | 1.39 → 3.51 |
| short-of-coin | 117.0 | 95% → 75% | 1.13 → 3.23 |
| in-debt | 127.4 | 98% → 67% | 1.29 → 3.46 |
| heavy-lords | 129.2 | 96% → 68% | 1.93 → 3.62 |
| crowded | 137.9 | 79% → 61% | 3.75 → 4.05 |
| war-torn | 161.7 | 86% → 60% | 2.73 → 3.64 |
| worn-land | 170.7 | 77% → 56% | 4.16 → 4.70 |
| lean-barns | 182.7 | 81% → 58% | 2.97 → 4.00 |

  What is in the barns when the drought comes matters most: full barns
  cut its toll to a third, lean ones raise it two and a half times. Debt,
  heavy lords and scarce coin each make it about 1.7 times as deadly, by
  leaving families without the coins or grain to ride it out. How open
  the region is to trade barely matters (70 against 78 per 1,000).
- **Checked by tests:** every starting point applies to the standard
  regions and the village; invariants hold and coins are conserved every
  month from every one; debts start balanced with claims, held by the
  biggest landholders; herds, soil and woods start as set; a region after
  a plague pays better and goes hungry less than a crowded one; a change
  to a parameter that doesn't exist is refused. Fifteen starting points
  over five years at a million, two seeds each, take 4.6 minutes on 4
  cores.

### 13. A log ranked by importance (built)

The log was a flat list, as Python's: every event as it started and every
village going short and fed again. At a million people that is thousands
of near-identical lines. The **chronicle** (`chronicle.rs`; its settings
are Python's `ChronicleConfig`, Rust only) tells what happened year by
year and month by month, the most important first, with the places under
each entry.

- **What it notes each month:**
  - the events that started, one entry for each kind, with how many
    places and people, and where in the region if they cluster (forced
    events marked as such);
  - famine (a place eating under 80% of its need) as it spreads, eases and
    ends, and places newly short of food (under 97%);
  - deaths far above the usual, in the region or in places: 1.5 times the
    usual, at least 5 more, and more than chance would bring (three
    standard deviations of a count);
  - people leaving at twice the usual rate, grain at 1.4 times its usual
    price, the city going hungry, councils formed, places left empty.
  - "The usual" is a running average of the months without a surge, so a
    long dearth stays a dearth.
- **Four ranks:**
  - 1: what touches a tenth of the region's people or more, deaths beyond
    the usual of 2 per 1,000 in a month, grain grown dear, and every
    forced event;
  - 2: a twentieth or more, a town in famine, the city hungry, a flight;
  - 3: a place or a few;
  - 4: the small change of a month (food short, a council formed).
  - Good news ranks one lower than bad. In a single village, where
    everything touches everyone, an event is of rank 2 and its council
    forming too.
- **Written out** (`log.txt`, for the first run of each arm), each year
  begins with a line of totals and the year in brief: its rank-1 entries,
  or else its three biggest of rank 2, with runs of months of famine,
  deaths or flight in one line. Then come its months, entries from rank
  1 down, and under each the worst places (five, and the rest counted).
  `--log-level 1` to `4` sets how much it tells (default 3). The console
  shows ranks 1 and 2 of a single run. `log.json` holds every entry.
  `econ-sim logs` prints each run's chronicle, and `--flat` the old list.
- **A drought over the region of a million** (seed 42), from `log.txt`:

```
Year 1 (Jan to Dec): 1,012,210 people to 984,568 (-2.7%); 38,501 born, 55,074 died, 27,516 left; grain 0.96 to 3.50; worst month 86% fed
  In brief:
    [1] Apr: Drought in 2,558 places (1,011,118 people) across the region (forced)
    [1] May: Grain is dear: 1.61 a ration, 1.6 times its usual price
    [1] Sep to Dec: famine for 4 months, at worst 214,826 people
    [1] Nov to Dec: deaths ran above the usual for 2 months, 9,129 more in all
    [1] Dec: Harsh winter in 2,558 places (984,568 people) across the region
  ...
  September
    [1] Famine in 146 places (104,757 people): 70 more (83,459 people)
          Town 78: ate 25% of its need; Town 35: ate 25% of its need; ... and 65 more
    [2] City goes hungry: it ate 65% of its need
    [2] 3,064 people left their homes, 4.3 times the usual
          Town 56: 92 left; Town 41: 85 left; ... and 399 more
    [2] Deaths surged in 54 places: 508 more than usual
          Plain 1201: 28 died (3 usual); Plain 2166: 27 died (3 usual); ... and 49 more
    [3] Disease outbreak in 64 places (27,384 people)
    [3] Fire or pests in the granary in 31 places (12,138 people)
Year 2 (Jan to Dec): 980,622 people to 918,457 (-6.3%); 32,005 born, 80,276 died, 42,461 left; grain 1.92 to 3.52; worst month 83% fed
  In brief:
    [1] Jan to Mar: famine for 3 months, at worst 205,037 people
    [1] Jan to May: deaths ran above the usual for 5 months, 35,857 more in all
```

  The famine reached the towns first (they ate a quarter of their need in
  September), and the townsfolk led the flight.
- **The Python list stays** (`Simulation.log`, and `econ-sim logs
  --flat`) for parity, and the chronicle changes no run: it only reads
  each month's results. It costs nothing measurable: a paired 24-month
  run of a million takes 15 s.
- **Checked by tests:** a forced drought heads the chronicle and the
  dearth follows; each month's entries go from rank 1 down, and a lower
  level tells less; a famine names its places worst first and counts the
  rest, and the same famine next month is no news, its end is; 8 deaths
  where 3 are usual is luck, 30 is a surge; the same seed tells the same
  chronicle.

### 14. A richer economy: iron, and crafts sold beyond the region (built)

Every village had the same four crafts, made and sold where it was. Now a
chain of production crosses the region: iron is dug and smelted only where
the hills have it, carried to every smith, and made into the tools every
farm needs; and the region's crafts are sold beyond it. Rust only: the
settings are Python's `CraftsConfig` (`crafts.rs`), and switched off the
engine gives month for month the same results as before.

- **Where the iron is:** the region's layout (`RegionSettings.iron`) gives
  iron to 3 in 10 hill villages, and to the town each one is nearest,
  where it is smelted and sold (`VillageConfig.resources`). At a million,
  160 places of 2,558 with 4.8% of the people; at 100,000, 16 places with
  8% (the city is an iron town); at ten million, 1,537.
- **The ironworks**, a trade worked only where a place has iron
  (`BusinessSpec.resource`): 8 units of iron a worker a month, 30% more
  with tools. The miner-smelters burn their own charcoal, a unit of
  wood for a unit of iron, cut from the place's woods, so their work goes
  slower where the woods have thinned, as the woodcutters' does. They
  start with a thousandth of the region's workers, the same share of each
  iron place's, about what the smiths' iron settles at. A smith now needs
  a quarter of a unit of iron for a tool, and 1.5 of firewood (2 before).
- **The iron trade:** merchants sell iron across the region from the
  makers' stock.
  - Each place without iron gets it along a **supply line**, found once
    from the map: the cheapest way from the nearest maker, along the roads
    from villages to their market towns and the routes between towns. Each
    leg costs a share of the price (the carting, at most 0.9, and the
    merchants' margin), and the shares multiply along the way.
  - Its **price** there is the makers' price (weighted by their stock)
    times the way, with no mark-up of its own: a scarcity is priced where
    the iron is made, and its price reaches everywhere.
  - Buyers everywhere **share a short stock** evenly. Each maker sells by
    its stock, and takes what its own place paid and the makers' price for
    the rest. The carting and the margin go to the merchants of the
    buyer's market town, and from them to its families, as the grain
    dealers' earnings do.
  - The **orders** go to the makers by what each can make this month (at
    least a tenth of the makers' mean, so an idle one can start again),
    not by their stock: a maker that ran out still has its customers.
- **Crafts sold beyond the region:** at the border towns the world beyond
  buys cloth (2.5 rations' worth a unit at the outside grain price, less
  the carting) and iron (2 rations), up to a tenth of what the region
  orders of them a month, shared among the border towns. It buys a full
  load once its price beats the town's by the full-load margin. The coins
  come into the region, as wool's do (`crafts_sold` in the records).
- **The chronicle** tells when tools grow dear (1.4 times their usual
  price, rank 2) and when they no longer are (rank 3). Grain's dearth
  uses the same rule.
- **Two new starting points:** `few-ironworkers` (a mine flooded and a
  fever went through the iron hills: a quarter of the usual ironworkers)
  and `village-crafts` (only the village's four crafts, to compare with).
- **What didn't work first:**
  - Ironworks buying their firewood: in the hills the woodcutters thin out
    over the years, as they do everywhere in the baseline, and the
    ironworks couldn't buy it. By year four they made a fifth of what
    their hands could, iron ran out, and tools rose to six or eight times
    the baseline. Charcoal from their own woods fixed it.
  - Starting hands as a share of the iron places' workers gave twice as
    many a head at 100,000 as at a million (towns, where nobody farms, got
    five times the share). The glut drove ironworkers off, and when the
    shortage came they came back slowly: new hands come mostly from the
    young, since nobody leaves farming unless it has too many. Starting
    near the number they settle at fixed it.
  - Iron carried by the carts couldn't get past one town; merchants
    buying at one place to sell at the next sent prices round in loops;
    mark-ups compounded along the way. The fixed supply line, with no
    mark-up where iron is brought in, replaced all three.
- **Ten years at a million** (seed 42), with the crafts and without:

| Year | Tools | Grain | Ironworkers | People | Exports, coins a month |
|---|---|---|---|---|---|
| 1 | 2.71 / 2.80 | 1.07 / 1.06 | 509 | 1,009,379 / 1,009,309 | 8,797 |
| 2 | 3.24 / 3.48 | 1.22 / 1.20 | 394 | 1,001,431 / 1,000,950 | 13,318 |
| 3 | 2.91 / 2.99 | 1.16 / 1.14 | 350 | 997,822 / 996,031 | 24,346 |
| 4 | 3.01 / 2.93 | 1.04 / 1.01 | 471 | 998,485 / 994,434 | 19,722 |
| 5 | 3.29 / 3.23 | 0.93 / 0.89 | 444 | 998,755 / 992,787 | 34,383 |
| 6 | 3.43 / 3.37 | 0.84 / 0.79 | 510 | 1,003,969 / 995,251 | 43,416 |
| 7 | 3.44 / 3.45 | 1.05 / 0.96 | 465 | 1,006,379 / 995,239 | 50,525 |
| 8 | 3.77 / 3.48 | 1.20 / 1.04 | 478 | 1,007,764 / 994,713 | 34,808 |
| 9 | 4.27 / 3.56 | 1.25 / 1.02 | 520 | 1,004,258 / 990,278 | 27,670 |
| 10 | 4.35 / 3.49 | 1.06 / 0.85 | 556 | 1,004,198 / 989,988 | 24,178 |

  (yearly averages; prices are a plain mean over places)
  - Tools stay within 0.93 to 1.25 times their price without the crafts.
    The ironworks settle at about 500 hands, a thousandth of the workers.
  - The coins the exports bring keep 1.4% more people by year ten, and
    make grain dearer, by up to a quarter.
  - At 100,000 (three seeds) tools stay within 0.95 to 1.55 times the
    baseline, the most in a run of dear tools (seed 11, years 7 to 9) that
    the chronicle reports. Ironworkers number 35 to 61.
  - At ten million (two years) tools cost 3.0 to 4.0, as at the other
    sizes. Ironworkers ease from 5,300 to 3,200 as the smiths shrink from
    237,000 to 181,000: they start with too many hands, as in the
    baseline. Iron averages five times the makers' price, since most
    places are several towns from the nearest of the 75 iron towns.
- **What-ifs:**
  - A tenth of the usual work in the iron hills (the city and 3 towns,
    months 7 to 18): iron 14 to 40 times dearer where it is brought in,
    tools 1.7 to 2.1 times.
  - From `few-ironworkers` at a million, tools are 1.3 times dearer in
    year one and 1.5 times in year two, and back by year three, as the
    ironworkers grow from 313 to 519.
  - Over ten years at a million, the region ends 1.5% bigger with the
    crafts than with only the village's four (`village-crafts`).
- **Speed:** the crafts cost nothing measurable (60 s against 59 s for ten
  years of a million on one core).
- **Parity:** with the crafts off, the engine gives the same records as
  before, month for month (checked on the city and 3 towns, the region of
  20 and the village). `scripts/parity.py` turns them off, as it does
  minds and the garrison.
- **Checked by tests:** nobody works iron where there is none, and the
  smiths there have it all the same; when the iron hills make little iron,
  tools grow dear across the region; the world beyond buys the region's
  crafts at its border towns (and none without exports); without the
  crafts the iron in the hills changes nothing; a village off the map
  makes its own iron; each place gets iron by the cheapest way from a
  maker, the costs multiplying along it; the regional market shares a
  short stock evenly and every coin paid goes to a maker or a merchant; a
  good is dear from the surge until halfway back. Invariants and coins are
  checked every month with the crafts on (city and 3 towns, region of 20).

### 15. More resources and trades: salt, pots and lead (built)

Iron was the one resource. Now there are four, laid out by the region's
`RegionSettings.deposits`, and three more trades that work them. Each
links a part of the map to everyone who needs its good (Rust only;
`CraftsConfig`, and switched off the engine gives month for month the
same results as before).

- **Where the resources are:** each deposit lies in a share of the
  villages of its terrains, where a smooth random field of it runs
  richest, in patches about `patch_km` across, and in the town each of
  those villages is nearest. They are drawn last, each from a field of its
  own, so the rest of the region (iron first among them) is as before.
  - iron: 3 in 10 hill villages, in patches 30 km across;
  - lead: 15 in 100 hill villages, 30 km;
  - salt: brine springs in 3 in 100 lowland villages (plain, valley,
    coast), 15 km;
  - clay: 15 in 100 valley and plain villages, 10 km.
  - At a million: iron in 160 places, lead in 80, salt in 63, clay in 288
    (with 15, 7, 12 and 34 of the 98 towns). The patches were first a
    quarter of the region's side: at ten million that made them 120 km
    across, most places many towns from any salt, and salt cost 10 to 15
    there (0.3 at a million). In kilometres they are the same at every
    size.
- **Three new trades** (each where its resource is, each burning its own
  wood from the place's woods, `BusinessSpec.woods`):
  - **saltworks:** brine boiled over wood fires, 30 units a worker a
    month, a quarter of a unit of wood each. Salt is a new kind of good, a
    **staple** (`ProductSpec.use`): every person needs 0.1 units a month
    (`CraftsConfig.staples`), and families buy it with their coins first
    of all after grain, before firewood, which they can gather on the
    commons. Bought after the firewood, half the families had no coins
    left for it.
  - **potting:** 3 pots a worker a month, half a unit of wood each and
    0.03 of lead for the glaze. Pots are a comfort: families spend a fifth
    of what they spend on comforts on pots and the rest on cloth
    (`CraftsConfig.comforts`), and so does the lord's household. Home-made
    cloth stands in for bought cloth only. The comfort trades start with
    the weavers' hands split the same way.
  - **leadworks:** 8 units of lead a worker a month, for the potters'
    glaze and for the world beyond.
- **A town's trades burn wood from its countryside:** a town's own woods
  are small, and within a few years the city's kilns burned them down,
  leaving its potters a tenth of their work. A town's salt pans, kilns and smelters
  now burn from its own woods and its villages', and the wood is cut from
  each by what it holds.
- **Exports** are now capped for every 1,000 of the region's people rather
  than as a share of what it orders (that counted a good the region
  doesn't use as nothing, and counted iron twice): cloth up to 40 a month
  for every 1,000 people, iron 0.65, lead 2 (3 rations' worth a unit).
- **A mover leaves a trade the new place can't work:** a leadworker who
  moves to a place without lead looks for other work, as a farmer who
  moves to a town does.
- **The chronicle** tells when salt grows dear, as it does tools (rank 2;
  twice in ten years at 100,000). `staples_bought` in the records is the
  share of their salt families got.
- **Ten years at a million** (seed 42), with the crafts and without:

| Year | Tools | Grain | Salt (got) | Pots | Cloth | Potters | People | Exports |
|---|---|---|---|---|---|---|---|---|
| 1 | 2.72 / 2.80 | 1.07 / 1.06 | 0.33 (96%) | 1.44 | 1.84 / 1.84 | 7,914 | 1,009,461 / 1,009,309 | 9,817 |
| 2 | 3.15 / 3.48 | 1.22 / 1.20 | 0.42 (78%) | 2.58 | 2.92 / 2.95 | 9,161 | 1,001,787 / 1,000,950 | 12,591 |
| 3 | 2.71 / 2.99 | 1.14 / 1.14 | 0.15 (73%) | 2.80 | 2.75 / 2.81 | 11,933 | 999,709 / 996,031 | 8,901 |
| 4 | 2.72 / 2.93 | 0.99 / 1.01 | 0.13 (73%) | 3.11 | 2.56 / 2.71 | 14,918 | 1,003,618 / 994,434 | 6,670 |
| 5 | 3.02 / 3.23 | 0.87 / 0.89 | 0.31 (76%) | 3.01 | 2.40 / 2.65 | 16,596 | 1,009,466 / 992,787 | 21,729 |
| 6 | 3.09 / 3.37 | 0.75 / 0.79 | 0.39 (78%) | 3.07 | 2.24 / 2.60 | 18,049 | 1,019,831 / 995,251 | 23,011 |
| 7 | 2.85 / 3.45 | 0.91 / 0.96 | 0.30 (74%) | 2.71 | 2.11 / 2.52 | 19,707 | 1,027,920 / 995,239 | 49,412 |
| 8 | 3.05 / 3.48 | 1.00 / 1.04 | 0.40 (72%) | 2.28 | 1.99 / 2.47 | 20,247 | 1,032,415 / 994,713 | 45,702 |
| 9 | 3.38 / 3.56 | 0.99 / 1.02 | 0.47 (71%) | 2.58 | 1.89 / 2.44 | 19,786 | 1,029,913 / 990,278 | 42,603 |
| 10 | 3.24 / 3.49 | 0.80 / 0.85 | 0.51 (76%) | 3.10 | 1.80 / 2.44 | 20,099 | 1,033,338 / 989,988 | 38,401 |

  (yearly averages; prices a plain mean over places; exports in coins a
  month)
  - Tools stay below their price without the crafts (0.83 to 0.97
    times), and grain within 6% of it.
  - Families get about three-quarters of the salt they need, 96% in the
    first year while they have their savings; the rest have no coins left.
  - The potters start four times short of what families want, and pots
    stay at their highest mark-up for six years while the potters grow
    (from 7,900 to 20,000). Cloth grows cheaper as families spend less of
    their comfort money on it.
  - Wages rise: 2.12 against 1.16 in year ten, and a month's pay buys a
    third more food (1.30 against 0.98). Immigrants come at up to twice
    the rate, and the region ends 4.4% bigger.
  - The trades' fires thin the woods a little: 0.95 of their start by
    year ten, against 0.98.
  - At 100,000 (three seeds) the same: tools 0.74 to 1.14 times the
    baseline, families get 66 to 97% of their salt, the region 4 to 5%
    bigger after ten years.
  - At ten million (18 months) tools cost 2.6 to 3.6, salt 0.6 to 1.5 and
    pots 1.1 to 3.0, and families get 77 to 100% of their salt.
- **What-ifs** (the city and 3 towns, months 7 to 18, three seeds; a
  tenth of the usual work where the resource is):
  - iron: tools 1.3 to 1.5 times dearer where iron is brought in;
  - lead: pots 1.14 to 1.22 times dearer where they are brought in, lead 6
    to 25 times;
  - salt: 11 to 29 times dearer, and families get 36% of their salt
    instead of 88%.
- **Speed:** ten years of a million take 58 s on one core, the same as
  with iron alone.
- **Checked by tests:** nobody works a resource where there is none, and
  its buyers there (the smiths, the potters) have it all the same; every
  family needs salt and most get it though few places boil it; when the
  lead hills make little lead, pots grow dear where they are brought in; a
  village off the map has every resource and boils its own salt; the
  crafts add salt, pots and lead, and the comfort trades share the weavers'
  hands; a town's trades burn the woods of its countryside by what each
  holds; each resource lies in its own terrains and the towns nearest, and
  iron stays where it was (in Rust and in Python); a good is dear from the
  surge until halfway back. The earlier crafts tests hold.
- **Next, perhaps:** brewing, which takes grain in good years and gives it
  back in bad (it needs businesses buying in the grain market, and
  farming planned for it); hides and tanning from the November cull;
  salt to keep the meat of the cull.

### 16. A viewer: the region month by month (built)

`econ-sim view` runs a region, and with forced events its pair from the
same seed, and writes one HTML page with the whole run in it, to replay in
any browser, offline too: the map of the places month by month, the
region's measures over time and the chronicle alongside. The user chose a
page that replays finished runs (a cloud session can't show a window or
serve a port), prices first on the map with money and credit in view, and
the paired what-if first. Rust only, and read-only: no rule changed.

- **The command:** `econ-sim view --size 100k --event drought@4` writes
  `output/viewer.html` (`--page FILE` to put it elsewhere, `--title` to
  name it). It takes every option of a run (`--start`, `--set`,
  `--scale`, `--seed`, `--config`...), runs ten years unless `--months`
  says otherwise, and shows one seed and its pair (`--runs` above 1 is
  refused). The page's code is in `rust/econ-cli/viewer/` (`page.html`,
  `viewer.css`, `viewer.js`) and built into the binary; the pages
  themselves stay out of git (`output/`).
- **The page:**
  - **The map:** each place is a cell (the pixels nearer it than any
    other place, within reach), coloured by a measure, with the roads,
    the river, the market towns, the city (ringed) and the border towns
    (diamonds) on top, and on request the resources (iron and lead as
    triangles, salt as rings, clay as squares) and the villages sized by
    their people. Pointing at a place tells its value with and without
    the forced events and the gap; choosing one opens its own panel.
  - **Three views:** the run without the forced events, with them, and
    the gap between them, which the map colours red where it is worse
    (fewer people, less food, dearer goods, more debt).
  - **25 measures a place** (at a million, with the crafts): food eaten,
    grain in store, deaths; people against the start, leaving, arriving,
    births; the price of grain, tools, salt, cloth, pots, firewood, iron
    and lead; pay, coins a head, debt a family and the landless share;
    salt got, the woods, and the workers of the four resource trades. And
    the terrain.
  - **Colours:** food eaten on a hunger scale (grey when fed, red from
    97%, deep red under 80%, the chronicle's own thresholds); a measure
    where more is worse in red, others in blue, light to dark (flipped in
    dark mode); the gap and people against the start diverging, grey at
    no change. Famine, deaths, leaving and people keep their colours over
    the whole run, so a colour means the same in every month. Prices and
    sums are coloured by this month's spread among the villages at first:
    in a dearth grain is dear everywhere, and a scale over the whole run
    paints the map one colour. A town, which grows no grain, would stretch
    the scale and pale the countryside, so the villages set it. Either can
    be switched.
  - **Beside the map:** the month with the farming calendar (harvest,
    sowing, shearing, the state's tax), the region's numbers this month
    in both runs with famine flags, the chronicle of the month from rank
    1 down (choose how much it tells; an entry lights its places on the
    map; "earlier news" and "later news" jump to the months with entries
    of rank 1 or 2) and the year in brief. A chosen place shows what it
    is, its market town, its people then and now, and twelve charts of
    its own in both runs.
  - **Below:** 37 charts of the region's records in four groups (people
    and food; prices; money and credit; towns, trades and beyond), both
    runs, a cursor at the month, the forced events marked, and each
    group's numbers by year in a table.
  - **The months** along a bar at the foot of the window: play, pause,
    speed, and a strip of the region's hunger month by month with the
    forced events and the chronicle's rank-1 news marked on it. The page
    opens at the hungriest month after the forced events begin.
- **New measures, read-only:**
  - Two more series per place in the simulation (`PLACE_SERIES`):
    `arrived` (people who came) and `staples_bought` (the share of their
    salt families got). They exist only inside a month's step; nothing
    reads them back.
  - The rest the viewer reads from the world after each month: the price
    of each good, pay (each trade's pay weighted by its workers), coins a
    head, debt a family, the landless share, grain in store a head, the
    woods against their start, and the workers in each resource trade.
  - The chronicle's line of a year's totals and its year in brief are
    public (`chronicle::year_line`, `Chronicle::in_brief`), so the page
    tells them as `log.txt` does; `text` is built from them and writes the
    same.
- **Every run stays the same:** against the previous commit's binary,
  the records (all 127 columns, month for month) and the whole chronicle
  (`econ-sim logs --log-level 4`) are the same byte for byte: ten years
  at 100,000 with a drought, a year at a million with a drought, after a
  plague with a plague in month 6, the region of 20 and the village with
  a drought (three seeds each), the city and 3 towns without the crafts
  (two seeds); `econ-sim starts` writes the same `starts.csv`; and
  `econ-sim places` gives the same eight series, with the two new ones
  added. A test checks that the viewer's runs give the records
  `econ-sim` gives.
- **Packing the data:** ten years of 25 measures for 2,558 places in two
  runs is 15 million numbers. Each is kept as finely as a colour or a
  chart can show it (counts whole, shares to a tenth of a percent, prices
  and coins to 0.4% of their value, as a whole number of steps of
  ln(1 + value / 0.001 coin), so that 0 stays 0); the paired run as its
  gap from the first (nothing until the forced event); each place's months
  as the change from the month before, in as few bytes as each needs; and
  the whole squeezed with deflate (the `miniz_oxide` crate; the browser's
  own DecompressionStream unpacks it) and written in base64. Prices kept
  to a ten-thousandth of a coin made 2.1 MB at 100,000, which would have
  been 16 MB at a million, the most a claude.ai page may be.

| Region, ten years, paired | Page | Made in | Opens in (Chromium) |
|---|---|---|---|
| 100,000 (250 places) | 1.5 MB | 6 s | 0.7 s |
| a million (2,558 places) | 9.9 MB | 72 s on two threads | 1.4 s |

  It plays at up to 8 months a second at a million.
- **Ten million:** above 5,000 places (or with `--by-town`) each market
  town is shown with the villages that market there: counts added, the
  rest weighted by people (debt by families, woods by what they held),
  the town's resources and its villages' together, the roads and rivers
  between towns. That makes 984 places at ten million. Checked at
  100,000 (10 towns) and a million (98).
- **What the viewer shows of a drought at a million** (seed 42, month 4,
  ten years; decoded from the page and checked against the records):
  - Grain is dearest in the villages next to the market towns: in
    February of year 2, 2.95 a ration in the nearest quarter of villages
    against 2.63 in the farthest (the correlation of price with distance
    to the town is -0.72; without the drought 1.17 against 1.04, -0.13),
    and the towns pay 10.0, three and a half times their villages.
  - Every one of the 98 towns falls into famine, around month 10, and
    848 of the 2,460 villages, around month 11. The towns hold 133,373
    people at the start and 56,172 two years on (137,015 without the
    drought): 45,338 leave them, and 86% of the people arriving anywhere
    arrive in a village (46% without the drought, when the towns take the
    larger share).
  - In year two families get 54% of their salt in the villages and 81%
    in the towns (76% and 95% without), and a village family owes 2.96
    coins after two years against 1.05.
- **Checked by tests:** the viewer's runs give the records `econ-sim`
  gives; every place has every measure every month, and they add up to
  the records (people, births, deaths, leavers, arrivals, families,
  workers by trade, coins, debts, the landless; tools a plain mean over
  places, as the records keep it); packed numbers come back to their
  precision; base64 as browsers read it; a big region shown as its towns
  with their countryside; the page carries its data and nothing that
  ends its script early; and on the command line, one page with the run
  and its pair, a region by its market towns, and no page without a map
  or for several seeds.
- **Checked in a browser** (Chromium with Playwright; the screenshots
  looked at): at 1,400 by 900 in light and dark and at phone width, no
  errors in the console and nothing wider than the window; choosing a
  place, a chronicle entry, the gap, a measure and this month's colours,
  and playing. Looking found what the tests didn't: the loading note
  never went away, the 98 towns' markers swamped the map at a million,
  prices over the whole run painted a famine month one colour, labels ran
  off the map's edge, and an entry's places stayed lit after the month
  moved on.
- **Next, perhaps:** two starting points side by side on one page (now
  a page each); interest and money by place once they vary (interest is
  one rate today, 20% a year, so a map of it would be flat); zoom and pan
  for ten million; and runs in the browser itself, with `econ-core`
  built for WebAssembly (it would need to run without rayon).

### 17. Economic and welfare indicators (built)

The user asked for economic and welfare indicators. The records gain
eleven measures and the places five, all read-only (Rust only), and the
viewer shows them on the map and in a chart group of their own. They are
computed in every run and cost nothing measurable (a month of a million on
one thread: 0.518 s against 0.521 s).

- **In the records**, after every column there was (so the old columns
  stay where they were):
  - `output`: coins' worth of everything the trades made this month, at
    this month's prices (the farms' grain at harvest);
  - `cost_of_living`: coins a month for a grown-up's necessities, a ration
    of grain, the year's mean firewood need (0.33 units) and the salt every
    person needs (0.1), at each place's prices, averaged over people;
  - `real_wage`: a worker's monthly wage over the cost of living, months
    of necessities a month's pay buys;
  - `coins_held` (coins in the places: families, trades, councils, grain
    dealers) and `coins_gained` (this month's change: trade beyond, the
    lords' and the state's take, coins lost);
  - `family_income`: coins families earned this month;
  - `wealth` (families' net worth a head: land at the place's price,
    animals at their usual worth, grain, coins and claims, less debts),
    `wealth_gini` (its Gini coefficient among people) and
    `top_tenth_wealth` (the richest tenth's share);
  - `life_expectancy` and `under_five_deaths`: life expectancy at birth,
    and deaths before five per 1,000 born, if the last twelve months'
    chances of dying at each age held for life. The chances are the ones
    the deaths are drawn from (age, events, hunger, healers), tallied by
    age in years, so the measure has no luck of the draw in it; a life
    table turns them into years (a baby who dies lives a third of its
    first year, others half of theirs).
- **Per place** (`PLACE_SERIES`): `output`, `cost_of_living`, `underfed`
  (people in families under 90% of their need), `land_price` and
  `wealth` (a head).
- **In the viewer:** seven more measures on the map: the price of land,
  and an "economy and welfare" group of output a head over the last twelve
  months, the cost of living, the real wage, wealth a head, inequality (the
  Gini of wealth within each place) and the share underfed. Output (and
  families' income in the charts) is in months of necessities, each month's
  coins over that month's cost of living: in coins, a drought made output
  look bigger (dear grain), and ten years of coins coming in inflated
  both. A new chart group, "Economy and welfare", has fourteen charts:
  output and income a head, the cost of living, the real wage, coins held
  and gained, wealth a head, its Gini and the richest tenth's share, life
  expectancy, deaths before five, the shares underfed and landless, and
  debts against a year's income. The month's summary adds the real wage
  and life expectancy.
- **Smaller pages:** shares are now kept to half a percent and prices and
  sums to 1% of their value (from a tenth of a percent and 0.4%): a fifth
  fewer bytes. Ten years of a million with 31 measures is 10.7 MB (25
  measures took 9.9 MB); at 100,000, 1.6 MB.
- **Every run stays the same:** against the previous commit's binary,
  every old column of the records and the whole chronicle are the same
  byte for byte on seven settings (ten years at 100,000 with a drought, a
  year at a million with a drought, after a plague with a plague, in debt
  with a debt jubilee, the region of 20 and the village with a drought,
  the city and 3 towns without the crafts).
- **A drought at a million** (seed 42, month 4; yearly, without / with):

| Year | Life expectancy, lowest | Deaths before five | Real wage | Output a head | Underfed, worst month | Wealth Gini | Debts / a year's income |
|---|---|---|---|---|---|---|---|
| 1 | 21.2 / 17.4 | 503 / 519 | 1.29 / 0.84 | 13.9 / 9.1 | 0.7% / 40.0% | 0.599 / 0.604 | 0.3% / 3.3% |
| 2 | 19.5 / 8.5 | 527 / 602 | 1.34 / 0.92 | 15.0 / 12.3 | 2.9% / 41.4% | 0.607 / 0.608 | 1.8% / 5.6% |
| 3 | 20.5 / 11.2 | 511 / 561 | 1.53 / 1.28 | 16.7 / 16.1 | 4.1% / 11.0% | 0.609 / 0.627 | 2.8% / 9.7% |
| 5 | 20.8 / 20.3 | 504 / 503 | 1.94 / 2.19 | 19.1 / 21.3 | 3.4% / 4.0% | 0.597 / 0.617 | 2.7% / 5.1% |
| 10 | 19.8 / 20.2 | 512 / 514 | 1.82 / 2.81 | 17.4 / 25.9 | 13.2% / 1.9% | 0.575 / 0.593 | 2.1% / 2.2% |

  (real wage and Gini the year's mean; output a head over the twelve
  months to December, in months of necessities)
  - The drought costs a third of a year's output and of the real wage,
    and two in five go underfed. At its worst, life expectancy at the
    year's chances of dying is 8.5 years, and 602 of 1,000 born would die
    before five.
  - Debts climb against income for two years after it (to 9.7% of a
    year's income, against 2.8%), and wealth grows more unequal (a Gini
    of 0.627 against 0.609 in year three).
  - Then the Malthusian rebound: fewer people (980,652 against 1,040,129
    by year ten) and more land a head; by year ten pay buys half as much
    again (2.81 against 1.82), output a head is half as much again, fewer
    go hungry, and fewer are landless (29.9% against 35.4%).
- **What they show about the model:**
  - Life expectancy at birth is about 21 years in ordinary years, as the
    mortality table makes it (28% die in their first year, 7% a year to
    five). Estimates for England around 1300 are 25 to 35: for
    calibration (step 11).
  - Land loses 38% of its price in ten ordinary years (117 coins a plot to
    72), which draws wealth a head down from 32.6 to 23.0 coins while the
    coins in the region grow by half (5.0 to 7.4 million, from the
    exports): also for calibration.
- **Checked by tests:** one chance of dying at every age gives a life of
  one over the yearly rate (within 2%) and the deaths before five that
  chance makes; an age nobody is at takes its usual chance; wealth shared
  equally is not unequal and all in one hand nearly all is (a family of
  two counts as two people, a debt as nothing); the places' measures add
  up to the region's (output, underfed, wealth, the cost of living; the
  real wage is the wage over it; coins gained are the change in coins
  held); life is as short as the mortality table says, and shorter in a
  famine. In the viewer, packed numbers come back to their precision,
  wealth below nothing included.

### 18. Moneylenders in the towns, and an interest rate that moves (built)

The user asked for financialization: lenders in the model, and an
interest rate that moves (they had said they want interest rates and
money in it in the long run). Until now a village's only lenders were its
own families with coins to spare, at one rate, 20% a year. Now the market
towns have moneylenders, and each place's rate follows the borrowing asked
there against the coins on offer. Rust only: the settings are Python's
`FinanceConfig` (`finance.rs`), on by default; switched off
(`--set finance.enabled=false`, or `--start village-credit`), the engine
gives month for month the same results as before.

- **The towns' lenders:**
  - **Who:** in each market town, the richest fifth of its families put
    half their coins into lending at the start (`capital_share`): coins
    moved, none made.
  - **To whom:** the families of the town and of the villages that market
    there, for what no neighbour will lend: in each place neighbours lend
    first, at the place's rate, and the town's lenders lend the rest of
    the borrowing asked, as far as a quarter of their purse a month goes
    (`lend_share`), shared among their places by what each lacks.
  - **On bonds, not land:** they hold claims on each place's borrowers,
    as the neighbours who lent do, and share in every repayment (in coin:
    debtors pay their neighbours' share in grain), write-off, decree and
    death by their claims. They take no land or animals: a borrower's
    land and animals settle only the neighbours' share of a debt, and the
    rest stays owed until it is repaid or written off.
  - **Living on their profits:** each month they spend a twentieth of
    what they own beyond their starting capital (`spend_share`) in their
    town, paying its families.
- **The rate:** each place's yearly rate is `credit.interest` (20%) times
  (the borrowing asked over the coins on offer, over `usual_share`) to the
  power a half, between 10% and 60%, both averaged over six months. The
  coins on offer are the neighbours' (half their spare coins, as before)
  and the town lenders' (their month's budget, shared among their places
  by people). Neighbours lend more of their spare coins at a high rate:
  (the rate over 20%) to the power a half (`supply_response`). Every debt
  in a place, and every claim on it, grows at the place's rate.
- **The records** gain `interest_rate` (averaged over people),
  `lenders_coins`, `lenders_claims`, and this month's `lenders_lent`,
  `lenders_repaid`, `lenders_lost` and `lenders_spent`; the places
  `interest_rate` and `owed_to_lenders`. The invariants: debts balance the
  neighbours' claims and the town lenders' in every place, and the
  lenders' coins, claims and the rates are never negative or not a
  number. Coins are conserved: the lenders' purses are counted among the
  coins in the places.
- **The chronicle** tells when credit grows dear (1.4 times its usual
  rate, rank 2) and when it no longer is, as it does grain.
- **The viewer** maps each place's rate and what its families owe the
  town lenders, and charts the region's rate and the lenders' coins,
  claims, lending, repayments, losses and spending.
- **A judgement call, and the measurement behind it:** with the rate set
  by the borrowing asked against all the coins on offer, it sat at its
  10% floor nearly always (11.5% even in a drought): in the region of
  100,000, borrowers ask for 0.5% to 5% of the coins on offer in a
  typical place in ordinary months, and 10% to 30% in a drought (the
  hundredth place, where everyone is short, a hundred times what is on
  offer). So the rate is the usual one when borrowers ask for the usual
  share, `usual_share` = 3%. And with a tenth of a purse a month from 30%
  of the richest fifth's coins, the town lenders lent 200 coins a month
  in the drought, against 5,000 borrowed in all: they lend a quarter of
  half now.
- **Every run without them stays the same:** with `--set
  finance.enabled=false`, the records and the whole chronicle are the
  same byte for byte as the previous commit's on seven settings (ten years
  at 100,000 with a drought, a year at a million with a drought, after a
  plague with a plague, in debt with a debt jubilee, the region of 20 and
  the village with a drought, the city and 3 towns without the crafts).
  Parity with Python (`scripts/parity.py`) turns them off, and the
  village agrees on every measure.
- **A drought at a million** (seed 42, month 4, ten years; the lenders
  start with 97,000 coins):

| Year | Interest, mean (highest month) | Lent by town lenders | Repaid to them | Written off | Owed to them, December | Debts, mean |
|---|---|---|---|---|---|---|
| 1 | 17.3% (29.0%) | 143,897 | 142,788 | 619 | 1,966 | 86,164 |
| 2 | 35.9% (42.1%) | 93,990 | 84,910 | 820 | 13,816 | 561,188 |
| 3 | 26.7% (29.0%) | 28,654 | 4,862 | 1,845 | 50,902 | 790,984 |
| 4 | 22.0% (23.4%) | 9,353 | 9,690 | 4,639 | 72,710 | 760,523 |
| 5 | 16.8% (19.6%) | 3,239 | 14,455 | 5,732 | 82,029 | 650,559 |
| 10 | 13.3% (14.1%) | 220 | 7,842 | 8,617 | 73,088 | 403,205 |

  (without the drought: interest 11% to 17% a year, the lenders lend
  22,012 coins in year one and little after)
  - In the dearth the rate nearly trebles. In the towns, where nobody has
    coins to spare, it stands at the ceiling, 60%, through the first
    winter, and the lenders lend there first, at short term: by the end
    of year one the towns have repaid them. From the second year the
    villages' rates run at 25% to 41% (a tenth of them above 50%), and
    the lenders' claims are all on villagers who can't repay: by year
    five they are owed 82,000 coins, and they write off 6,000 to 9,000
    coins of it a year.
  - Over the ten years the lenders' coins and claims come to 116,000
    against the 97,000 they started with; they spend 6,000 to 14,000 coins
    a year in their towns.
- **What they change** (finance on / off; four starts at 100,000, a
  drought in month 4, five years, four seeds; and a million, ten years):

| Start | Interest, mean / highest | Extra deaths per 1,000 | Plots foreclosed | Landless at the end | Wealth Gini at the end |
|---|---|---|---|---|---|
| standard | 15.0% / 42.6% | 54.3 / 53.0 | 177 / 160 | 34.0% / 34.3% | 0.593 / 0.593 |
| short-of-coin | 21.2% / 59.6% | 79.6 / 77.0 | 332 / 222 | 35.3% / 34.9% | 0.606 / 0.603 |
| in-debt | 19.5% / 56.6% | 92.5 / 90.4 | 1,663 / 1,585 | 43.3% / 43.7% | 0.678 / 0.678 |
| lean-barns | 29.1% / 59.4% | 134.2 / 135.2 | 995 / 581 | 35.7% / 34.8% | 0.641 / 0.629 |
| a million, ten years | 14.9% / 42.2% | 6.4 / 7.0 | 5,475 / 5,279 | 35.1% / 35.2% | 0.562 / 0.561 |

  (with finance off the rate is 20% everywhere; extra deaths over the
  whole run, against the same seeds without the drought)
  - **The lenders save no lives:** extra deaths are within a few per
    1,000 either way. Their coins go where neighbours have none to lend,
    but at a dear rate and to families already short.
  - **Dear money costs land where coins are scarce:** when the region is
    short of coin or its barns are lean, the rate reaches its ceiling,
    debts grow (a mean of 81,590 coins against 71,750 from lean barns),
    and lenders take half to three-quarters more land (332 plots against
    222, 995 against 581); the landless and the Gini rise a little.
  - **In ordinary times credit is cheaper:** rates of 11% to 17% instead
    of 20%, and slightly more borrowing.
- **Checks:** the invariants and coins every month (in every test that
  runs a region, now with the lenders); the full sanity check (3,010
  runs) fails only the century setting, on its "nonsense" checks in 5 of
  60 runs, as it did without the lenders (3 of 60): a known issue. Its
  count of coins now includes the lenders' purses. The stress test flags
  five of 67 scenarios over 40 years, as it did before (a village of 300,
  droughts every other year, a region with a city, plenty of land, and
  now a region of 20 villages, whose pay buys 2.66 times a worker's food
  against a ceiling of 2.5, instead of everything in year two). A month of
  a million takes the same time (0.49 to 0.51 s on one thread). The
  Python tests (312) and village parity pass.
- **Changed tests:** "a stronghold keeps more people with its garrison
  paid there" asked each of three seeds to agree; one goes the other way
  with the lenders (960 people against 1,001), as three of eight do
  without them, while on average the garrison still keeps more (24 more
  with the lenders, 18 without). It now compares six seeds' total.
- **Checked by tests:** without finance every debt grows at the usual
  rate and only neighbours lend; the towns' lenders start with part of
  the richest townsfolk's coins and no coin is made; the rate is the
  usual one when borrowers ask for the usual share of what is on offer
  (higher when they ask more, the floor when nobody asks, the ceiling
  when nothing is on offer); the towns' lenders lend what neighbours
  cannot, as far as their budget goes, and debts balance both claims;
  they take no land and share losses by their claims; they spend their
  profits in their town; and in a drought credit grows dear, the towns'
  lenders lend and the books balance every month. A new starting point,
  `village-credit`, is the old credit.
- **Next, perhaps:** lenders who take land for bad debts (the Statute
  Merchant let them), and hold it as absentee landlords (built: section
  19); lending to lords and the state; credit sales by merchants (wool
  bought ahead); interest that differs by borrower (secured or not).

### 19. The towns' lenders take land for bad debts (built)

The user asked to let the lenders take land for bad debts. The Statute
Merchant of 1285 let a creditor take a debtor's lands and hold them until
the debt was paid from their issues, and townsmen bought and held rural
land. Until now the towns' lenders lent on bonds alone: their share of a
debt no land or animals could settle stayed owed until it was written
off. Now they take land for it and hold it as absentee landlords. Rust
only, part of `FinanceConfig` (one new setting, `land_sale_share`); with
finance off the engine gives month for month the same results as before.

- **Taking land:** when a debt passes 90% of what a family's animals and
  land are worth (`credit.foreclose_at`, as before), the neighbours who
  lent take their share first, animals then land, as before; then the
  town's lenders take the land that is left, at its price, as far as it
  covers their share of the debt (by their claims against the
  neighbours'). They take no animals: those are the neighbours'.
- **Holding it:** the lenders' land is a third holder in each village,
  beside the families and the lord's demesne. The village's families
  farm it and get the labour's share of its harvest, as on any land; the
  land's share comes to the lenders as grain (`farms::income_shares`),
  which they sell to the dealers of their market town at the town's price
  as far as the dealers' coins go, after the lord's grain, keeping the
  rest in a barn for the next month. Their land counts with the lord's
  demesne in how good a place it is to live (the land's yield and the
  take that leave the village).
- **Selling it on:** each month they offer a twenty-fourth of the land
  they hold in a place (`land_sale_share`: they sell what they took
  within about two years) to its families with coins to spare, at its
  price; families put up to half their spare coins into it
  (`credit.buyers_spend`), the richest first.
- **The records** gain `lenders_land` (plots held), this month's
  `lenders_land_taken` and `lenders_land_sold`, and `lenders_rent`
  (rations their land brought them); the places, `lenders_land`. The
  invariant: families' land, the lord's demesne and the lenders' land are
  each place's land. The viewer maps the share of each place's land the
  lenders hold, and charts their land, what they take and sell, and its
  grain.
- **Every run without them stays the same:** with `--set
  finance.enabled=false`, the records and the whole chronicle are the
  same byte for byte as the previous commit's on the seven settings of
  section 18. (A single village has no towns, so no town lenders: its
  runs are the same with finance on too.)
- **A drought at a million** (seed 42, month 4, ten years; with the
  drought / without):

| Year | Land held, December | Taken | Sold on | Rations from it | Owed to them, December | Written off | Their coins, December |
|---|---|---|---|---|---|---|---|
| 2 | 13 / 1 | 15 / 1 | 2 / 0 | 42 / 2 | 11,692 / 1,758 | 833 / 80 | 87,280 / 96,511 |
| 3 | 97 / 16 | 99 / 17 | 15 / 2 | 350 / 54 | 40,403 / 10,697 | 1,493 / 212 | 60,702 / 88,657 |
| 4 | 266 / 70 | 238 / 68 | 69 / 14 | 1,349 / 326 | 41,521 / 12,564 | 2,943 / 473 | 59,283 / 86,225 |
| 5 | 370 / 120 | 237 / 83 | 132 / 33 | 2,743 / 861 | 34,911 / 12,994 | 2,063 / 516 | 68,614 / 86,322 |
| 7 | 331 / 140 | 107 / 48 | 131 / 52 | 2,181 / 962 | 22,133 / 9,879 | 1,010 / 411 | 86,109 / 92,003 |
| 10 | 259 / 120 | 68 / 35 | 100 / 48 | 2,002 / 880 | 15,764 / 5,609 | 731 / 215 | 90,985 / 97,676 |

  (they start with 97,000 coins; at a million there are 287,632 plots of
  farmland)
  - The lenders take land from the drought's second year, most in years
    four and five (about 240 plots a year), and from year six sell more
    than they take: at most 370 plots, about a tenth of a percent of the
    region's farmland, in scattered villages.
  - Taking land keeps them solvent. Over the ten years they write off
    12,000 coins instead of 53,000, and end with 91,000 coins and 16,000
    owed to them, against 43,000 and 73,000 when they could not take land.
- **What it changes** (no town lenders / lenders who can't take land /
  lenders who take it; a drought in month 4, ten years, at the end, with
  the drought; four starts at 100,000 with four seeds, and a million):

| Start | Landless at the end | Plots foreclosed | Lenders' land at the end (taken) | Written off by the lenders | Their coins at the end | Extra deaths per 1,000 |
|---|---|---|---|---|---|---|
| standard | 30.6% / 30.4% / 31.4% | 1,211 / 1,684 / 1,876 | 72 (190) | 5,949 / 1,857 | 3,875 / 8,229 | 11.5 / 13.4 / 12.1 |
| short-of-coin | 36.2% / 36.8% / 38.7% | 1,652 / 2,852 / 2,992 | 37 (106) | 2,303 / 1,187 | 208 / 2,440 | 31.3 / 32.1 / 31.6 |
| in-debt | 44.0% / 45.5% / 47.8% | 4,382 / 5,869 / 6,012 | 54 (159) | 4,414 / 1,454 | 552 / 4,004 | 37.6 / 38.1 / 37.4 |
| lean-barns | 31.5% / 33.6% / 35.3% | 1,591 / 3,449 / 3,736 | 122 (276) | 6,546 / 2,599 | 148 / 2,815 | 68.9 / 69.0 / 70.6 |
| a million | 29.6% / 29.5% / 30.3% | 8,309 / 9,356 / 10,390 | 259 (1,097) | 52,670 / 12,320 | 42,980 / 90,980 | 7.0 / 6.4 / 6.5 |

  (the lenders start with about 9,000 coins at 100,000 and 97,000 at a
  million)
  - **Land passes to fewer hands:** after a drought, 1.0 to 2.3 points
    more of the people are landless at the end (the most from debt and
    lean barns), on top of the up to two points that section 18's dearer
    credit already cost from hard starts. The extra land foreclosed is
    about what the lenders took (from lean barns, 287 plots more
    foreclosed, 276 taken by them): it is the last land of families the
    neighbours' foreclosures had already left with little.
  - **The lenders stay solvent:** from a hard start, lenders who could
    not take land were nearly ruined by write-offs (148 to 552 coins left
    of about 9,000); with land, they keep 2,400 to 4,000.
  - **No lives saved or lost:** extra deaths stay within two per 1,000.
- **Checks:** the invariants and coins every month in every test that
  runs a region; the full sanity check fails only the century setting,
  as before (the same five runs); the stress test flags four of 67
  scenarios, all of them flagged before (the region of 20 villages no
  longer is). The Python tests (312) pass.
- **Checked by tests:** the towns' lenders take the land left for their
  share of a bad debt, and share the rest of the loss by their claims;
  their land brings them its share of the harvest, which the town's
  dealers buy as far as their coins go; they sell their land to families
  with coins to spare, at its price, the richest first, and to nobody
  without; and after a drought they hold land and every plot is
  accounted for (taken, less sold, is held). The earlier finance tests
  hold.
- **A fix in the viewer:** a share was given at least five points of
  colour by moving the low end down, which for the lenders' land (under
  a hundredth of any place's) put it below nothing and painted every
  place dark. The low end now stops at nothing.


### 20. Better ways of working: technique that grows with schooling, health and culture (built)

The user asked for the people to improve their means of production, so
that output grows from a historic starting point: by chance, small
improvements in one trade or another, found more often where people are
educated and healthy (a child's health shaping how its mind grows), and
where the culture welcomes new ways. Their view of 1300: growth was slow
because the culture distrusted learning, health was bad, people drank
ale because it was safer than water and so thought less clearly, and
few could read. So 1300 is not the baseline to keep but the worst case,
one that held growth back for centuries, with later eras as other
starting points. Rust only, `TechnologyConfig` (25 settings), on by
default; with `technology.enabled=false` (or `--start fixed-technique`)
the engine gives month for month the same results as the previous
commit.

- **Technique:** each trade in each place works at a level of technique,
  1 being England around 1300. What a worker makes, and so what its
  goods fairly cost, follows it; so does the farmland a family can work
  and the harvest it expects.
- **Finding better ways:** each month, the workers of each trade in each
  place may find a better way. The chance is `invention_rate` (0.02) per
  1,000 workers, times how readily they learn (below), and the gain is
  `step` (3%) times half to one and a half, divided by the trade's level
  (`harder_to_find`: the easy ideas are found first). One draw each from
  a new random stream, `technology`, so no other stream moves.
- **How readily people learn** is the product of three things:
  - *reading:* a worker who reads finds and takes up new ways four times
    as readily as one who can't (`literate_weight`). Literacy starts at
    3% in villages and 15% in towns, and moves over a generation (25
    years) toward the share of children taught: `schooling` (3%), five
    times that in a town, twice where a council keeps a schoolmaster,
    more where families hold more coins than four months of necessities
    a head (up to twice) and less where they go hungry;
  - *sharpness:* the health of the young, averaged over a childhood (ten
    years), less a `disease_burden` (0.4) of fevers, worms and foul water
    that the council's healers lift by up to a quarter; times what the
    ale leaves of their wits (80% of what is drunk is ale, `ale_share`,
    dulling by up to 40%). As in 1300 people are 43% sharp;
  - *openness* to new ways (0.2 in 1300), which grows toward 1 as more
    people read, over 50 years.

  As in 1300 these multiply to about a fortieth of full strength; with
  schools, clean water and an open culture together, to two-fifths.
- **Fewer children:** a family who reads has three-quarters of the
  children (`literate_births`), so that more output need not all go to
  feeding more people.
- **Spreading:** each month a place moves toward the best way known in
  its market area, a town also toward its neighbouring towns', by half
  of how readily its people learn (`diffusion`). The world beyond starts
  at the region's level and improves by 0.2% a year (`outside_growth`,
  faster in later eras); its ways come in through the towns that trade
  beyond the region, and to a village with no towns, through a town
  outside. People deciding whether to come or go weigh a living here
  against one there, so only a region that outgrows the world draws
  them in.
- **Starting points** (`econ-sim starts`, now up to a century): `era-1500`
  (technique 1.2, 6% reading in the villages and a quarter in the
  towns, fewer people after the plagues), `era-1650` (1.5, a quarter
  and a half, printing and new science, the world beyond improving 0.4%
  a year), `era-1750` (1.9, 45% and 65%, tea for ale, 0.6% a year); and the levers alone from 1300:
  `schools-for-all` (half the children taught), `clean-water` (water
  instead of ale, half the disease), `open-minds` (openness 0.8), all
  three as `enlightened`; and `fixed-technique`.
- **The records** gain `real_output` (what was made, at the start's
  prices), `technique` (weighted by workers), `farm_technique`,
  `literacy`, `sharpness`, `openness` (by people) and `inventions`; the
  places, `technique` and `literacy`. Invariants: technique finite and
  above nothing, the shares between nothing and one. The chronicle gives
  each better way found (rank 3, "A better way of weaving found in Town
  5", "1% more a worker") and the year's line counts them and the change
  in technique.
- **The viewer** maps technique and reading, gives them in the glance,
  and charts them in a new group, "Growth and knowledge" (technique, of
  farming, output a head at the start's prices, better ways found,
  reading, sharpness, openness). `econ-sim view --versus START` sets the
  run beside the same seed from another start, in place of an event:
  for instance 1300 beside `enlightened`.
- **Every run without it stays the same:** with `--set
  technology.enabled=false`, the records (all 149 earlier columns; the 7
  new ones come after) and the whole chronicle are the same byte for
  byte as the previous commit's on the seven settings of section 18.
  The Python model has no technique, so `scripts/parity.py` turns it off.
- **How fast technique grows** (100,000 people, seed 42, 60 years):

| Start | Technique, year 1 / 30 / 60 | A year | Reading, year 60 | Sharpness | Openness | People, year 1 / 50 | Output a head, year 1 / 50 | Woods left |
|---|---|---|---|---|---|---|---|---|
| fixed-technique | 1.00 / 1.00 / 1.00 | 0.00% | 4% | 41% | 0.20 | 100,376 / 124,759 | 15.9 / 18.3 | 75% |
| as in 1300 (standard) | 1.00 / 1.06 / 1.15 | 0.23% | 9% | 43% | 0.25 | 100,352 / 155,452 | 15.9 / 18.9 | 62% |
| clean-water | 1.00 / 1.11 / 1.27 | 0.40% | 9% | 72% | 0.25 | 100,352 / 188,224 | 15.9 / 18.4 | 46% |
| schools-for-all | 1.00 / 1.11 / 1.49 | 0.67% | 64% | 44% | 0.49 | 100,351 / 218,233 | 15.9 / 19.6 | 30% |
| open-minds | 1.00 / 1.20 / 1.53 | 0.71% | 9% | 43% | 0.81 | 100,352 / 233,144 | 15.9 / 17.8 | 20% |
| enlightened | 1.00 / 1.64 / 3.15 | 1.93% | 49% | 73% | 0.87 | 100,351 / 413,106 | 15.9 / 25.3 | 1% |
| era-1500 | 1.20 / 1.33 / 1.49 | 0.36% | 11% | 44% | 0.37 | 61,293 / 152,248 | 21.9 / 18.7 | 15% |
| era-1650 | 1.50 / 1.94 / 2.50 | 0.85% | 29% | 51% | 0.67 | 110,763 / 281,188 | 22.8 / 24.1 | 12% |
| era-1750 | 1.90 / 2.97 / 4.34 | 1.39% | 49% | 58% | 0.89 | 130,570 / 483,749 | 27.2 / 39.2 | 2% |

  (output a head: what was made in a year, at the start's prices, over
  the people)
  - As in 1300, technique grows a fifth of a percent a year, with a
    better way found about every two years in the whole region: at that
    pace output a worker takes three centuries to double. Each lever
    alone grows it two to three times as fast (clean water, under
    twice); all three together, eight times (1.9% a year, technique
    tripled in 60 years), because they multiply and because growth
    feeds itself: cheaper goods leave families coins for school.
  - Aimed at output a worker growing a tenth to a fifth of a percent a
    year in medieval England. The 1750 start grows 1.4% a year, faster
    than England did before 1800: that era's levers are generous.
- **Where the gains go:** into people, unless the world cannot move in.
  In every run births and deaths about cancel (as before this step), and
  the region grows by those who come. A region that outgrows the world
  draws them at the most the migration rules allow, about 6% a year.
  Closing it (no arrivals or settlers from beyond; 60 years, seed 42):

| | People, year 50 | Technique, year 60 | Output a head, year 1 / 30 / 50 | Real wage, year 30 / 50 | Woods left |
|---|---|---|---|---|---|
| as in 1300 | 155,452 | 1.15 | 15.9 / 19.2 / 18.9 | 4.13 / 1.77 | 62% |
| as in 1300, closed | 76,249 | 1.13 | 15.9 / 19.6 / 23.7 | 8.96 / 7.26 | 95% |
| enlightened | 413,105 | 3.15 | 15.9 / 24.8 / 25.3 | 5.13 / 0.65 | 1% |
| enlightened, closed | 79,979 | 2.40 | 15.9 / 29.6 / 45.0 | 14.31 / 6.45 | 84% |

  - Closed, the enlightened region nearly triples its output a head in
    50 years, and its real wage in year 30 is half as much again as
    1300's closed. Open, 664,000 people come and 184,000 leave in 60
    years, nearly all its growth, and the gains go into six times the
    people.
  - **The woods run out:** better ways let each woodcutter cut more, but
    trees grow back no faster, so an open, growing region burns its
    woods (1% left after 60 years from `enlightened`, 2% from
    `era-1750`): fuel, and with it iron and tools, grow dear, and the
    real wage falls below 1300's. England met this with coal, which the
    model does not have yet.
- **Long-run problems this step did not cause** (all there with technique
  fixed): salt's price rises about forty-fold over 60 years; seed 42
  has a crisis around year 60 (with technique fixed, 84,000 underfed on
  average that year); and the region's own births do not replace its deaths.
- **A lone village fell behind the world:** the century test of a single
  village (no towns) found one emptied. It could not learn the world's
  ways, while its people weighed it against a world improving a fifth of
  a percent a year; its young left, and in 40 century runs of 1,000
  people three ended under 300 (two emptied; none with technique fixed).
  Now a village with no towns learns from the world as through a town
  outside: none of 40 ends under 300 (1,066 on average, against 858 with
  technique fixed) and technique ends at 1.21.
- **The page:** "Growth From 1300" (100,000 people, 50 years, seed 42, as
  in 1300 beside enlightened; 8.1 MB). In year 50 technique is 1.12
  against 2.68, reading 9% against 58%, and there are 159,752 people
  against 423,556; the map shows better ways spreading unevenly out
  from the places that found them.
- **Checks:** the invariants and coins every month in every test that
  runs a region; the full sanity check fails only the century setting,
  as before (in fewer runs); the stress test flags five of 67 scenarios,
  four of them flagged before. The new one is the region of 20 villages,
  where after 40 years a day's wage buys 2.74 rations, over the test's
  2.5: wages buying more is the growth itself. The Python tests (312)
  and the Rust tests (199) pass.
- **Checked by tests:** with technology off every trade keeps its
  technique and nobody learns; where more people read, workers find
  better ways more often; a childhood's health, less disease and the ale
  drunk set how sharp the grown are; towns, councils and families with
  coins to spare school more children, and hunger fewer; literacy moves
  toward the share taught over a generation and openness follows it; a
  village takes up the best way its market area knows and a town its
  neighbours'; the world's better ways come in through the border towns
  and to a lone village; the further a trade has come, the less a better
  way adds; families who read have fewer children; from 1300 technique
  grows slowly and every person and coin is accounted for; schools, clean
  water and open minds grow technique far faster than 1300; a later era
  starts with its technique and its goods cost less against the wage;
  starting points are compared over a century at most; the viewer sets a
  run beside the same seed from another start.
- **Two fixes in the viewer:** over a long run the years under each chart
  ran together; they are now spaced to fit (every year, every other, or
  Y1 and every fifth or tenth). And a map whose values span very little
  (technique early in a run, 1.000 to 1.005) wrote both ends of its key
  as 1.00; it now gets the digits that tell them apart.
- **The drought pages, remade:** fewer of the region's people read after
  a drought (at a million, in its second summer, 3.7% against 4.8%
  without it), mostly because the towns, where more read, empty into the
  villages (at 100,000 the towns' 12,500 people fall to 5,600), and
  because the hungry teach fewer children. Literacy belongs to a place,
  not a person: a townsman who moves to a village counts as the village
  reads.
- **Next, if wanted:** coal (or another fuel) taken up with technique as
  the woods run out; arrivals limited by the world's people and the
  distance they come, so that a growing region keeps more of its gains;
  and salt's price, which drifts up over decades.

### 21. Ten, fifty or a hundred years, shown by quarter (built)

Branch `claude/rust-quarterly`. The user's direction: "do it quarterly",
going "the next 10, 50 or 100 years", with "the decisions made on a
monthly cadence". So the engine's month stays as it is, and what a run
leaves is gathered into quarters. Century runs turned out to be wrong in
a way ten years had hidden (pay and prices drifted without limit), so
this step also ties pay to the world beyond.

- **Quarters** (`quarters.rs`): calendar quarters, read from the monthly
  records and changing none of them. What happened over the quarter is
  added up (births, deaths, harvests, coins paid), what there is at a
  moment is taken at its end (people, savings, debts, woods), prices, pay
  and shares are averaged; `worst_ration` keeps the hungriest month,
  which an average would hide. A quarter the run starts or ends inside
  has fewer months, and says so.
- **The command line:** `--years 10` (or 50, or 100) beside `--months`;
  a plain run and `view` cover ten years unless told otherwise. `--every
  month` gives the months as before. `run1.csv`, `summary.csv`, the
  printed tables, the log and the page go by quarter; in the log and the
  page each entry keeps its month ("[1] Apr: Drought in ..."). `records`
  and `places`, which other programs read (`scripts/parity.py`), stay
  monthly unless given `--every quarter`.
- **The viewer** goes quarter by quarter, with a switch for the first 10
  or 50 years or all of a longer run: the first ten years of a century
  are exactly the ten-year run of the same seed, so one page holds all
  three. The switch sets the timeline, the charts, the news buttons and
  the span of the colours. Deaths, births and moves are mapped as yearly
  rates. Speeds run from a quarter to five years a second.
- **What was wrong over a century.** A place's customary wage, which
  every fair price is reckoned in, rose or fell up to 1% a month with
  the coins its families held against what they earned. Nothing tied
  that to the world: villages sank for good, towns and salt makers rose.
  100,000 people from 1300, seed 42, with the previous commit: grain at
  0.05 coins while the world beyond paid 1.61, salt at 71 (0.13 at the
  start), and in the last decade 101 deaths per 1,000 a year.
- **Ties** (`towns::wage_pull`, `TownConfig.wage_ties`): two pulls on the
  customary wage, at most the same 1% a month.
  - *One price for grain:* where a village's grain costs more to grow
    than bringing it from the world beyond would, carting included, its
    pay falls; where it costs less than the world pays after carting,
    its pay rises. Between the two the old rule holds.
  - *One countryside:* a town pays between 1 and 1.5 times what the
    villages of its market area pay (`town_wages`); beyond that, folk
    would move.
  - The pull reaches its full strength a fifth past the limit
    (`tie_slack`). These three numbers are chosen, not measured.
- **With `--set town.wage_ties=false`** the monthly records, places and
  the whole log are the same byte for byte as the previous commit's on
  the seven settings of section 18. The Python model has no ties, so
  `scripts/parity.py` turns them off.
- **Centuries before and after** (100,000 people; means over the years
  given; one run each):

| Start, seed | Years | Grain (world) | Salt | Real wage | Deaths per 1,000 a year | Real output a head | People |
|---|---|---|---|---|---|---|---|
| 1300, 42, before | 1-10 | 1.18 (1.46) | 0.13 | 1.69 | 46 | 17.7 | 100,506 |
| | 41-50 | 0.37 (1.50) | 3.07 | 2.55 | 47 | 17.8 | 131,662 |
| | 91-100 | 0.05 (1.61) | 70.94 | 0.13 | 101 | 11.7 | 155,406 |
| 1300, 42, tied | 1-10 | 1.41 (1.46) | 0.12 | 1.47 | 46 | 17.4 | 99,749 |
| | 41-50 | 1.28 (1.50) | 0.22 | 2.38 | 46 | 20.2 | 105,953 |
| | 91-100 | 2.03 (1.61) | 0.35 | 1.64 | 55 | 18.7 | 129,368 |
| 1300, 1, before | 91-100 | 0.04 (1.57) | 60.00 | 0.13 | 68 | 13.3 | 176,510 |
| 1300, 1, tied | 91-100 | 1.36 (1.57) | 0.32 | 2.63 | 49 | 22.8 | 127,778 |
| enlightened, 42, before | 91-100 | 0.01 (1.61) | 33.77 | 0.05 | 52 | 27.2 | 2,094,223 |
| enlightened, 42, tied | 91-100 | 1.02 (1.61) | 0.49 | 2.42 | 44 | 82.7 | 1,055,285 |

  - The worst year with technique fixed (seed 42) killed 310 per 1,000
    before and 112 after; from 1300, 269 and 102 (seed 42), 175 and 95
    (seed 1).
  - Bad years still come in clusters, about every twenty years (seed 42:
    years 19-20, 38-40, 60-61, 72-75, 98-100 have a month under 90%
    fed), when droughts follow one another; in the worst, about a tenth die.
- **Ten years change too** (100,000 people, 6 seeds, the last year's
  means): grain 1.36 to 1.96, tools 3.74 to 5.33, salt 0.21 to 0.14, the
  real wage 1.81 to 1.29, interest 15% to 20%. Deaths stay at 49 per
  1,000 a year, and the region ends with 97,635 people against 99,274.
  Sections 14 to 20 were measured without the ties.
- **How far to trust a century.** The direction of things more than their
  size. Known to be missing or weak:
  - births do not quite replace deaths, so a growing region grows by
    those who come, and the world beyond never runs out of people: the
    enlightened region reaches a million in the same 250 places;
  - there is no coal: that region has 1% of its woods left;
  - no new villages, towns or roads appear, and institutions, taxes and
    the world beyond stay as they are in 1300;
  - most of these rows are one run; over a century the luck of a seed
    counts for much (`--runs` gives the range).
- **The pages** (updated): "Growth From 1300" is now a century by quarter
  (100,000 people, seed 42, 8.5 MB, made in 7 minutes beside other
  work), and the two drought pages are remade by quarter with the ties.
  - *The century:* in year 100 technique is 1.28 as in 1300 and 6.86
    enlightened, reading 9% and 91%, people 115,381 and 1,073,161; the
    enlightened region has a month under 90% fed in six years, 1300's in
    sixteen.
  - *A drought across a million:* deaths over two years 133,574 against
    94,054 without it; the region eats 84% of its need in its hungriest
    month, the towns 33%; the towns' 133,186 people fall to 54,842;
    credit reaches 41% a year; after ten years there are 972,450 people
    against 1,032,016.
  - *On crowded land* (`--size 100k --start crowded`, 150,918 people): 26,290 deaths
    over two years against 18,008, 72% fed in the hungriest month, the
    towns 41%.
- **Checks:** the Rust tests (210) and the Python tests (312)
  pass. The full sanity check fails only the century setting, as
  before. The stress test flags 3 of 67 scenarios, against 5: wages in
  the two regions no longer run past the test's limit; the three left
  (a village of 300, a ruinous climate, 95% farmers) were flagged before.
- **Checked by tests:** a quarter is its three months, added, averaged or
  taken at the end by measure; runs that start inside a quarter; `--years`,
  `--every` and the files each writes; a page by quarter holds what the
  months add up to, with its events and chronicle in the right quarter;
  the pull on pay at, within and beyond both limits; and over forty years
  tied prices stay near the world's where untied ones run away.
- **Next, if wanted:** arrivals limited by the world's people; coal; and
  several seeds a century, shown as a range on the page's charts.

### 22. A world beyond that can run out of people (built)

The user's direction: "limit migration first, then add coal". Until now
people came to a good place as fast as they cared to, and nobody asked
where from: the enlightened century drew a million people into the land of
100,000, which kept its wages where they had been in year 20 and burned
its woods.

- **The country around a region** (`around.rs`; `AroundConfig`, Rust
  only). Most who moved to a medieval town came from within twenty miles
  of it, so whom a region can draw is those living within 30 km of its
  edge (`reach_km`), as thickly settled at the start as the region is:
  355,000 people around a region of 100,000, 923,000 around one of a
  million, whose edge is short for its size.
- **How many set out:** at most half a percent of them a year
  (`setting_out`), however good a living the region offers; nearly all who
  care to come while few do, and never more than that.
- **They are gone from where they came.** Those who come leave the country
  around, those who leave the region for beyond join it, and it fills
  again by its own births, at most 1% a year (`refill`), as far as its
  land feeds them.
- **Those left live better.** As the country around empties, each of its
  people has more land; a living in the region is weighed against one
  there (as already against the world's technique), so fewer care to
  leave.
- A village on no map has all the country about it, as before, and the
  start `endless-world` (or `--set around.enabled=false`) lifts the limit.
  New measure: `people_around`; the page charts it and those who come.
- **With the limit off** the monthly records (but for the new column),
  places and the whole log are the same byte for byte as the previous
  commit's on the seven settings of section 18. The Python model has no
  such limit, so `scripts/parity.py` turns it off.
- **Centuries before and after** (100,000 people; one run each; the last
  ten years' means, but people and woods at the end):

| Start, seed | | People, years 91-100 | Came a year per 1,000 | Real wage | Real output a head | Technique | Woods left | Country around at the end |
|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 129,368 | 4.8 | 1.64 | 18.7 | 1.28 | 58% | no limit |
| | after | 122,138 | 6.1 | 2.09 | 19.7 | 1.29 | 63% | 339,760 |
| 1300, 1 | before | 127,778 | 16.1 | 2.63 | 22.8 | 1.31 | 62% | no limit |
| | after | 114,685 | 10.6 | 3.15 | 23.0 | 1.28 | 67% | 335,869 |
| enlightened, 42 | before | 1,055,285 | 13.4 | 2.42 | 82.7 | 6.86 | 1% | no limit |
| | after | 192,201 | 7.6 | 15.09 | 78.9 | 5.18 | 17% | 288,429 |

  - *Growth now reaches the people who make it.* The enlightened region
    doubles instead of growing tenfold, and pay buys eight times what it
    did in the first decade, where before it had stopped rising by year 30.
  - *Its woods still go*, to 17%: fewer people, but each forge, salt pan
    and hearth burns as before. Firewood runs short (families get 76% of
    the warmth they need in the last decade). That is what coal is for.
- **Ten years hardly change** (100,000 people, 6 seeds): 96,729 people at
  the end against 97,635, deaths 49.0 per 1,000 a year in both, the last
  year's grain 1.90 against 1.96 and real wage 1.32 against 1.29.
- **Chosen, not measured:** the reach, the half percent and the 1%. A
  region that grows for reasons of its own country would find the country
  around growing too; here only the region is schooled, and the country
  around keeps the world's slow pace.
- **Checks:** the Rust tests (216) and the Python tests (312) pass. The
  full sanity check fails only the century setting, as before (one village
  with a price off by 20x, one that grew by half in three years), and the
  stress test flags the same 3 of 67 scenarios.
- **Checked by tests:** nobody is limited off a map or with the limit off;
  a bigger region has more people around it but fewer for each of its own;
  few called for nearly all come, and never more than would set out; as the
  country around empties fewer set out, and it fills again no further than
  its land feeds; those who come are gone from it and those who leave join
  it, to the person; and a region everyone wants to move to draws no more
  than the country around can send.

### 23. Coal, when the woods run short (built)

The second half of "limit migration first, then add coal". The enlightened
century still burned its woods down to 17%, and its families got 76% of
the warmth they need.

- **Where it is** (`geography.py`): seams in the uplands, in patches of
  their own: 15 of the 250 places of the region of 100,000, 158 of 2,558
  at a million. It is the last resource laid down, so every map is as it
  was but for it.
- **Who digs it** (`coal.rs`; `CoalConfig`, Rust only): colliers, a new
  trade there. A unit of coal is the heat of a unit of firewood, and a
  month at the pit brings up two-thirds more of it than a woodcutter
  cuts. Merchants sell it across the region as they do iron and salt; it
  weighs half as much as wood for its heat but costs little more than half
  as much at the pit, so carting adds about the same share to its price.
- **Who burns it:** each fire weighs the two prices at home (half burn
  coal where its heat costs as much as wood's; at two-thirds of the price,
  nine in ten).
  - *Trades,* once they know how: smiths always have; salt pans at a
    technique of 1.1, lead hearths and kilns at 1.5, iron at 1.9, when it
    was learned to coke it (about 1709). Fires are rebuilt over three
    years.
  - *Homes,* once they have chimneys (technique 1.2), over twenty years,
    and mind the smoke as if coal cost two and a half times as much.
- **The pits deepen:** past the coal close under the surface a day's work
  brings up less, by the square root of how far past; better technique
  makes up for it.
- **Thin woods make firewood dear** (`environment.thin_woods_cost`). Wood
  already took longer to cut as the woods thinned, but its fair price took
  no notice: only a shortage raised it, and families went cold beside
  cheap wood with too few woodcutters. Now the longer work is in the
  price, of firewood and of what is made over it. This changes results
  without coal too.
- New measures: `coal_dug`, `heat_from_coal` and, by place,
  `homes_on_coal`. The page charts them with coal's price and the
  colliers, and maps homes on coal (a measure that is zero everywhere all
  through a run is no longer offered for the map).
- **Off:** the start `no-coal` (or `--set coal.enabled=false`) has none,
  and neither do a village alone, a region without a seam or one without
  the crafts of sections 14 and 15. With `environment.thin_woods_cost`
  off as well, the monthly records and places (but for the new columns)
  and the whole log are the same byte for byte as the previous commit's on
  the seven settings of section 18. The Python model has neither, so
  `scripts/parity.py` turns both off.
- **Centuries** (100,000 people; one run each; the last ten years' means,
  but woods at the end). *Before* is section 22; *dear wood* is thin woods
  priced, without coal; *coal* is both:

| Start, seed | | People | Real wage | Real output a head | Woods left | Warmth got | Firewood | Tools | Heat from coal |
|---|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 122,138 | 2.09 | 19.7 | 63% | 90% | 0.67 | 5.84 | |
| | dear wood | 114,961 | 1.61 | 17.6 | 67% | 94% | 1.60 | 6.63 | |
| | coal | 115,991 | 1.85 | 18.7 | 79% | 94% | 1.37 | 4.13 | 19% |
| 1300, 1 | before | 114,685 | 3.15 | 23.0 | 67% | 92% | 0.61 | 4.94 | |
| | dear wood | 109,771 | 2.32 | 20.7 | 73% | 97% | 1.53 | 5.93 | |
| | coal | 109,830 | 2.60 | 21.4 | 80% | 97% | 1.27 | 3.72 | 19% |
| enlightened, 42 | before | 192,201 | 15.09 | 78.9 | 17% | 76% | 1.10 | 19.06 | |
| | dear wood | 196,031 | 8.50 | 63.1 | 16% | 99% | 2.50 | 8.39 | |
| | coal | 197,385 | 12.05 | 77.5 | 27% | 100% | 2.40 | 8.75 | 52% |

  - *Coal is worth a great deal to a growing region.* Against the same
    century with dear wood and none, pay buys 42% more, output a head is
    23% higher and 27% of the woods stand instead of 16%.
  - *But the wage is lower than before this step,* 12.05 against 15.09.
    The old figure was flattered: its basket counted firewood at a price
    at which families went without a quarter of the warmth they needed. Now homes are warm and
    fuel costs what it takes to get.
  - *The woods still shrink.* Homes keep to wood where the pits are far,
    and coal's heat costs 1.88 by then, some four times its first price.
  - *As in 1300* coal is a smith's fuel, 3% of all heat in the first ten
    years. It reaches 19% after a century, as chimneys come in near the
    pits and round the city.
- **Ten years hardly change** (100,000 people, 6 seeds): 96,853 people at
  the end against 96,729, deaths 48.8 per 1,000 a year against 49.0; the
  last year's grain is 1.83 against 1.90, tools 4.78 against 5.32 and the
  real wage 1.22 against 1.32, for dearer firewood.
- **The pages with the new engine:**
  - *A drought across a million:* deaths over two years 134,209 against
    94,201 without it; the region eats 84% of its need in its hungriest
    month, the towns 33%; the towns' 133,193 people fall to 54,711;
    credit reaches 41% a year; after ten years there are 937,837 people
    against 1,013,970.
  - *On crowded land* (`--size 100k --start crowded`, 150,918 people): 26,945 deaths
    over two years against 18,036, 71% fed in the hungriest month, the
    towns 43%.
- **Chosen, not measured:** the collier's output, the techniques at which
  each fire learns coal, the smoke's 2.5 and the size of the seams (10,000
  units a plot, about 2,000 tons). The century runs are single seeds.
- **Checks:** the Rust tests (225) and the Python tests (312) pass. The
  stress test flags the same 3 of 67 scenarios. The full sanity check
  fails only the century setting, as before, with the same village off by
  20x on a price and growing by half in three years; new is one year of
  6,000 in which a village of 875 had 87 births, over the check's limit of
  81.
- **Checked by tests:** coal is dug only where a region with towns has a
  seam, and adding it twice adds nothing; a trade turns to it once it
  knows how, and more the cheaper it is; homes only with chimneys and
  where it is much cheaper, and more slowly; a trade short of coal burns
  wood for the rest, and its heat adds up; the deeper the pits the less
  they bring up; coal is dug at the pits only and every invariant holds;
  over forty years from 1750's technique coal spares the woods and pay
  buys more; and thin woods make firewood dear.
- **Next, if wanted:** new villages on empty land; several seeds a
  century, shown as a range on the page's charts; and deaths that fall as
  people grow rich, which they hardly do now (44 per 1,000 a year in the
  enlightened century's last decade, against 46 in its first).

### 24. Longer lives as people grow rich (built)

"Make deaths fall as people get richer." In the enlightened century pay
came to buy seven times as much, yet people died at 44 per 1,000 a year,
life expectancy stayed at 21 and half of all children died before five.
Clean water helped only their wits.

- **What people died of** (`lives.rs`; `LivesConfig`, Rust only): most
  deaths of 1300 were from the diseases of dirt, cold and crowding, and
  most of the dead were children. So a share of each age's usual deaths
  (85% from one to four, 65% at twenty, 10% at eighty) now follows how
  heavily disease lies on the family. Hunger, cold and events kill
  besides, as before.
- **What eases it,** by up to three-quarters:
  - *the family's own living,* half of it: a sound house, clean linen, a
    good table. What pay buys a head in its place, averaged over five
    years, is shared among the families by what their workers earn and
    what they own;
  - *what its place has built,* the other half: wells, drains, privies.
    It follows how its people live over twenty years;
  - *both only as far as people know what keeps them well.* Where nobody
    reads, riches do three-tenths of what they can: the lords of 1300
    died nearly as young as their people. Where all read, all of it.
- A living of 1300 leaves disease as it was, a better one eases it by
  less and less, a worse one brings more. Clean water
  (`technology.disease_burden`) now saves lives too, and healthier
  children learn better, as section 20 has it.
- New measures: `disease` (against 1300's, also by place) and
  `life_expectancy_poor` and `life_expectancy_rich` (the quarters of
  people who live worst and best). The page charts them with the death and
  birth rates, and maps disease.
- **Off:** the start `short-lives` (or `--set lives.enabled=false`). The
  monthly records and places (but for the new columns) and the whole log
  are then the same byte for byte as the previous commit's on the seven
  settings of section 18. The Python model has none of this, so
  `scripts/parity.py` turns it off.
- **Centuries** (100,000 people at the start; the last ten years' means):

| Start, seed | | Deaths per 1,000 | Births | Life expectancy | Dead before five, of 1,000 | People | Real wage | Real output a head | Technique |
|---|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 51.5 | 45.8 | 19.2 | 511 | 115,991 | 1.85 | 18.7 | 1.24 |
| | longer lives | 50.8 | 45.9 | 20.1 | 495 | 117,662 | 1.84 | 18.5 | 1.25 |
| 1300, 1 | before | 49.2 | 48.0 | 19.8 | 511 | 109,830 | 2.60 | 21.4 | 1.22 |
| | longer lives | 47.3 | 48.1 | 20.7 | 496 | 112,658 | 2.55 | 21.0 | 1.22 |
| enlightened, 42 | before | 43.9 | 41.0 | 21.3 | 494 | 197,385 | 12.05 | 77.5 | 4.74 |
| | longer lives | 23.6 | 39.4 | 38.4 | 269 | 537,369 | 7.65 | 66.3 | 5.51 |
| | but foul water | 29.9 | 39.4 | 31.9 | 346 | 318,646 | 8.69 | 63.5 | 4.59 |
| enlightened, 1 | before | 43.7 | 40.7 | 21.2 | 496 | 194,124 | 11.99 | 77.7 | 4.60 |
| | longer lives | 23.4 | 38.5 | 38.2 | 268 | 554,284 | 7.41 | 76.4 | 5.78 |

  - *Riches and reading do about three-fifths of it, clean water the rest.*
    With 1300's water the enlightened century still goes from 21 years to
    32. With clean water it starts at 32 and reaches 38.
  - *Births do not fall with deaths,* so the region ends with nearly three
    times the people it had before this step, and pay buys over a third
    less. It grows by 1.6% a year from within, about as fast as England at
    its fastest (the 1810s and 1820s), but for a century. Its woods fall
    to 5%, against 27%.
  - *A century from 1300 hardly changes:* people live little better and
    few read. Disease eases by 6 to 7%, life expectancy by a year.
- **Later eras start healthier** (years 2 to 10, then 11 to 20; seed 42):
  life expectancy 22 and 22 from 1500, 25 and 25 from 1650, 29 and 31
  from 1750, against 21 and 19 from 1300.
- **Against England** (historians' figures as remembered, not looked up:
  about 25 years in 1300, the mid-thirties around 1750, 41 to 47 from 1870
  to 1900): the rule alone gives 25, 32 to 38 and 41 to 50 for livings and
  reading like those. The region itself is lower, 21 years from 1300 and
  31 from 1750, for its hunger, its crowded towns and its events.
- **Ten years hardly change** (100,000 people, 6 seeds): 97,124 people at
  the end against 96,853, deaths 48.5 per 1,000 a year against 48.8, and
  the same grain price and real wage.
- **The pages with the new engine:**
  - *A drought across a million:* deaths over two years 133,477 against
    93,749 without it; the region eats 84% of its need in its hungriest
    month, the towns 33%; the towns' 133,215 people fall to 54,898; after
    ten years there are 939,870 people against 1,016,407.
  - *On crowded land* (`--size 100k --start crowded`, 150,918 people): 26,748 deaths
    over two years against 17,946, 71% fed in the hungriest month, the
    towns 43%.
  - *Growth from 1300* is the first two centuries of the table, seed 42.
  - Its chart legend no longer ends in a stray "null" (an empty item,
    since section 20).
- **Limits:** the poorest and the best-off quarter differ by only a year
  or two, less than England's classes did by 1900. Nobody has fewer
  children because more of them live. Medicines that cure are left out.
- **Chosen, not measured:** the shares of deaths by age, the
  three-quarters, the halves, and the five and twenty years.
- **Checks:** the Rust tests (233) and the Python tests (312) pass. The
  full sanity check fails only the century setting, for the one village
  that failed it before; the year of too many births is gone. The stress
  test flags 2 of 67 scenarios, from 3. A month of a million people takes
  about a twentieth longer.
- **Two older tests have wider margins now.** Coal must raise pay by 5% in
  a small growing region, not 20%: over six seeds it raises it by 17%,
  against 27% with short lives, as part of the gain feeds more people. And
  pots must grow dearer by 5% where lead is scarce, not 10%: over sixteen
  seeds they do by 16%, against 18%, but one seed missed the old margin
  before this step too.
- **Checked by tests:** a living of 1300 leaves disease as it was and a
  worse one brings more; the better people live and the more of them read,
  the less there is; a house does its part at once, wells and drains take
  a generation; England's life expectancy comes out near its historians'
  figures; few hands, many children and nothing owned make a family live
  poorly; less disease spares children most, and hunger kills as before;
  off, people die as in 1300; and over forty years from 1750 deaths fall
  while every invariant holds.
- **Next, if wanted:** births that fall as more children live and parents
  read, which now matters most for the long runs; and new villages on
  empty land.

### 25. A century the sanity check can judge (built)

"Fix the sanity check": it failed about every other time on its century
of one village, whose prices or people did what no village's do. Three
things were asked for: let near-empty villages be, find out why iron grew
so cheap and cure it in the model, and check a century of a whole region.

- **Why iron grew cheap: the village ran out of coins.** Not a glut of
  iron, as first thought: it cost about as many days' pay as ever, and it
  was pay and every price that fell, as coins went from 4.3 a head to
  between 0.1 and 1. Merchants bought a poor village's grain at the
  village's own price, a fourteenth of the town's, and kept the
  difference, so grain sold brought hardly a coin back.
  - **Now merchants bid against each other** (`town.merchants_bid`): grain
    carted out of a village alone fetches the town's price less the
    carting. Regions with market towns had this in their dealers already.
  - Over 300 centuries of the lone village: a price off twentyfold in 4
    instead of 11, all in villages down to about 50 people or fewer; died
    out in 4 instead of 3; 964 people on average instead of 945.
  - *Tried and dropped:* holding its pay to the town's as a region's is
    (section 21). No price strays, but it empties villages (17 to 24 of
    300 die out): pay that cannot fall keeps them from winning coins back.
- **What the check asks now** (`scripts/sanity_check.py` and
  `econ-cli/src/sanity.rs`):
  - a price means something only while a tenth of the first people are left;
  - people up by half in three years is nonsense unless the village is
    filling again after it fell below half of the most it held;
  - a village of hundreds may die out after ten years or more in a small
    share of runs, as a disaster; sooner is still nonsense;
  - after a run's first ten years, *the most a good may cost rises with
    pay* (the last year's over the first's); the least does not. See
    salt, below;
  - *a century of a whole region,* from 1300 and from `enlightened`: 20
    villages (20 seeds) and 100,000 people (2 seeds, only with `--full`).
    Only the Rust engine is quick enough for these;
  - *the state is checked every month,* not only at the end (Rust).
- **What the region centuries found,** none of it to be seen in ten years:
  - **Merchants never minded what a maker charged.** Orders for salt,
    pots, iron, lead and coal went to whoever could make the most. A
    potting town that had burned its woods bare kept 6,569 of the orders
    for pots at 21 coins each, while three others with their woods
    standing got 433 at 2. A maker's share of the orders now also goes by
    the makers' usual price over its own, squared
    (`crafts.cheaper_makers`), and where nobody has stock the price others
    pay goes by the orders.
  - **Debts and the claims on them drifted apart.** Both bear interest,
    and so did a rounding error between them: 1e-14 of a coin came to a
    thousandth of one in 70 to 80 years, in 16 of 40 centuries of 20
    villages. Where they are a millionth of a coin apart the claims are
    now set to what is owed.
  - **Orders for firewood could fall below none** in a village whose wood
    comes by cart. Its orders count in the town they went to, but evening
    winter out took off all that the village burns. Carters then took more
    wood than there was, a smith bought less than none of it and made less
    than no tools, and the sale made coins from nothing (3 coins of
    28,000). Orders now stop at none, in the Python model too.
- **Centuries** (100,000 people at the start; the century's means, and the
  last ten years'):

| Start, seed | | A pot, mean | highest | Salt, mean | highest | Months off twentyfold | People at the end | Deaths per 1,000 | Real wage |
|---|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 8.68 | 23.0 | 0.39 | 1.85 | 206 | 108,654 | 50.8 | 1.84 |
| | now | 3.94 | 8.2 | 0.29 | 1.53 | 0 | 116,476 | 49.6 | 1.84 |
| 1300, 1 | before | 8.76 | 26.1 | 0.42 | 1.38 | 193 | 113,952 | 47.3 | 2.55 |
| | now | 3.81 | 6.6 | 0.28 | 1.23 | 0 | 122,435 | 46.0 | 2.84 |
| enlightened, 42 | before | 5.05 | 10.5 | 0.98 | 3.21 | 79 | 581,553 | 23.6 | 7.65 |
| | now | 4.66 | 7.3 | 0.52 | 2.32 | 15 | 595,099 | 22.9 | 7.99 |
| enlightened, 1 | before | 4.77 | 12.1 | 0.87 | 2.58 | 23 | 598,709 | 23.4 | 7.41 |
| | now | 4.38 | 6.4 | 0.48 | 1.40 | 0 | 598,914 | 23.3 | 7.53 |

- **Ten years do not change** (100,000 people, 6 seeds): 97,186 people at
  the end against 97,124, 48.5 deaths per 1,000 a year in both, and the
  same real wage.
- **Salt still runs short now and then,** and this is why the upper limit
  now follows pay. In 5 of 10 enlightened centuries salt cost more than
  twenty times its first price for 2 to 15 months. In seed 42, the growth
  page's, two bad harvests and an epidemic in years 73 to 75 cut the salt
  boilers' numbers while coal was dear, and salt went from 0.85 to 2.3
  coins and back to 0.3. By then pay is three to four times 1300's, so
  that is seven to ten times as many days' pay as at first, which a dearth
  can do. With the limit following pay none of 12 centuries is
  flagged. It is a weaker check: it would still have caught the pots, but
  in 2 of 4 centuries from 1300 rather than all 4 (the check's first seed
  among them), and not the salt that merchants' blindness to price made
  dear. The cure in the model would be to let the region buy salt from
  beyond its border, as England did from the Bay; it can only sell there.
  *(Section 27 lets it buy, and brings the old upper limit back.)*
- **Off:** `--set town.merchants_bid=false --set crafts.cheaper_makers=0`.
  The two corrections (debts, orders) have no switch. With both settings
  off, five of the seven settings of section 18 give the previous commit's
  records, places and log byte for byte; the other two (100,000 people for
  ten years and a million for one) do too once the floor under orders is
  taken out, and nothing else differs.
- **Checks:** the Rust tests (243) and the Python tests (312) pass, and
  for the first time the full sanity check passes whole: 35 settings,
  3,054 runs, 7 minutes. The stress test flags 3 of 67 scenarios (2 before).
- **Checked by tests:** merchants pay the town's price less the carting,
  or the village's if it is higher; a village drained of its coins earns
  them back five times as fast; merchants order more from makers who ask
  less, unless told never to mind the price; a potting town whose woods are
  gone loses its orders; debts and claims that drift apart are squared up;
  nobody orders less than nothing over 22 years of a region; and each new
  rule of the check still catches what it is for.

### 26. Fewer births as children live and parents read (built)

"Make births fall." After section 24 deaths halved in an enlightened
century and births did not: women had five children each to the end, and
the region six times the people it began with.

- **Who plans** (`planning.rs`; `PlanningConfig`, Rust only): families
  grew smaller once couples thought it was theirs to choose, had reason
  to, and knew how. So the share of a place's couples who plan is the
  share who read times how open the place is to new ways: 1 to 2 in a
  hundred at 1300, 85 at the end of an enlightened century.
- **What planning does:** a couple who plan stop once enough of their
  children live, two for half of them and three for the rest (`wanted`
  2.5), or once the wife is 35 and has at least one (`done_by`). After
  that a fifth of the usual births still come (`slip`). If a child dies
  they try again. Nobody looks at the death rate: births follow it because
  the children at home are alive.
- Her children are the unmarried of her family at least fifteen years
  younger than she is, to the nearest five years. That a couple who read
  marry later and space their children more
  (`technology.literate_births`) is as before, and comes on top.
- New measures: `children_a_woman` (what a woman would have who lived
  through the ages she can, at the last twelve months' births at each age)
  and `couples_who_plan`. The page charts both beside the birth rate.
- **Off:** the start `large-families` (or `--set planning.enabled=false`).
  The monthly records and places (but for the new columns) and the whole
  log are then the same byte for byte as the previous commit's on the
  seven settings of section 18, and so are the records of an enlightened
  century. The Python model has none of this, so `scripts/parity.py` turns
  it off.
- **Centuries** (100,000 people at the start; the last ten years' means;
  people at the end):

| Start, seed | | Births per 1,000 | Children a woman | Deaths | People | Real wage | Real output a head | Woods left |
|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 44.6 | | 49.6 | 116,476 | 1.84 | 19.8 | 75% |
| | planning | 44.2 | 5.5 | 48.0 | 117,888 | 1.95 | 19.6 | 75% |
| 1300, 1 | before | 47.6 | | 46.0 | 122,435 | 2.84 | 22.9 | 78% |
| | planning | 46.8 | 5.8 | 45.5 | 121,964 | 2.86 | 23.0 | 78% |
| enlightened, 42 | before | 39.1 | 5.1 | 22.9 | 595,099 | 7.99 | 65.3 | 6% |
| | planning | 28.8 | 3.5 | 22.6 | 375,865 | 10.18 | 76.8 | 13% |
| enlightened, 1 | before | 38.4 | 4.9 | 23.3 | 598,914 | 7.53 | 76.9 | 7% |
| | planning | 28.6 | 3.4 | 22.7 | 374,553 | 10.49 | 82.7 | 14% |

  - *The region grows from within by 0.6% a year at the end,* not 1.6%. It
    ends with 37% fewer people, and pay buys 27 to 39% more. Techniques
    are a little behind (5.4 and 5.6 against 5.5 and 5.9): fewer people
    find fewer better ways.
  - *There are fewer children and more old people:* 31% under working age
    instead of 38%, 7% past it instead of 5%.
  - *A century from 1300 hardly changes:* at its end 5 couples in a
    hundred plan.
- **Reading does most of it, children living the rest.** With deaths kept
  as in 1300 (`short-lives`) planning still takes 1.2 births off each
  woman by the end of an enlightened century (4.9 to 3.6 or 3.7); with the
  longer lives, 1.5 or 1.6. So that more children live adds about a
  quarter to what planning does.
- **Against England** (as remembered, but for the last): births ran in the
  mid-thirties per 1,000 through the 1870s and were 27 to 29 in the 1900s;
  the Cambridge Group for the History of Population puts children a woman
  at 4.5 in 1881 and 3 in 1911. The enlightened century ends between the
  two. *But the fall comes too early:* from 1750 the model's births fall
  at once (4.1 children a woman after 25 years, 3.7 after 55), and
  England's began only when nearly all could read. There the habit also
  had to spread from couple to couple, which is left out.
- **It matters little how old is too old:** with `done_by` 40 the
  enlightened century (seed 42) ends at 30.1 births per 1,000 and 3.6
  children a woman, and with no such age at 30.8 and 3.8.
- **Ten years hardly change** (100,000 people, 6 seeds): 97,012 people at
  the end against 97,186, births 44.7 per 1,000 a year against 44.8,
  deaths 48.6 against 48.5, and the same grain price.
- **The pages with the new engine** (this step's and section 25's):
  - *A drought across a million:* deaths over two years 133,652 against
    93,757 without it; the region eats 84% of its need in its hungriest
    month, the towns 33%; the towns' 133,237 people fall to 54,522; after
    ten years there are 939,318 people against 1,015,478.
  - *On crowded land* (`--size 100k --start crowded`, 150,918 people): 26,491 deaths
    over two years against 18,114, 71% fed in the hungriest month, the
    towns 44%.
  - *Growth from 1300* is the two centuries of the table with seed 42.
- **Limits:** reading and openness are a place's, not a family's, so the
  rich do not start first, as they did. A couple count the children at
  home, not those who married and left. Nobody weighs what a child costs
  to raise or brings in.
- **Chosen, not measured:** the 2.5, the 35 and the fifth.
- **Checks:** the Rust tests (251) and the Python tests (312) pass, the
  full sanity check passes whole (3,054 runs), village parity with Python
  holds, and the stress test flags 3 of 67 scenarios, as before.
- **Checked by tests:** couples plan where they read and new ways are
  welcome; one who plan want no more once enough of their children live,
  and past `done_by` one is enough, but not none; one who lose a child try
  again; a wife's brothers and her mother-in-law are not her children;
  births among planners go to families with few; a woman's children are
  counted over the ages she can have them; off, nobody plans; and over
  forty years births fall in an open, reading region while they hardly do
  from 1300, with every invariant holding.
- **Next, if wanted:** new villages on empty land; salt and other goods
  bought from beyond the region; and planning that spreads from couple to
  couple.

### 27. Salt from beyond the border (built)

"Let regions buy salt from outside": a region sold cloth, iron and lead to
the world beyond its border towns but could buy only grain there. When its
own salt boilers died or fled, salt grew dear for a year or two and families
went without (section 25).

- **What it does** (`crafts.imports`): merchants bring salt in at the border
  towns for 0.3 rations' worth, which moves with the world's grain price,
  plus the cost of the voyage and of the road from there.
  - Each place buys from its own region's boilers or from beyond, whichever
    comes cheaper, so far as it does.
  - *What the boilers cannot fill, merchants fetch from beyond* for whoever
    has the coins. Without this half of the rule families got only 25 to 44%
    of their salt after a plague even with imports, for merchants stood by
    until the boilers' price had climbed.
  - Orders still go to the boilers, so their price rises, more people take
    up boiling, and the region goes back to its own salt.
  - The coins leave through the border, as those paid for grain do.
- **Measured:** `crafts_bought` (coins paid beyond for salt a month) and
  `staples_from_beyond` (its share of the salt sold); the viewer draws
  "Salt from beyond".
- **Off:** the start `own-salt` (or `--set crafts.imports=[]`). The monthly
  records and places (but for the new columns) and the whole log are then
  the same byte for byte as the previous commit's on the seven settings of
  section 18. The Python model has no salt, so parity needs nothing.
- **Centuries** (100,000 people at the start; the whole century, but for
  people at the end):

| Start, seed | | Salt, mean | dearest | Salt got, of need | worst month | Months under 70% | From beyond | most in a year | People |
|---|---|---|---|---|---|---|---|---|---|
| 1300, 42 | before | 0.31 | 1.55 | 82.5% | 25% | 179 | | | 117,888 |
| | imports | 0.28 | 0.97 | 84.9% | 44% | 127 | 3.1% | 46% | 119,203 |
| 1300, 1 | before | 0.27 | 1.09 | 84.6% | 29% | 147 | | | 121,964 |
| | imports | 0.26 | 0.92 | 86.5% | 39% | 94 | 2.7% | 58% | 118,687 |
| enlightened, 42 | before | 0.49 | 1.76 | 96.6% | 41% | 31 | | | 375,865 |
| | imports | 0.49 | 0.90 | 97.1% | 61% | 20 | 1.4% | 28% | 375,527 |
| enlightened, 1 | before | 0.49 | 1.53 | 96.8% | 40% | 24 | | | 374,553 |
| | imports | 0.49 | 0.84 | 97.3% | 56% | 15 | 1.2% | 39% | 375,024 |

  - *It is a safety net, not a trade:* 1 to 3% of a century's salt, but a
    quarter to over half of it in the worst year. It costs 0 to 2 coins per
    1,000 people a month, against 57 to 81 earned by crafts sold.
  - Salt no longer doubles in price or more after an epidemic. People, pay
    and coins end about where they did.
- **The sanity check has its old limit back.** Section 25 let the most a good
  may cost rise with pay, because of salt; a good more than twenty times its
  first price is a fault again, however rich the region. None of 12
  centuries is flagged (seven `enlightened`, four from 1300, one from
  1750). Without imports one of six enlightened ones still is (seed 9, for 9
  months).
- **Tried and dropped: buying pots too.** Pots are a thing people buy more of
  the richer they are, so a region growing rich bought them by the cartload
  and paid with its coins: enlightened centuries ended with 12 to 17 coins a
  head instead of 36, and pay that bought 4.3 to 6.0 instead of 10.4. Salt is
  a small, steady need. Letting a region buy whatever is cheaper needs
  something it can sell more of when it runs short of coins, or prices that
  fall faster than the model's do.
- **What it does not cure:** the 15% of its salt the region from 1300 still
  goes without, and the 3% of the enlightened one, are families with no
  coins at all in that month.
- **Chosen, not measured:** the 0.3, set as remembered of medieval salt and
  grain prices so that the region's own salt is usually the cheaper. The
  supply beyond is without limit; England's from the Bay failed in wars.
- **Ten years hardly change** (100,000 people, 6 seeds): 97,044 people at
  the end against 97,012, 48.5 deaths per 1,000 a year against 48.6, and
  the same prices and real wage.
- **Checks:** the Rust tests (253) and the Python tests (312) pass; the
  full sanity check passes whole under the restored limit (3,054 runs), as
  does Python's quick one (753); village parity with Python holds; and the
  stress test flags 3 of 67 scenarios, as before.
- **Checked by tests:** merchants bring salt from beyond only where it comes
  cheaper than the region's own; when the springs run dry they fetch the
  rest for whoever has the coins; and a region whose springs fail lives on
  salt from beyond, while without it people go short, with every invariant
  holding.

### 28. New villages on empty land (built)

"Then add new villages": the 250 places a region of 100,000 began with were
all it ever had. An enlightened century put 375,000 people on fields meant for
100,000 and wore the soil out, with gaps of woods and heath between its
villages.

- **Where** (`settling.rs`; its settings are `SettlingConfig`): wherever the
  map has room for a village 2 km from every other place there is a site, the
  widest gap first, up to a quarter as many as there are villages (60 for
  240). Its ground, cleared, makes half an ordinary village's farmland. The sites come from the map alone, so every
  run on a map has the same ones under the same names ("Newland 1" is the
  widest gap), whichever it settles and when.
- **When:** each October, a site may be opened if the villages within 10 km
  are more crowded than usual: a chance of 5% a year where they hold twice
  the people their land usually does, none where there is land to spare.
- **Who:** fifteen families from those villages, the nearer the likelier.
  They work on the land but hold less than half the usual share of it, owe
  nobody, have two grown workers and six months' food or the coins for it,
  and would live at least a fifth better on a holding there than on a farm
  hand's pay at home. If there are not fifteen, nobody goes.
- **What they do there:** they bring their stores, coins, animals and tools
  and take up a plot each. Every farm worker then clears a fifth of a plot a
  year for the families with least, until no waste is left. The place has a
  path to its nearest neighbour, a market, prices, woods, a wage and all
  else a village has; people marry, die, come and go as elsewhere. A village
  that has died out is settled again in the same way, on its old fields.
- **How it is built:** a place is added to the running world when it is
  founded (`World::add_place`), so *a run is the same month for month as
  without new villages until the first is founded.* From then on whatever is
  drawn place by place (events, what they do, better ways of working) is
  drawn for a new village from luck of its own, set by its site and the
  month, and for the old places from the same streams as ever. Without that,
  one village more in one run of a what-if would have given the two runs
  different plagues, raids and fires from that month on, everywhere. Tried on
  an enlightened region over twenty years, with and without a drought in
  month 4 and its sites opened twenty times as fast: the two runs found 43
  and 35 villages, and all 1,007 plagues, outbreaks, raids, fires and passing
  armies that the log of the one names at an old place are in the other's.
  Listings by place (`places`, `places.csv`, the page) always have the old
  places and then every site, so a column is the same place in every run.
- **Measured:** `new_villages` (lived in now), `new_village_people` and
  `farmland`. The chronicle tells of each founding and where most of its
  people came from. On the page a new village joins the map, ringed, when it
  is founded; its panel says when that was; and two charts count the
  villages and their people, a third the land they cleared.
- **Off:** the start `no-new-villages` (or `--set settling.enabled=false`).
  The monthly records and places (but for the new columns) and the whole log
  are then the same byte for byte as the previous commit's on the seven
  settings of section 18. Parity with Python is checked with it off.
- **Centuries** (100,000 people at the start, 4 seeds each: 42, 1, 0, 5;
  means, "last" being the last ten years):

| Start | | People at the end | Real wage | last | Grain | Soil at the end | Deaths per 1,000 | Landless |
|---|---|---|---|---|---|---|---|---|
| 1300 | before | 128,354 | 1.93 | 2.60 | 1.48 | 0.98 | 47.6 | 29% |
| | new villages | 128,241 | 1.93 | 2.57 | 1.48 | 0.98 | 47.6 | 29% |
| enlightened | before | 378,645 | 5.72 | 10.2 | 0.89 | 0.63 | 24.7 | 21% |
| | new villages | 384,799 | 6.01 | 10.7 | 0.87 | 0.66 | 24.6 | 21% |

  - *From 1300 the land is hardly short, and hardly anyone goes:* the first
    village comes between year 43 and year 81, and there are 2 to 14 after a
    century, with about 1% of the people at most. Nothing else moves beyond
    chance.
  - *In an enlightened century all the empty land fills:* the first village
    comes between year 6 and year 15, and 58 to 60 of the 60 sites are
    settled by the end, with 27,000 to 30,000 people (7 to 8%) on 12% more
    farmland. Pay buys 5% more (4 to 7% in each of the four seeds) and the
    soil is a little less worn.
  - *It eases the crowding, it does not end it.* There are 12% more fields
    for almost four times the people, and there are as many landless as
    before.
  - *The size of a site matters most:* with whole villages' worth of land
    instead of half (`--set settling.size=1`, seed 42) an enlightened century
    ends with 388,600 people and pay in the last ten years that buys 11.5,
    against 384,600 and 10.8, and 375,500 and 10.3 without new villages.
- **Tried first: only families with no land at all, weighing a holding against
  the ordinary wage at home.** One village was founded in a century from
  1300 and none in an enlightened one: by its fortieth year only some 300
  landless families were left in the villages (the rest live in the towns),
  and the ordinary wage, trades included, bought three to four times what a
  holding would give. Those who go now are farmers with too little land,
  who weigh it against a farm hand's pay.
- **Ten years hardly change:** in a region of 100,000 nobody founds a village
  in the first ten years of any of six seeds from 1300, so nothing changes at
  all. On crowded land a few do: four villages in the run without the
  drought and one with it, that one at the same site and in the same quarter
  in both.
- **The three pages, remade** (seed 42): *Growth From 1300* ends with 116,894
  people and 4 new villages as in 1300, and with 384,591 and all 60 where the
  start is enlightened, the first in year 6. *Drought Across a Million* ends
  with 1,015,143 people without the drought and 938,618 with it, where one
  village is founded, in the tenth year. *Drought on Crowded Land* ends with
  121,957 and 109,306. Each is free of errors in the browser, wide, dark and
  on a phone, and the century page takes 12 ms a step.
- **Why the luck is kept apart:** in the first version a new village shifted
  everyone's luck, and coal seemed to make pay buy more in only three of six
  seeds of the region of 20 villages (40 years from 1750). That was two runs
  with different plagues, not coal. With luck of their own for new villages
  it does so in all six: 1.79 against 1.44 without coal, in the last ten
  years (1.69 against 1.38 where nobody founds villages).
- **What it leaves out:** the villages there were at the start do not clear
  their own waste; no new towns or roads appear, only paths; new villages pay
  the state's tax, but their lord has no land, labour days or rent there; and
  clearing takes no hands from other work.
- **Chosen, not measured:** all the numbers above. The clearing rate is
  reckoned from an acre of wood being about a month's work for one; that the
  land left was poorer or less, that settlers were short of land and that
  founding slowed as the best was taken are as remembered of medieval
  England, without sources looked up.
- **Checks:** the Rust tests (266) and the Python tests (312) pass; the full
  sanity check passes whole (3,054 runs), as does Python's quick one (753);
  village parity with Python holds; and the stress test flags 3 of 67
  scenarios, as before.
- **Checked by tests:** a map has the same sites in every run, each well away
  from the rest; nobody opens a site where there is land to spare; a run is
  the same until its first village is founded; two runs that found different
  villages still meet the same events in every old place; only farming
  families short of land, free of debt and near by set out, and none for a
  life no better; founding moves people and all they own and makes nothing
  but fields; a new village clears its land over twelve years with every
  invariant holding each month; one that died out is settled again on its old
  fields; every run lists its places alike, and so does a page of two runs of
  which only one founds villages; and off, nobody goes.
- **Next, if wanted:** old villages clearing their own waste; new market
  towns where new villages cluster; and rents on new land, which paid for
  much of the founding.

### 29. New market towns (built)

"Market towns": a region of 100,000 kept the ten towns it began with, though
an enlightened century puts almost four times the people around them, and
sixty new villages between them.

- **Where** (`new_towns.rs`; its settings are `NewTownsConfig`): beside a
  village at least 8 km from every other town, one site after another
  wherever a town would be the nearest market for the most land: 14 sites in
  a region of 100,000. Like those for villages they come from the map alone,
  under the same names in every run ("Newmarket 1" would serve the most),
  and are listed after them.
- **When:** each October, a site may be opened if a town there would be the
  nearest market for as many country people as a town serves where the land
  holds its usual number (8,900 here): a chance of 5% a year then, and 10%
  with twice as many. People on new villages' land count like any others.
- **Who:** sixty families from the villages it will serve and the towns that
  served them, the nearer the likelier. They work at a craft or hold less
  than half the usual share of land, owe nobody, have two grown workers and
  three months' food or the coins for it, and live no better at home than
  people do in the market town they know.
- **What moves:** the families with their coins and stores, the tools, coins
  and supplies they worked with, and the grain dealers who bought from those
  villages, with the coins they did it with and some of their grain. Land
  and animals stay behind. From then on it is a town like the others: no
  fields, better craftsmen, foul water, dealers, harvest hands for the
  villages around, and people moving in from the country. The moneylenders
  stayed in the old town and went on lending as before, until section 30.
- **A new town adds a way and closes none.** The first version did close
  some, and made everyone poorer: real wages were 3 to 7% lower in the last
  ten years in each of four seeds. Three rules had been written for a map
  that never changes:
  - a village heard of better ways of working only in its own market area,
    so a new town cut it off from the places it had learned from;
  - iron, salt, pots and coal reached a village only through its own market
    town, so they paid for one more leg;
  - each town had routes to its six nearest towns, so a new neighbour pushed
    a farther one off the list, and news and goods took more steps
    everywhere.

  Now the old towns keep their routes to each other, and a village still
  hears the news of the town it used to go to and buys what comes from there
  if that is cheaper (`Geography.went_to`). A test checks it place by place,
  for news and for each of these goods.
- **Measured:** `new_towns` (lived in now) and `new_town_people`. The
  chronicle tells of each founding, how many villages trade there and where
  most of its people came from. On the page a new town joins the map as a
  hollow square with its name; a village's panel names the market it goes to
  in the quarter shown; and two charts count the towns and their people. On
  a page of a big region, shown by market town, a new town is counted with
  the one its country went to before.
- **Off:** the start `no-new-towns` (or `--set new_towns.enabled=false`). The
  monthly records and places (but for the new columns) and the whole log are
  then the same byte for byte as the previous commit's on the seven settings
  of section 18. With it on, a run is the same until its first town is
  founded. Parity with Python is checked with it off.
- **How far chance alone goes.** A century is not steady under small
  changes: with one price setting changed by a millionth, the same four
  seeds end up with pay that buys 1 to 2% more or less over the last sixty
  years, and up to 7% in a single decade. So a mean over four seeds shows
  nothing smaller than about 1 or 2%.
- **Centuries** (100,000 people at the start, 4 seeds each: 42, 1, 0, 5;
  means, "last" being the last ten years):

| Start | | People at the end | Real wage | last | Grain | Soil at the end | Deaths per 1,000 | Landless |
|---|---|---|---|---|---|---|---|---|
| enlightened | before | 384,799 | 6.01 | 10.7 | 0.87 | 0.66 | 24.6 | 21% |
| | new towns | 384,069 | 6.00 | 10.7 | 0.87 | 0.66 | 24.6 | 21% |

  - *From 1300 nobody founds a town in any of the four seeds*, and every
    month is the same as before: the country never fills up enough for one
    more.
  - *In an enlightened century 4 to 8 are founded*, the first between year
    27 and year 35 and two in three of them from year 74 on. At the end 6,000 to
    12,000 people live in them, 2 to 3% of the region.
  - *The region as a whole is neither richer nor poorer* than chance would
    make it: pay buys 0.3% less over the century, and -3.2 to +1.5% in the
    last ten years, seed by seed.
  - *What moves is who trades where.* Years 81 to 100 beside the same years
    without new towns, mean of the four seeds and their range:

| | Old towns | Villages that changed market | Other villages |
|---|---|---|---|
| People | -10% (-11 to -8) | -2% (-4 to -1) | 0% (0 to +1) |
| Price of cloth | +1% (-2 to +3) | -6% (-12 to -1) | 0% (-2 to +3) |
| A weaver's pay | +1% (-1 to +2) | -7% (-11 to -3) | 0% (-1 to +2) |
| A farm hand's pay | | +2% (0 to +4) | -1% (-2 to 0) |
| Cost of living | +2% (-1 to +5) | -2% (-4 to +1) | 0% (-1 to +2) |

    The new towns' people come mostly out of the old ones, whose dealers
    hold a ninth fewer coins. The villages that change market are
    5 km from it instead of 8 and lose 21 to 22% of a price to carting
    instead of 26%. The new town's weavers sell to them more cheaply, so
    their own weavers earn less.
- **Ten years do not change at all:** in a region of 100,000 nobody founds a
  town in the first ten years of any of six seeds from 1300.
- **Chosen, not measured:** the 8 km, the 5% a year, the sixty families and
  what each must have. Bracton, about 1250, held a market within 6 2/3 miles
  (10.7 km) of another unlawful, a third of a day's journey of twenty miles;
  Michael Reed, writing on Buckinghamshire's markets, finds little evidence
  of so clear a rule. The region's own
  towns lie as near as 9 km, and at 10.7 km its map has room for two sites
  only.
- **What it leaves out:** a new town has no fields of its own, nobody gives
  it up again if it fails (it may still empty), no village grows into a town
  by itself, and the lord who founds it neither pays for it nor draws its
  tolls. (It had no moneylenders either; sections 30 and 31 bring both.)
- **Checks:** the Rust tests (273) and the Python tests (312) pass; the full
  sanity check passes whole (3,054 runs), as does Python's quick one (753);
  village parity with Python holds; and the stress test flags 3 of 67
  scenarios, as before.
- **Checked by tests:** a map has the same sites for towns in every run, each
  a day's trade from the rest; nobody founds one where the towns there are
  serve well enough; craftsmen and families with little land found it with
  what they have and nothing is made or lost; a new town takes away no way to
  market, no news and no goods; a village founded the same autumn still finds
  its lenders; a run is the same until its first new town, and every
  invariant holds each month after; and off, a region keeps the towns it
  had.
- **Next, if wanted:** lenders of its own for a new town (section 30); old
  villages clearing their own waste; and rents and tolls, which paid for much
  of the founding.

### 30. Moneylenders in new market towns (built)

*The user's direction: "add moneylenders to new towns, then rents and tolls".
Branch `claude/rust-new-town-lenders`. Files: `finance.rs` (`Lenders::open`,
`put_in`), `new_towns.rs`, `world.rs`. Setting: `NewTownsConfig.lenders`.*

- **Who lends in a new town.** Two groups:
  - *The lenders who served its villages follow them*, as the grain dealers
    do. What each village owes and the land they took there stay as they are
    and are now theirs; they bring their purse in step with the people they
    served, and their capital in step with all they own.
  - *The richest fifth of the founders* put part of their coins into lending,
    as the richest townsfolk do at the start of a run
    (`FinanceConfig.capital_share`).
- **From then on** they are lenders like any others: they lend a quarter of
  their purse a month to the town and its villages, their rate follows what is
  asked of them, and they take land for bad debts.
- **New villages** borrow from the lenders of their nearest market, new towns
  included; before, always from an old town's.
- **Off:** the start `lenders-stay` (or `--set new_towns.lenders=false`). An
  enlightened century is then the same byte for byte as the previous
  commit's, and so are the records, places and log on the seven settings of
  section 18. With it on, a run is the same until its first town is founded.
- **Where people borrow, it moves a little lending and nothing else.**
  Crowded land, with five towns founded in the first years (made likelier
  for this test: `new_towns.opening=1`, `new_towns.serves=0.5`) and a drought
  after five; the five years from the drought on, mean of seeds 42, 1, 0, 5:

| | Lenders stay | Lenders in the new towns |
|---|---|---|
| Coins in lenders' purses | 11,200 | 17,900 (+60%) |
| Lent, coins a month | 101 | 108 (+7%; -10 to +41% by seed) |
| Interest a year | 24.9% | 24.8% |
| Owed by all families | 241,000 | 241,000 |
| Deaths a month | 525 | 522 |

  Town lenders hold only 3% of what people owe there; the rest is owed to
  neighbours.
- **In an enlightened century there is nobody to lend to** by the time most
  new towns are founded: in the four seeds nobody owes the town lenders
  anything after years 42 to 74, and a drought in year 76 changes that in
  none of them. The lenders' purses are three times as full in the last ten
  years (26,600 coins against 9,100), and the coins lie idle there.
- **Centuries** (as in section 29, four seeds): people at the end -0.3%, pay
  buys -0.2% over the century and +1.1% in the last ten years (-0.4 to +2.1%
  by seed), all within what chance does. The new towns end with 12% more
  people (+3 to +29%), in 7.0 towns instead of 6.25: the same sign in all
  four, but we have not found a cause and it may be chance. From 1300 no
  town is founded, so nothing changes.
- **What it leaves out:** the lenders' capital does not grow with the people
  they serve, and lenders with nobody to lend to do not turn to trade, land or
  building, so their coins only lie there. That was so in the old towns too;
  more lenders make it show more.
- **Checks:** the Rust tests (275) and the Python tests (312) pass; the full
  sanity check passes whole (3,054 runs), as does Python's quick one (753);
  village parity with Python holds; and the stress test flags 3 of 67
  scenarios, as before.
- **Checked by tests:** the lenders who served its villages follow them to a
  new town, with the debts and the land, and no coin is made or lost; a
  village founded later borrows from the new town beside it; villages and
  towns founded in the same autumn all find their lenders.

### 31. Rents and tolls (built)

*The user's direction: "add moneylenders to new towns, then rents and tolls".
Branch `claude/rust-rents-and-tolls`. Files: `dues.rs`, `settling.rs`,
`new_towns.rs`, `towns.rs`, `simulation.rs`. Settings: `DuesConfig`.*

Until now the lords who founded villages and towns paid nothing for them and
took nothing. Now a founding is a venture: coins laid out, for rents and tolls
later.

- **What a lord lays out:** half a year's customary wage for each family he
  settles (`outlay_months`), paid to the settlers, who build the houses,
  roads, mill and market place. The lords of the villages they come from raise
  it between them from their purses, each in step with what he holds.
- **Whether he does.** Land sells for 15 years of its rent
  (`CreditConfig.years_purchase`), so he reckons a place is worth 15 years of
  its tolls and 10 of its rents, the first five years being free. He founds it
  if that covers the outlay and the lords around can raise it.
  - *A village's rent* he reckons on all the land the site has, at what land
    is worth in the villages around.
  - *A town's* he reckons on as many townspeople for each villager as the
    region's towns have, and the toll on the grain its villages send now.
- **Rents**, each September after the harvest, once the first five years are
  past:
  - *A new village* pays a third of what the use of its land is worth a year.
    That is a tenth of the harvest once the seed is put by, beside the 11% or
    so that an old village's lord takes from his own fields and his tenants'
    labour days.
  - *A new town* pays 0.3 months of the customary wage a family, for the plot
    its house stands on.
  - Both are paid in coins. A family keeps what it needs for food and
    firewood, and those without the coins pay in grain. What they can't pay is
    let go, and all of it in a famine.
- **Tolls:** the lord of a new town takes 1% of the price of whatever is
  carted between it and its villages, from the first day. Dealers pay it on
  grain and makers on what they sell, so goods go only where they fetch that
  much more. Trade between towns passes free, as burgesses' did.
- **What follows from it.** Settlers weigh the rent before they go, a new
  village draws fewer newcomers once its free years are over, and what the
  lords take they spend as other lords do, a quarter of their purse a month,
  mostly in their market town. Rent grain goes to the lord's barn.
- **The old places pay as they did.** Their lords take their share of the
  harvest, and what the old towns pay is in the prices and wages a run starts
  with. So a run is the same, to the last bit, until the first October in
  which a place is founded, or would have been for nothing.
- **Measured:** `laid_out`, `new_rents`, `new_rent_grain` and `tolls`. The
  page has a group of charts for them, and the chronicle says what each place
  cost.
- **Off:** the start `no-dues` (or `--set dues.enabled=false`). The records
  (but for the new columns), the places and the log are then the same byte for
  byte as the previous commit's on the seven settings of section 18, and so
  are the records of an enlightened century (seed 42), foundings and all.
- **Centuries** (100,000 people at the start, seeds 42, 1, 0, 5; means, with
  the range by seed; "last" is the last ten years):

| Start | | New villages | People there | New towns | People there | Real wage | last | Lords' coins, last |
|---|---|---|---|---|---|---|---|---|
| 1300 | founded for nothing | 6.3 | 611 | 0 | 0 | 1.93 | 2.57 | 44,900 |
| | rents and tolls | 6.0 | 452 | 0 | 0 | 1.94 | 2.58 | 45,300 |
| enlightened | founded for nothing | 59.3 | 26,943 | 7.0 | 11,418 | 5.99 | 10.8 | 65,500 |
| | rents and tolls | 59.3 | 24,607 | 6.0 | 11,310 | 6.02 | 10.7 | 75,300 |

  - *The region is neither richer nor poorer* than chance would make it:
    people at the end -0.2% from 1300 and -0.4% enlightened, and pay buys
    +0.2% and +0.5% over the century.
  - *The new villages stay smaller:* 9% fewer people in an enlightened
    century (5 to 14%), for the rent they pay. From 1300 a quarter fewer, but
    there are so few that one seed has 10% more.
  - *Lords grow richer:* 15% more coins in their purses at the end of an
    enlightened century (13 to 18%).
  - *Founding pays handsomely.* In an enlightened century lords lay out
    31,000 coins and get back 28 times as much (26 to 31), more than they
    have laid out from year 24 to 34 on; in the last ten years rents bring in
    19,500 coins a year and tolls 5,700. From 1300 the first village comes
    in year 43 to 86 and costs some 220 coins. By year 100 the lords have
    back 0.7 to 6.4 times what they laid out. Real lords very likely made
    less: here a place costs them nothing more once it is founded.
  - *A town fewer, on average:* 6.0 instead of 7.0 (4 to 7 instead of 5 to
    8). The outlay may be why (see below), or chance: another version of this
    step, a hair different, had 6.5.
- **How much the outlay matters.** One seed (42), the same century with
  different outlays; new places after 100 years:

| Outlay a family | From 1300: villages | Enlightened: villages | Enlightened: towns |
|---|---|---|---|
| nothing (section 30) | 4 | 60 | 8 |
| half a year's wage | 5 | 60 | 8 |
| two years' wage | 5 | 60 | 1 |

  Villages are cheap enough to be founded at any of these. Towns are not,
  and what stops them is the coins, not the worth: told to reckon on a thousand
  years of rents, the lords still founded one town at two years' wages, in
  the same year. The lords of the twenty or so
  villages around can't raise it between them. The outlay is the number to
  look at first if new towns come out too many or too few.
- **Chosen, not measured:** the half year's wage, the five free years, the
  third of the land's worth and the 0.3 months for a town plot. That lords
  let new plots for a fixed money rent and lived from those, from tolls and
  from fairs is well attested
  ([Herefordshire](https://htt.herefordshire.gov.uk/herefordshires-past/the-medieval-period/towns/the-origin-of-towns),
  [Hemmeon, *Burgage Tenure in Mediaeval England*](https://historyofeconomicthought.mcmaster.ca/hemmeon/BurgageTenureMedievalEngland.pdf),
  [Ballard, *The English Borough in the Twelfth Century*](https://historyofeconomicthought.mcmaster.ca/ballard/EnglishBorough12c.pdf)),
  and so is burgesses' freedom from toll elsewhere. Tolls on record were a
  halfpenny on a cartload of corn and a farthing on a quarter that came by
  water ([Borough Market Privileges](https://www.british-history.ac.uk/node/43507)),
  under half a percent of its price. The 1% here also stands for stalls and
  pitching, and for other goods.
- **What it leaves out:** the old towns' lords ask no toll, so a new town
  charges what its old neighbours do not; no lord competes with another by
  asking less, nor changes his rents once set; he keeps no bailiff, and the
  mill and the market place need no upkeep; and nobody buys a town's freedom
  from him.
- **Checks:** the Rust tests (285) and the Python tests (312) pass; the full
  sanity check passes whole (3,054 runs), as does Python's quick one (753);
  village parity with Python holds; and the stress test flags 3 of 67
  scenarios, as before.
- **Checked by tests:** the lords around raise what a place costs, each in
  step with their purse; a place is worth as many years of its dues as land
  sells for; nobody founds one they can't pay for or that isn't worth it;
  what is laid out pays the settlers, and no coin is made; a village pays once
  its first years are past, in coins, then in grain, and not in a famine; a
  toll is asked at a new town's gate and nowhere else, and comes out of what
  the seller gets; a run is the same to the last bit while nobody
  founds a place; and off, lords pay and take nothing.
- **Next, if wanted:** old villages clearing their own waste; tolls and rents
  in the old towns too; and lenders and lords who put idle coins into trade,
  land or building.
