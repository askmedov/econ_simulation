# Settlements that grow, build and govern themselves: a design

Status: **a design, nothing built.** Written December 2026.

- **Decided** marks what the user has settled. The rest is proposed, and open
  to change.
- Every number is a starting guess to calibrate, except those said to be
  measured (section 11).
- The people are designed and built apart from this, in `econ_agent_design.md`
  and the crate `rust/econ-agents`, on the branch
  `claude/intelligent-fermat-k95cmd`. "The agents" below means them.

## 1. The idea

People live somewhere, and that place has a life of its own. It may begin as
one house by the road that sells ale to travellers. If enough people pass and
settle, it becomes a village, then a town that others come to for its market,
and now and then a great city. It can also shrink, and be left empty.

A settlement houses its people, builds what they lack, and is run by some of
them: a council whose only care is life in their own place.

**Decided:**

1. Settlements come in kinds, from a **roadside house** with a tavern through
   **village** and **town** to **major city**.
2. They **house the people** who live there.
3. They **grow by building:** houses, infrastructure, entertainment and so on.
4. They have **councils staffed by the agents** themselves.
5. A council works to improve life **locally, and only locally.** It isn't
   concerned with other settlements.
6. This work covers the settlements. The people are another session's work.

## 2. The kinds

| Kind | People, about | Lives off | Has to have | Run by |
|---|---|---|---|---|
| Roadside house | Up to 30 | Travellers | A tavern | Its keeper |
| Hamlet (added) | 30 to 200 | Land | A well | An elder |
| Village | 200 to 1,500 | Land, a few crafts | Wells, a church or green | A council of 5 |
| Town | 1,500 to 15,000 | A market others come to | Market place, paved streets | A council of 12 |
| Major city | Over 15,000 | Many towns' custom, and government | Walls, a hospital, one great work | A council of 24 |

- **A kind is earned.** A settlement moves up once it has had the people *and*
  the buildings for a year. People without a market are only a big village.
- **It can be lost.** It moves down after five years with less than two thirds
  of the people it takes. Buildings nobody keeps up fall down.
- **What a kind changes:** what may be built there, how it is run, and what it
  is called. Nothing else is tied to it. A town doesn't pay better because it
  is a town, but because of its market.

## 3. Why some grow and most don't

Growth needs a reason, or every village would become a city. A settlement can
only keep as many as it has a living for:

| Living | How much of it there is |
|---|---|
| **Land** | The fields within an hour's walk. Past that number of farmers, each earns less |
| **Crafts for the place itself** | 1 job for every 25 people living there (smith, baker, alewife) |
| **Crafts for the market area** | 1 job for every 18 people whose nearest market this is |
| **Fine crafts and trade** | 1 job for every 63 people in the towns that look to this city |
| **The road** | A keeper's job for so many travellers passing |
| **The purse** | Those the council pays: builders, healer, teacher, watchmen |

Together the three kinds of crafts employ 17% of workers, as the agents' test
country does now. Where they sit is what differs:

- A town with 24 villages around it has about 900 craft jobs, a living for
  1,350 people beside its farmers.
- In a country of a million, one city would have about 16,000 fine craft jobs,
  a living for some 24,000 people. A country has few cities because each needs
  so many people around it.

**Size also costs,** and this is what councils are up against:

| People | Illness about | With wells, drains and a hospital | Food dearer by |
|---|---|---|---|
| 500 | 1.0 | 0.9 (wells only) | 0% |
| 2,500 | 1.35 | 0.87 | 9% |
| 20,000 | 1.8 | 1.17 | 21% |
| 80,000 | 2.1 | 1.36 | 29% |

In the trial deaths passed births once illness was half as high again as usual
(44 against 42 per 1,000 a year). So a badly run city eats people and lives on
newcomers, as cities around 1300 did. A well-run one about holds its own.

## 4. What can be built

Costs are in **a worker's quarter**, about 200 farthings. Everything wears by
5% of its cost a year and must be kept up. Everything here changes something
the people already feel; what would only be decoration is left out.

| | Cost | From | What it does |
|---|---|---|---|
| **Homes** | | | |
| A home | 1 | Any | Room for a family. The couple pay, as they do now |
| A new street | 5 | Hamlet | Plots for 20 homes |
| **Infrastructure** | | | |
| Well, one for 150 people | 4 | Any | Illness down 10% once all have one |
| Road to a neighbour | 30 | Village | Goods and food cheaper, more travellers |
| Bridge | 60 | Village | Brings the road here, not elsewhere |
| Mill | 40 | Village | Food 3% cheaper |
| Granary, and what fills it | 15 | Village | A bad year raises food prices half as much |
| Market place | 25 | Village | Those nearest come here to trade |
| Drains and paved streets | 1 for 10 people | Town | Illness down 20% |
| **Care and learning** | | | |
| Healer's house | 8 | Village | Work for a healer |
| School | 10 | Village | Work for a teacher, 20 seats |
| Almshouse | 10 | Village | Food for those who can't buy it |
| Hospital | 1 for 20 people | Town | Illness down 10%, room for more patients |
| **Entertainment** | | | |
| Tavern | 4 | Any | A day's rest is worth more |
| Green, games and feast days | 1 | Hamlet | The same, a little |
| Church | 100 | Village | The same, and grief passes sooner |
| Yearly fair | 5 a year | Village | The same, brings travellers; also illness |
| Bathhouse, playhouse | 30 to 40 | Town | A day's rest is worth more |
| **Safety** | | | |
| Watch, 1 for 500 people | Their pay | Town | Less theft, fires caught early |
| Walls | 750 round 2,500 people, 2,100 round 20,000 | Town | Safety in war; growth inside gets crowded |
| **Great works** | | | |
| Cathedral, university, great hall | 1,000 to 5,000 | City | Fame, travellers, work for decades |

- **Who builds:** homes, taverns, mills and workshops are private. Somebody
  pays for them because they will use or earn from them. The rest is the
  council's.
- **Building takes hands.** It is done by the place's own craftsmen, so only so
  much can go up in a year. For now builders and innkeepers count as crafts.
- **Great works outlast their builders.** A cathedral is begun by one council
  and finished, or abandoned, by its grandchildren.

## 5. The purse

Coins come in from a levy on pay (0 to 10%, set by the council), and later from
tolls and market dues. They go out on upkeep first, then on people the council
pays, then on new works, then on relief.

From the trial's earnings (125 to 131 farthings a head each quarter):

| | People | A levy of 2% raises, a year | A levy of 5% |
|---|---|---|---|
| Village | 530 | 27 workers' quarters | 66 |
| Town | 2,700 | 140 | 350 |
| City | 20,000 | 1,050 | 2,600 |

So a 2% levy keeps up buildings worth about **one worker's quarter a head**, and
5% about two and a half. Everything a village might want from the table comes to
about 230, under half a unit a head: within reach in ten to fifteen years. A
cathedral takes a city's whole 2% levy for five years, or a fifth of it for 25.

Every coin is in one of three hands: people's, a purse's, or the world outside.
They must add up every quarter, as the agents' coins do now.

## 6. The council

**Who sits.** Grown people of 25 or more who have lived there for five years.
Each spring, those who want to serve (the ambitious and the attached) come
forward, and the neighbours choose. Standing, schooling and years in the place
count for a candidate, and so does how life went under those who sat before.
They are real people of the simulation: they age, fall ill, move and die in
office.

**How it decides.** Nobody decides for a group, so there is no "council mind".
Each quarter:

1. Each councillor looks at what the place lacks and what the purse allows.
2. Each scores the possible works: **how much better would life here be, for
   its cost, over the years I care about?**
3. Each puts forward their best one. They vote, and the work with most votes
   is begun if more than half back it. One large work at a time.

**Who sits changes what gets built,** through traits the agents already have:

| A councillor who is | Leans to |
|---|---|
| Patient | Drains, schools, a cathedral |
| Impatient | Relief, a fair, a lower levy |
| Cautious | Granary, walls, coins in hand |
| Thrifty | Low levy, upkeep, nothing grand |
| Ambitious | Great works, and becoming a town |
| Schooled | Judges well what a work will bring; the others can be 30% out |
| A farmer, a craftsman | Mill and road; market place |

Four fifths of their score is for the place, one fifth for their own home. That
is enough for a council of craftsmen to build a market before a mill, without
anybody being a villain.

**Locally only.** A councillor sees the numbers of their own place and scores
only the lives of those who live there. What it does to neighbours never enters.
So these should appear by themselves, with no rule for them:

- A town draws the craftsmen away from the next one.
- A toll on the bridge pays for the town's drains and makes grain dearer
  upriver.
- In a famine or plague the gates are shut to strangers.
- A full granary isn't shared with a hungry neighbour.

**What keeps a council honest:** its members pay the levy and drink from the
same well; they can be voted out; and people can leave (section 11: a levy of
10% with nothing in return cost villages 8% of their people in ten years).

### What a council should aim at

This needs care. **It can't be how satisfied people say they are.** The agents
judge security, family, standing and rest half against their own past and half
against their neighbours. What everybody gets is soon taken for granted. In the
trial:

- A **better tavern** pleases at once, half as much after three quarters, and
  not at all after four years. Closing it again hurts for longer than that.
- A **10% levy with nothing in return** costs almost no satisfaction (0.0002).
  A council steering by it could take everything and see no harm.

**Proposed:** councils aim at **what life in the place offers**: the same parts,
in the same weights, before people get used to them, and counting lives saved.
On that measure the levy shows over ten times as strongly, homes nine times, and
the tavern lasts.

How satisfied people *feel* still matters, but at the election. Neighbours vote
by it. So they thank a council for what is new, forget what is old, and don't
forgive a loss for years. That should make councils readier to build than to
close anything, and to put off raising the levy until they must.

## 7. How settlements begin and end

| Begins | Where | How |
|---|---|---|
| Roadside house | On a busy road, a day's walk from the next bed | Somebody with coins to spare opens a tavern |
| Hamlet | On empty land near a full village | Those with no home or land to be had clear new fields |
| Village or town | From one of these | By growing. A market place needs enough people nearer to it than to any other |

- **Ends:** when the last people leave. Homes fall down in a few years, a church
  stands for a century. The site stays on the map as a ruin, and is cheaper to
  settle again.
- **Tested:** in the trial, empty sites with a few homes to be had filled up by
  themselves. With three homes they stayed at 5 people, a roadside house. Where
  homes could be added, they reached 43 people in ten years and 110 in forty.

## 8. More ideas

My pick of what adds most for its cost comes first.

| Idea | What it adds | When |
|---|---|---|
| **A chronicle for each place** | "1312: Alice, a weaver's widow, opened an inn at the ford. 1340: a market. 1349: half died." People have names and dates, so this is nearly free | Early |
| **Known for something** | A place with many weavers gets better at weaving, and draws more. Towns stop being alike | Early |
| **Fire** | Crowded wooden towns burn. Afterwards the council chooses: cheap again, or stone | Middle |
| **Shutting the gates** | In a plague: fewer die, trade stops. A real dilemma for a council | Middle |
| **Trust in the council** | Falls when the levy rises and nothing comes of it. Very low: riot, and a new council | Middle |
| **Borrowing** | A council borrows from its rich to build now. Their children collect | Middle |
| **Quarters of a city** | Rich and poor quarters, each with its own well, illness and voice on the council | With cities |
| **Rivalry** | A town that sees a neighbour's cathedral wants one. This bends "locally only", so it is a question for you | Later |
| **Pilgrims and students** | A shrine or university gives a poor site a living | Later |
| **Lords and charters** | The land has an owner; a town buys its freedom | Later |

## 9. How it joins the agents

The agents see the world only through what is handed in for each place, and give
back only what they did. Today a stand-in fills that in with fixed numbers.
**The settlement takes the stand-in's place for all that is local.** What isn't
(what grain and cloth cost in the country) still comes from outside.

It would be a crate of its own, `rust/econ-settlements`, which uses the agents'
and leaves it as it is, but for the few small things listed below.

**Works with the agents as they are:**

| Settlement | Handed in as |
|---|---|
| Homes, streets | Homes to be had |
| Land, market, purse: jobs | Openings and pay by trade |
| Wells, drains, crowding | Illness about |
| Roads, mill, granary | Prices |
| Healer, hospital, school | Room and fees; the council pays the difference |
| Levy | Pay after the levy |
| Who sits on the council | Read from the people of the place |

**Would need something small from the agents' session:**

| Needed | Why | By step |
|---|---|---|
| Found a country from a list of sizes, empty sites included | Now it makes only villages of 300 to 700 and towns of 2,500. (Step 1 can begin with those) | 1 |
| How much a day's rest gives, by place | Entertainment. One number a place; no new field in a person | 4 |
| How safe a place is | Watch, walls, fire | 4 |
| Movers hear of health, healers, rest and safety, not only pay, prices and homes | In the trial 30% less illness drew nobody | 4 |
| Where places lie, handed in | Now a square grid. Roads and rivers need a real map | 5 |

Two limits to know of: one place holds at most 65,536 homes, about 220,000
people, so quarters aren't needed for size until then; and the agents' tables
have room for three more trades, should builders, innkeepers and officials get
their own.

## 10. Keeping it fast

The agents take 115 billionths of a second for one person's quarter. A
settlement's own work is done once a place, not once a person, and just after
its people were gone over, while they are still at hand. A council of 5 weighing
a dozen works makes 60 small sums, for 500 people.

**The aim is under 5% on top of the agents' time.** That is an estimate, to be
measured at every step. Since a council reads only its own place, places can be
shared out among cores and give the same result on any number of them.

## 11. What the trial showed (December 2026)

Throwaway code around the agents' real crate (as of step 5), 100,000 people. For
the first table: 20 years as usual, then 20 with the change in every place;
averages of years 16 to 20 over 5 runs. "Offered" is worked out from the averages
of the parts.

| Change everywhere | Satisfaction felt | What life offers | People | Deaths per 1,000 |
|---|---|---|---|---|
| None | 0.4405 | 0.554 | 113,400 | 38.4 |
| Levy of 10%, nothing for it | -0.0002 | -0.0026 | 110,600 | 37.9 |
| Healer free, twice the healers | 0.0000 | +0.001 | 113,800 | 38.3 |
| Illness down 30% | +0.0037 | +0.0057 | 118,500 | 35.3 |
| Illness up by half | -0.0064 | -0.0086 | 105,000 | 43.6 |
| Illness doubled | -0.0129 | -0.0178 | 96,800 | 48.9 |
| Food 10% cheaper | +0.0001 | +0.0023 | 115,200 | 38.5 |
| Homes for twice the households, not 1.3 times | +0.0003 | +0.0026 | 115,900 | 38.9 |
| No new homes | -0.0015 | -0.0137 | 98,400 | 32.9 |
| All the good ones, and a 3% levy | +0.0043 | +0.0099 | 123,700 | 36.2 |

**Rest made worth more** (as a tavern would, everywhere, for 30 quarters):
+0.0045 at once, +0.0021 after three quarters, +0.0006 after two years, nothing
after four. When taken away: -0.0045, and still -0.0016 three years later.

**Only half the villages changed** (10 years, 4 runs, set against the same
villages unchanged):

| Change | People, against the other villages |
|---|---|
| Levy of 5% | -3% |
| Levy of 10% | -8% |
| Illness down 30% | +2.5%, all from fewer deaths: no more came |
| Healer free | No difference |
| Food 10% cheaper | +3% |

**What follows for the design:**

1. **Health and homes are what a council can do most about.** Wells, drains and
   streets of homes beat all else.
2. **A cheaper healer changes nothing** while people are this well off: everyone
   who asks is already seen. Paying the healer's fee is worth it only for the
   poor, or in bad years.
3. **People hold a lot of coins** (570 farthings a head, about two years'
   living), so levies can be paid. Hard times would change that.
4. **All effects are small in points of satisfaction.** What moves is how many
   people live there. Growth is the better sign of a well-run place.

Differences of a percent or so in people, or 0.001 in satisfaction, may be
chance.

## 12. How we would know it works

| Test | What should happen |
|---|---|
| Coins, people, homes | Add up every quarter across people, purses and outside |
| Cores | The same result on one core and on four |
| Left alone for a century | Many hamlets, fewer villages, few towns, a city or none; sizes settle |
| A road moved | The old roadside house withers, a new one opens |
| A village with a market place, and one without | The first becomes a town if enough people are near, not otherwise |
| Council against none | People live longer and the place grows more, after paying the levy |
| Council against a fixed rule ("upkeep, then the greatest lack") | Not much worse on average, and more varied |
| Patient and impatient councils | Build different things in the same place |
| Locally only | A change in one place alters nothing another council reads, except through people and trade |
| Great dying | Towns shrink, some hamlets are left empty, councils cut works |
| Speed | Under 5% on top of the agents' time |

## 13. Order of work, once agreed

Each step ends with results and waits for a go-ahead, as with the agents.

1. **The place itself:** land, homes, buildings, kinds, livings, crowding. No
   council yet. Growth and decline over a century.
2. **The purse:** levy, upkeep and works, by a fixed rule ("upkeep, then the
   greatest lack"). It is the yardstick for councils.
3. **Councils** of real people, with elections and votes. The chronicle.
4. **Entertainment and safety,** and movers who hear of them.
5. **New settlements:** roads and travellers, roadside houses, hamlets, ruins.
6. **Cities:** fine crafts, great works, quarters.
7. **From the list of ideas,** as you choose.

## 14. Questions for you

1. **What should a council aim at?** Proposed: what life in the place offers,
   with people's feelings deciding elections (section 6).
2. **Who chooses the council?** Proposed: the neighbours, each spring. The other
   way is truer to 1300: in towns the richest families choose among themselves,
   and look after themselves more.
3. **May a council turn people away?** Proposed: yes, from step 5. It follows
   from "locally only", and will look harsh in a famine.
4. **Hamlets** are added between roadside house and village. Keep them?
