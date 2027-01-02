# Settlements that grow, build and govern themselves: a design

Status: **steps 1 to 3 of 7 are built** (`rust/econ-settlements`, December 2026
and January 2027): the places themselves, the industries they stand by, a purse
that builds and repairs, and councils of real people. So are guards and punishment
against crime, which each person decides on for themselves, and services that are public
or private as each council decides. Sections 16 to 18, 22 and 23 have what each does
and what came of it. The rest is still a design.

- **Decided** marks what the user has settled. The rest is proposed, and open
  to change.
- Every number is a starting guess to calibrate, except those said to be
  measured (sections 11, 12, 16 to 18, 20, 22, 23 and the trials in 21).
- The people are designed and built apart from this, in `econ_agent_design.md`
  and the crate `rust/econ-agents`, by another session. "The agents" below
  means them.

## 1. The idea

People live somewhere, and that place has a life of its own. It may begin as
one house by the road that sells ale to travellers. If enough people pass and
settle, it becomes a village, then a town that others come to for its market,
and now and then a great city. It can also shrink, and be left empty.

A settlement houses its people, builds what they lack, and is run by some of
them: a council whose only care is life in their own place.

**Decided:**

1. Settlements come in kinds, from a **roadside house** with a tavern through
   **hamlet**, **village** and **town** to **major city**.
2. They **house the people** who live there.
3. They **grow by building:** houses, infrastructure, entertainment and so on.
4. They have **councils staffed by the agents** themselves.
5. A council works to improve life **locally, and only locally.** It isn't
   concerned with other settlements.
6. This work covers the settlements. The people are another session's work.
7. **Who governs comes about naturally.** It isn't one of a list to select, but
   it can be leaned one way or held, so that dictatorship, aristocracy,
   democracy and others can be tried.
8. What a council aims at depends on who governs.
9. A council may turn people away.
10. **Settlements are tied to the major industries.** At least some stand where
    the farming, the coal mining or other production is done.
11. **No religion and no war for now** (1 January 2027). Both were this design's
    own additions, not asked for: churches, cathedrals and pilgrims, and war and
    town walls. They are taken out of the plan. What sections 11, 12 and 16 to 18
    say of them is only a record of what was thought or built then.
12. **Raiders are no natural disaster** (1 January 2027). They come from the most
    disgruntled of the people themselves: it is crime (section 19).
13. **Harsh rulers have much stronger policing and punishment** (1 January 2027),
    and that must be accounted for by itself (section 20). Who turns to crime is
    the agents' part. Crime is to stay a small thing (as told to their session).
14. **Each council decides, service by service, what is public and what is private**
    (1 January 2027), with a granary among the services. Left out with that go-ahead:
    a watch by turns and a court, and any more work on crime beyond fitting it to the
    agents' own version.
15. **Crime happens with each person, and settlements decide on policy,** such as how
    many guards to hire (2 January 2027). Built in section 23.

## 2. The kinds

| Kind | People, about | Lives off | Has to have | Seats |
|---|---|---|---|---|
| Roadside house | Up to 30 | Travellers | A tavern | None: its keeper decides |
| Hamlet | 30 to 200 | Land | A well | 1, an elder |
| Village | 200 to 1,500 | Land, a few crafts | Wells, a green | 5 |
| Town | 1,500 to 15,000 | A market others come to | Market place, paved streets | 12 |
| Major city | Over 15,000 | Many towns' custom, and government | A hospital, one great work | 24 |

- **A kind is earned.** A settlement moves up once it has had the people *and*
  the buildings for a year. People without a market are only a big village.
- **It can be lost.** It moves down after five years with less than two thirds
  of the people it takes. Buildings nobody keeps up fall down.
- **What a kind changes:** what may be built there, how many sit on its council,
  and what it is called. Nothing else is tied to it. A town doesn't pay better because it
  is a town, but because of its market.

## 3. Why some grow and most don't

Growth needs a reason, or every village would become a city. A settlement can
only keep as many as it has a living for:

| Living | How much of it there is |
|---|---|
| **Land** | The fields within an hour's walk, sheep, woods, and fish by the sea. Past the number it feeds, each earns less |
| **Industries** | What the country wants dug, boiled, fired or woven, where that is done best (below) |
| **Crafts for the place itself** | 1 job for every 25 people living there (smith, baker, alewife) |
| **Crafts for the market area** | 1 job for every 22 people whose nearest market this is |
| **Fine crafts and trade** | 1 job for every 63 people in the towns that look to this city |
| **The road** | A keeper's job for so many travellers passing |
| **The purse** | Those the council pays: builders, healer, teacher, watchmen |

Together the crafts and industries employ 17% of workers, as the agents' test
country does now. Where they sit is what differs:

- A town with 24 villages around it has about 900 craft jobs, its weavers
  among them: a living for 1,350 people beside its farmers.
- In a country of a million, one city would have about 16,000 fine craft jobs,
  a living for some 24,000 people. A country has few cities because each needs
  so many people around it.

### Industries, and the land they need

Every place lies in one kind of country, and some have something in the ground.
Both are laid out before anybody lives there, in ranges, rivers and patches,
with the same names and much the same shares as in the older engine
(`econ-core`). That way the two can be joined later.

| Country | Share of places | Of those who settle there, it feeds | Villages |
|---|---|---|---|
| Plain | 6 in 10 | 78% by fields | Usual |
| River valley | 1 in 20 | 88% by fields | Larger |
| Hills | 1 in 5 | 50% by fields, 24% by sheep | Smaller |
| Forest | 1 in 10 | 60% by fields, 20% by woods | Smaller |
| Coast | 1 in 45 | 66% by fields, 14% by fishing | Somewhat smaller |

(The shares are those of a country of a million.)

| Industry | Where | One worker makes enough for | Runs down |
|---|---|---|---|
| **Coal** | 1 in 10 places in the hills | 800 people | Slowly |
| **Iron** | 1 in 10 places in the hills | 600 | Yes |
| **Lead** | 1 in 20 places in the hills | 1,200 | Yes |
| **Salt** | 1 in 100 elsewhere, at brine springs | 400 | No |
| **Pottery** | 1 in 20 on plains and in valleys, where there is clay | 500 | No |
| **Cloth** | Market towns, by the sheep of the villages around | 75 | No |

- **The country wants only so much of each,** so an industry is a living for a
  few places and not for all. More of the work goes to where a day of it brings
  more: twice as good a seam gets four times the orders, as in the older engine.
- **Deeper pits bring less,** so work slowly spreads from the richest mines to
  others. No mine is ever quite exhausted.
- **Farming is the largest industry of all,** and most settlements are farming
  villages because of it. Rich valleys have the largest.
- **A place can be a town for its industry alone,** without a market others come
  to, if it has the people and buildings. Salt towns come about that way now and
  then (section 17).

**A new market mustn't ruin another.** A village may lay out a market place only
if 10,000 people would be nearer to it than to any other, and as many stay with
each market it takes them from. Around 1300 the law said much the same. The same
goes for cities, at half a million. (Found necessary in step 1, section 16.)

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
| Granary, and what fills it | What the food costs | Village | Food sold at its usual price in dear years (section 22) |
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
| Yearly fair | 5 a year | Village | The same, brings travellers; also illness |
| Bathhouse, playhouse | 30 to 40 | Town | A day's rest is worth more |
| **Safety** | | | |
| Watch, 1 for 500 people | Their pay | Town | Less theft, fires caught early |
| **Great works** | | | |
| University, great hall | 1,000 to 5,000 | City | Fame, travellers, work for decades |

- **Who builds:** homes, taverns, mills and workshops are private. Somebody
  pays for them, owns them and earns from them; their children inherit. That is
  also how some become rich enough to have more of a say (section 6). The rest
  is the council's. Built so for mills, healer's houses and schools, in parts, and only
  where the council leaves them to owners (section 22).
- **Building takes hands.** It is done by the place's own craftsmen, so only so
  much can go up in a year. For now builders and innkeepers count as crafts.
- **Great works outlast their builders.** A university is begun by one council
  and finished, or abandoned, by its grandchildren.

## 5. The purse

Coins come in from a levy on pay (0 to 10%, set by the council), and later from
tolls and market dues. They go out on upkeep first, then on people the council
pays, then on new works, then on relief.

Built: the levy, upkeep and new works (section 17), and guards and what those
who govern spend on themselves (section 18); what healers and teachers ask, food for the
hungry and a granary (section 22). Not yet: pay for people in office, market dues.

From the trial's earnings (125 to 131 farthings a head each quarter):

| | People | A levy of 2% raises, a year | A levy of 5% |
|---|---|---|---|
| Village | 530 | 27 workers' quarters | 66 |
| Town | 2,700 | 140 | 350 |
| City | 20,000 | 1,050 | 2,600 |

So a 2% levy keeps up buildings worth about **one worker's quarter a head**, and
5% about two and a half. Everything a village might want from the table comes to
about 230, under half a unit a head: within reach in ten to fifteen years. A
great hall takes a city's whole 2% levy for five years, or a fifth of it for 25.

Every coin is in one of three hands: people's, a purse's, or the world outside.
They must add up every quarter, as the agents' coins do now.

## 6. Who runs it

*Built in step 3, but for what section 18 lists as left out. Where the two
differ, section 18 is what was built.*

**Decided:** who governs is not a choice from a list. It should come about
naturally, and still be something one can lean or hold (below). What a council
aims at follows from who governs.

So **nothing in a settlement stores what kind of government it has.** There is
only this: everybody grown has a **say**, some more than others. "Democracy" and
"dictatorship" are names for how the say happens to be spread.

### Where a say comes from

| Source | Who gets it | Grows when | Fades when |
|---|---|---|---|
| **Heads** | Everybody alike | The place is small enough to meet; people have risen up within memory | It grows too large to meet; one ruler stops the meetings |
| **Wealth** | By what they own | Wealth gathers in few hands; the purse borrows from them | Fortunes are split or lost |
| **Learning** | By schooling | There is more to write down: a larger place, a fuller purse | Few can read |
| **Family** | Those who have sat, and half of it to their children | The same families keep sitting | They lose their seats (over about 30 years) |
| **Force** | Whoever commands the armed men | Guards are hired against robbers | Guards are sent home, or thrown out |

Each source is as strong as what stands behind it in the simulation: how many
meet, who owns what, who sat when, how many guards are paid. A person's say is
their part of each, added up. So it moves whenever life does, with nobody
turning a dial.

### What we call it

Read off the result, for reports and the chronicle:

| Half of all the say is held by | And it comes mostly from | We call it |
|---|---|---|
| One person | Force | Dictatorship |
| One person | Family | A lordship that passes to the heir |
| A few | Family | Aristocracy |
| A few | Wealth | Rule by merchants |
| A few | Learning | Rule by scholars |
| Many | Heads | Democracy: a village meeting, or an elected council |

Most places will be a mixture, and drift between these. A name changes only once
the new state has lasted five years.

### What it aims at

**A council serves those who have a say, in proportion to it.** Each work is
scored by how much better it makes life for each person here, times that
person's say. One rule gives all of these:

- Where **one** rules: a high levy, guards, a hall for themselves. Also enough
  wells to keep the people who pay the levy.
- Where **a few** rule: what suits their families and trades.
- Where **many** rule: wells, homes, a granary, a low levy.

It does matter who decides. Measured on the agents (section 11): a levy costs
the poorest fifth about eight times what it costs the richest, and a granary in
a famine saves hardly anybody but the poor. Clean water is good for all alike.

**Still locally only.** Nobody elsewhere has a say here, so nobody elsewhere
counts. These should appear by themselves:

- A town draws the craftsmen away from the next one.
- A toll on the bridge pays for the town's drains and makes grain dearer
  upriver.
- **Strangers are turned away** in a famine or plague (**decided:** a council
  may do so).
- A full granary isn't shared with a hungry neighbour.

"Better life" means **what life in the place offers**, not how satisfied people
say they are. The agents soon take for granted what everybody has. In the first
trial a better tavern pleased for under four years, and a 10% levy with nothing
in return cost almost no satisfaction (0.0002): a council going by that could
take everything and see no harm. How people *feel* counts elsewhere: in whom
they back, and whether they have had enough.

### How it decides

1. **Seats:** one elder in a hamlet, 5 in a village, 12 in a town, 24 in a city.
   Each spring those who want to sit come forward (25 or older, five years in
   the place; mostly the ambitious and the attached). People back whom they
   think well of, each with the weight of their say.
2. **Each councillor** puts forward the work that scores best to them. Traits
   the agents already have make them differ: the patient lean to drains and
   schools, the cautious to granaries, the thrifty to a low levy, the
   ambitious to great works. The unschooled can be 30% out in what a work will
   bring.
3. **They vote** with the weight of the say behind them. A work needs more than
   half. Whoever has over half alone needs nobody else: a dictator is not a
   special case.

They are real people of the simulation. They age, move and die in office.

### How it changes hands

By what people do. Each of these is some person's own decision, with their own
traits and some luck in it:

| What somebody does | What it leads to |
|---|---|
| **Keeps the guards** once the danger is past. The captain chooses: the bold and ambitious do, most send them home | Rule by one |
| **Hands it on.** A ruler dies; is there an heir as bold? | A dynasty, or the end of it |
| **Sits again,** and their children after them | Rule by a few families, slowly |
| **Has had enough:** much taken, little given back, no say. Joining feels riskier the more guards there are, and safer the more neighbours join | A rising. The guard is overcome, or it isn't. If it is, every head counts for a generation |
| **Gives way.** A council that hears grumbling lowers the levy, or lets more people in | A slow widening |
| **Leaves** for a place that is better run | The purse shrinks, whoever rules |
| **Refuses the levy** where they have no say | Rulers who want to build must share the say |

### Leaning it, and holding it

Each source has a weight in the settings, for the country or for one place:

| Setting | What it does |
|---|---|
| All at 1 (as it comes) | **Free:** places find their own way |
| One raised, say family at 3 | **Leaning:** most become aristocracies, some don't, and they still change |
| Only one above 0 | **Held:** democracy with only heads, dictatorship with only force, and so on, for good |

So "what if this town were a dictatorship?" is a paired run: the same people and
the same luck, once held and once free. Ready names (`democracy`,
`aristocracy`, `dictatorship`, `merchants`, `scholars`) are only shorthand for
these five numbers. (A place held as a dictatorship is given a captain and a few
guards to begin with, since without robbers nobody would command any.)

## 7. How settlements begin and end

| Begins | Where | How |
|---|---|---|
| Roadside house | On a busy road, a day's walk from the next bed | Somebody with coins to spare opens a tavern |
| Hamlet | On empty land near a full village | Those with no home or land to be had clear new fields |
| Village or town | From one of these | By growing. A market place needs enough people nearer to it than to any other |

- **Ends:** when the last people leave. Homes fall down in a few years, a stone
  hall stands for a century. The site stays on the map as a ruin, and is cheaper to
  settle again.
- **Tested:** in the trial, empty sites with a few homes to be had filled up by
  themselves. With three homes they stayed at 5 people, a roadside house. Where
  homes could be added, they reached 43 people in ten years and 110 in forty.

## 8. More ideas

My pick of what adds most for its cost comes first.

| Idea | What it adds | When |
|---|---|---|
| **A chronicle for each place** | "1312: Alice, a weaver's widow, opened an inn at the ford. 1340: a market. 1349: half died." People have names and dates, so this is nearly free | Early |
| **Known for something** | A place with many weavers gets better at weaving, and draws more. Towns stop being alike. (Step 2 has the first half: places are known for what they live off, but don't get better at it) | Early |
| **Fire** | Crowded wooden towns burn. Afterwards the council chooses: cheap again, or stone | Middle |
| **Exiles** | Those who lose a struggle leave, with their coins and their grudges, and have family in the next town | Middle |
| **What a place remembers** | A rising, a good ruler, a famine nobody prepared for: it colours what people there put up with, for a generation | Middle |
| **Borrowing** | A council borrows from its rich to build now. Their children collect | Middle |
| **Quarters of a city** | Rich and poor quarters, each with its own well, illness and voice on the council | With cities |
| **Rivalry** | A town that sees a neighbour's great hall wants one. This bends "locally only", so only if you want it | Later |
| **Students** | A university gives a poor site a living | Later |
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
| Levy | The share of pay that is levied, by itself (since the agents' step 7), so that people can hold it against those who govern |
| Who has a say, and who sits | Read from the people of the place. Who holds an office is written into the person (since their step 8) |
| Robbers | Danger (new in the agents' step 6), and what is taken from homes as payments (since their step 9) |

**Would need something small from the agents' session:**

| Needed | Why | By step |
|---|---|---|
| Found a country with empty sites in it | It makes places of any size but none that is empty. (Step 1 does without) | 5 |
| How much a day's rest gives, by place | Entertainment. One number a place; no new field in a person | 4 |
| Coins paid into or taken from one home (**there since the agents' step 9;** used for theft, loot, fines, and owners' earnings) | So that owners earn from mills, taverns and rented homes, and rulers and guards from the purse | Owners of mills, healer's houses and schools: built (section 22) |
| Somebody who earns more puts more by, and not only up to a cushion | Owners spend what they earn. So nobody grows rich, and rule by merchants doesn't come about (section 22) | Whenever you want it |
| Fees that homes with little don't pay | So that the purse can pay for the poorest only, which costs far less than for all | Whenever you want it |
| Who robs this quarter, told what it brings and what the risk is; and the death of named people (**there since the agents' step 10**) | So that people decide on crime themselves | Built (section 23) |
| Movers hear of health, healers, rest and danger, not only pay, prices and homes | In the trial 30% less illness drew nobody, and nobody flees a plague | 4 |
| Where places lie, handed in | Now a square grid. Roads and rivers need a real map | 5 |

Two limits to know of: one place holds at most 65,536 homes, about 220,000
people, so quarters aren't needed for size until then; and the agents' tables
have room for three more trades, should builders, innkeepers and officials get
their own.

## 10. Keeping it fast

The agents take 115 to 140 billionths of a second for one person's quarter. A
settlement's own work is done once a place, not once a person, and just after
its people were gone over, while they are still at hand. A council of 5 weighing
a dozen works makes 60 small sums, for 500 people. Adding up everybody's say is
one more pass over the place, and once a year is enough.

**The aim is under 5% on top of the agents' time.** That is an estimate, to be
measured at every step. Since a council reads only its own place, places can be
shared out among cores and give the same result on any number of them.

## 11. First trial: what a council can change (December 2026)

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

**Do rich and poor want the same?** The same people followed for five years, by
how well off they were when the change began (3 runs, the agents as of step 6).
What life offers them:

| Change | Poorest fifth | Middle | Richest fifth |
|---|---|---|---|
| Illness down 30% | +0.0045 | +0.0043 | +0.0044 |
| Levy of 5%, nothing for it | -0.0017 | -0.0010 | -0.0002 |
| Food 10% cheaper | +0.0030 | +0.0013 | +0.0010 |
| Homes for twice the households | +0.0011 | +0.0005 | +0.0003 |
| Famine: food three times as dear for two years | -0.0152 | -0.0075 | -0.0019 |
| The same with a granary: twice as dear | -0.0062 | -0.0018 | -0.0001 |

In the famine 13.6% of the poorest died within five years, 10.6% with the
granary, and 10.3% with no famine at all. The richest died no more often in any
of them.

## 12. Second trial: does government come about by itself? (December 2026)

A rough version of section 6 around the agents' real people: 104 places, 60,000
people, 150 years, twice. The people, their coins, schooling, traits, children
and deaths are the agents' own. Refusing the levy isn't in it. **How strongly
each source counts, and how angry people get, are made up.** So this shows what
can happen and what it hangs on, not how often it would.

| | One rules | A few | Many |
|---|---|---|---|
| **Free:** share of places after 100 years | 10% | 71% | 20% |
| Levy (this row and on: years 21 to 150) | 10.6% | 4.8% | 3.9% |
| Of the purse, spent on guards and themselves | 63% | 23% | 15% |
| A spell lasts (half of them longer) | 16 years | 28 years | 24 years |

Of 208 places, 65 saw all three in 130 years, 108 saw two, and 35 stayed as they
were. Those who seized power kept it for 13 years in the middle case, and 83 in
the longest.

**Leaning and holding** (with people quicker to anger than above; after 100
years):

| Weights | One rules | A few | Many |
|---|---|---|---|
| Free | 0% | 55% | 45% |
| Family at 3 | 0% | 96% | 4% |
| Force at 3 | 26% | 13% | 61% |
| Heads at 3 | 2% | 4% | 94% |
| Held: heads only | 0% | 0% | 100% |

**What it taught:**

1. **Variety hangs on choices, not on weights.** In the first versions, left
   free, nobody ever ruled alone. Making guards count for more only brought more
   risings. Two choices were missing: a captain who may *keep* the guards, and
   neighbours who *fear* them. Both are now in section 6.
2. **Anger is the number that matters most.** With people quick to anger every
   ruler fell within the year; at a quarter of that anger a tenth of places had
   one ruler. It has to be set against history, not guessed. The agents' own
   satisfaction can't supply it, since they hardly feel a levy.
3. **Villages drift toward a few families** unless something shakes them up.
   War does, and so does a rising.
4. **Wealth and learning never led.** The agents are too alike: the richest
   tenth hold 15 to 17% of all coins and goods. Giving some of them estates
   didn't change that in the trial. Rule by merchants needs mills, taverns and
   houses that people own and earn from (section 4).
5. **It can't say which government is better to live under.** Its only public
   work was water, which nearly every place could afford, so deaths hardly
   differed (37 to 38 per 1,000 a year in all).

## 13. How we would know it works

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
| Left free for a century | One, few and many all occur, places change from one to another, and no form takes over everywhere |
| Held | Stays what it was set to; leaned, it only becomes likelier |
| One ruler against many, the same place | A higher levy and more guards; fewer people in the end |
| A famine under few and under many | More granaries, and fewer deaths among the poor, where many rule |
| Locally only | A change in one place alters nothing another council reads, except through people and trade |
| Great dying | Towns shrink, some hamlets are left empty, councils cut works |
| Speed | Under 5% on top of the agents' time |

## 14. Order of work, once agreed

Each step ends with results and waits for a go-ahead, as with the agents.

1. **The place itself:** land, homes, buildings, kinds, livings, crowding. No
   council yet. Growth and decline over a century. **Built (section 16).**
2. **The purse:** levy, upkeep and works, by a fixed rule ("upkeep, then the
   greatest lack"). It is the yardstick for councils. With it, the industries
   settlements live by. **Built (section 17).**
3. **Who has a say:** councils of real people, seats and votes, guards, seizing
   power and rising up, leaning and holding. The chronicle. **Built (section
   18),** but for owners of mills and taverns.
   **Then crime in place of raiders (section 19), with policing and punishment.
   Built (section 20),** and made smaller once the agents decided on crime themselves
   (section 23).
   **Then services,** public, private or both, as each council decides (designed in
   section 21). **Built (section 22).**
4. **Entertainment:** taverns, greens and feast days, fairs, and movers who hear
   of them. (It was to have churches, war and walls too. See decision 11.)
5. **New settlements:** roads and travellers, roadside houses, hamlets, ruins.
   Turning people away.
6. **Cities:** fine crafts, great works, quarters.
7. **From the list of ideas,** as you choose.

## 15. Still open

1. **Nothing brings hard times by itself.** Crime, guards and one ruler all come from
   bad years, and those only come if a run is given them (`--event`). Without them every
   place is ruled by many or by a few (section 23). Bad harvests that come by chance
   would change that. They would be the country's affair, not a settlement's.
2. **Growing rich.** People can own mills, healer's houses and schools now (section
   22), and earn from them. They hold hardly more coins for it, since the agents spend
   what is beyond a cushion. Rule by the rich needs them to put it by. Taverns, rented
   houses and land aren't owned yet.
3. **More to choose from.** Everything a council can build is well worth its cost, so
   all of them build much the same (section 18). Who pays for services is the first
   real choice (section 22), but so far only a single ruler chooses differently. Step
   4's taverns, greens and fairs should add to it.
4. **What the country wants made.** For now a fixed amount a head. The older
   engine works out prices, exports, and coal taking over as woods run short.
   Joining the two would let those decide which towns rise.

## 16. Step 1 as built (December 2026)

(As it was then. Step 2 replaced the unpaid work and gave places their land, so
a run today comes out a little differently.)

The crate `rust/econ-settlements` puts a settlement around each of the agents'
places. It takes the place of the agents' stand-in and leaves their crate as it
is.

```
cargo run --release -p econ-settlements -- run --people 1m --years 200 --map
cargo run --release -p econ-settlements -- run --event "year 20: danger 12%"
cargo run --release -p econ-settlements -- time
```

### What it does

| | Rule |
|---|---|
| **Land** | Fields for 80% of the grown people a place begins with, up to 400 of them, and up to a quarter better or worse by luck. With twice the farmers on it each earns about 24% less |
| **Livings** | Crafts as in section 3. Too few craftsmen for the custom earn up to half as much again, too many earn less. Healers and teachers need houses to work in |
| **Homes** | New ones need a plot on a street and people with time to build. Of those empty, 5% fall down each quarter |
| **Buildings** | Streets, wells, market place, drains, healers' houses, mills, a road to the market, schools, hospital |
| **Kinds** | Earned after a year with the people and the buildings, lost after five years without |
| **Size** | Illness, dearer food and dearer goods far from a market, as in section 3 |

**Who builds, with no council?** The neighbours, by a fixed rule: each gives at
most 2% of their days, unpaid, first to upkeep and then to the first thing
lacking in the order above. (Step 2 has replaced this with a purse.)

**Left for later:** taverns, churches, greens and walls, since nothing the agents
feel would change yet. So a village needs only its well for now, and a city
neither walls nor a great work. Roadside houses exist from the start but live off
a little land; travellers come in step 5.

### What came of it

**Left alone,** a country of a million over 200 years:

| Year | People | Roadside houses | Hamlets | Villages | Towns | Major cities | Largest | Live in towns |
|---|---|---|---|---|---|---|---|---|
| 0 | 1,000,000 | 43 | 359 | 1,424 | 76 | 0 | 2,500 | 19.0% |
| 50 | 1,134,000 | 31 | 315 | 1,479 | 77 | 0 | 13,200 | 18.5% |
| 100 | 1,170,000 | 31 | 306 | 1,486 | 77 | 2 | 16,600 | 19.9% |
| 200 | 1,236,000 | 29 | 290 | 1,502 | 79 | 2 | 19,500 | 20.3% |

Both cities began as towns of 2,500. They are the ones the other markets look
to. In a country of 200,000 the largest reaches 8,700 in a century and stays a
town.

**A great dying** (country of 200,000, a plague in years 20 and 21 that begins in
the towns; same luck otherwise):

| | Year 10 | Year 30 | Year 100 | Year 100 without it |
|---|---|---|---|---|
| People | 207,700 | 130,900 | 162,300 | 238,200 |
| Towns | 15 | 12 | 12 | 16 |
| The largest | 4,400 | 2,700 | 4,600 | 8,700 |
| Homes standing empty | 1.5% | 9.7% | 1.2% | 1.1% |
| Live in towns | 17.7% | 11.8% | 14.4% | 20.2% |

**A market place** given to the village farthest from any other, against the same
village without (8 runs, 40 years): 54% more people, from 43% to 77%. None of the
eight became a town in that time.

**What building is worth** (100,000 people, 100 years, 4 runs):

| | People | Towns | Deaths per 1,000 |
|---|---|---|---|
| As built (it takes 0.6% of all days) | 117,100 | 9 | 38.4 |
| At most 0.4% of their days | 94,700 | 0 | 39.0 |
| Nobody builds or repairs, but plots are free | 83,600 | 0 | 42.0 |
| Nobody builds or repairs anything | 65,400 | 0 | 42.5 |

Building costs little and decides nearly everything. That is good news for
councils: whether the common work gets done will matter a great deal.

**Speed:** the settlements add 1.2% to the agents' time at 500,000 people and
3.1% at ten million (a quarter there takes 0.26 s on 4 cores). The aim was under
5%.

### Tests

15, run with `cargo test -p econ-settlements`. People, coins and homes add up in
every quarter of every run, and a run comes out the same on one core and on four.

### Set right on the way

1. **Upstart markets ruined old ones.** At first only distance counted. In two
   runs of 700,000 people over 200 years, 50 and 57 markets closed for want of
   customers, most within 20 years; and in a country of a million a city of 20,000
   lost its custom to a town of 3,000. With the rule in section 3 none closed in
   the same two runs.
2. **Cities hardly grew.** Scarce craftsmen could earn only 1.2 times the usual,
   so few moved. More homes made no difference. At 1.5 times, the largest town of
   500,000 people has 16,700 after a century, not 10,800.

### Worth knowing

- **People still grow in number** after two centuries, by about 0.05% a year.
- **Few places change their kind,** and hamlets stay hamlets, since land is given
  out by the size a place begins with. New land and new sites come in step 5.
- **An emptied place fills again** while its homes still stand: in six trials it
  held 19 to 132 people five years after everybody had died.
- **Places lie on a square grid,** as the agents have it.

## 17. Step 2 as built (December 2026)

```
cargo run --release -p econ-settlements -- run --people 1m --years 200 --map
cargo run --release -p econ-settlements -- run --levy 0.5
cargo run --release -p econ-settlements -- run --people 300k --wanted "coal 10"
```

`--map` now also draws the land and what is in it. `--levy` holds the levy at so
many percent everywhere. `--wanted` changes how much the country wants of what an
industry makes.

### What the purse does

| | Rule |
|---|---|
| **Levy** | Set once a year: what upkeep takes, a fifth of what is lacking, and what fills the reserve. Never over 5% of pay |
| **Reserve** | A year's upkeep. New works may use half of it |
| **Upkeep** | First. What isn't paid for wears down by 5% a year |
| **New works** | One thing at a time, whatever is lacking most. Of streets, that is plots to spare |
| **Hands** | Paid at what craftsmen earn there. At most a fifth of the craftsmen's time and 2% of everybody's can be hired in a quarter |
| **Coins** | Every farthing is with somebody, in a purse or outside. Checked every quarter; a purse never goes into debt |

Industries work as in section 3. Their workers count as craftsmen, since the
agents have no trade for mining yet.

### What came of it

**The levy settles at 0.83% of pay,** and 99% of what is needed stands. A hamlet takes about 0.4%, a town 1%. Holding it at something else, for a
century (100,000 people, 4 runs each):

| Levy | People | Live in towns | In the purses, farthings a head |
|---|---|---|---|
| **By the rule (0.83%)** | 118,800 | 21% | 4 |
| None | 66,500 | 0% | 0 |
| 0.5% | 96,300 | 0% | 2 |
| 1% | 116,600 | 21% | 80 |
| 2% | 116,600 | 21% | 510 |
| 5% | 110,700 | 21% | 1,880 |
| 10% | 100,900 | 19% | 4,420 |

- **A third of a percent too little costs more than four percent too much.**
  Without drains and wells there are no towns at all.
- **Above 1% the coins pile up,** since there is nothing else to spend them on
  yet. That is room for what councils will want: taverns, churches, guards.
- Catching up in ten years instead of five made no difference.

**Neighbours with and without:** every other village raises no levy, in the same
country (8 runs, 40 years). Those without lose 2 to 4% of their people. Those
with one grow by 13 to 19%.

**Industries** in a country of a million, after 200 years:

| | Places that have work in it | Workers | Known for it | People in those, on average |
|---|---|---|---|---|
| Iron | 36 | 2,010 | 31 | 480 |
| Lead | 18 | 990 | 12 | 420 |
| Coal | 36 | 1,500 | 25 | 380 |
| Salt | 13 | 3,040 | 13 | 1,350 |
| Pottery | 65 | 2,430 | 30 | 550 |
| Cloth | 85 | 16,200 | 29 | 2,860 |

"Known for it" means that it is a tenth of a place's living or more, and its
largest industry.

- **When nobody wants what is dug** (4 pairs of runs, 40 years): the 11 to 15
  places known for a mine have 10 to 19% fewer people than with the mines
  working, and four fifths fewer craftsmen. Most miners go back to the land
  rather than leave.
- **When ten times the coal is wanted** (300,000 people, 60 years): the places
  known for coal hold 1,050 people on average, not 300. A market town on a seam
  grows to 3,500 instead of 2,600 and lives off coal more than anything else.
- **Salt makes towns of its own.** In 2 of 4 runs of 300,000 people over a
  century, one or two villages by a spring became towns without a market. In all
  four the largest place without one, of 1,300 to 1,600 people, lived off salt.
- **Mines run down slowly.** In a country of 200,000 the five largest have 44 to
  57% of all work in mines at first and 30 to 47% after 200 years.

**Left alone for 200 years,** a million people come to much the same as in step
1: 1,262,000 people, 2 major cities of up to 20,100, 84 towns, 1,493 villages, 298
hamlets and 25 roadside houses. The cities still stand where most markets look
to them, not on a mine.

**When pay halves for three years** (200,000 people) births fall by half, the
levy hardly moves, since builders' pay falls as well, and the country has as many
people as before ten years after it began.

**Speed:** the settlements add 1.8% to the agents' time at 500,000 people and
4.2% at ten million. That is close to the 5% aimed at. They still use one core
only, so there is room to spread the work before councils add to it.

### Tests

23, run with `cargo test -p econ-settlements`.

### Set right on the way

1. **Every mine ran down at the same pace.** Rich seams were given more coal in
   step with how fast they were dug, so nothing ever moved. Now a rich seam holds
   no more than a poor one, and wanes first.
2. **A river could run over a small country's only forest.** Rivers and coast are
   now laid first.

### Worth knowing

- **What the country wants is fixed,** at so much a head. Bad years, war or dear
  firewood don't change it yet (section 15).
- **People didn't see the levy** in this step, only lower pay. Since the agents'
  step 7 it is handed in by itself (section 18).
- **Mining is no more dangerous than other work** so far. That needs danger by
  trade from the agents' session, as a mining trade of its own would.
- **What is made isn't carried anywhere.** Coal is as good far from a river as
  beside one until roads and rivers matter, in step 5.

## 18. Step 3 as built (January 2027)

(As it was then. Raiders still came by chance, and a captain could rule with fewer
guards. Section 20 replaced both, so a run today comes out differently.)

```
cargo run --release -p econ-settlements -- run --people 1m --years 200 --chronicle 0
cargo run --release -p econ-settlements -- run --government dictatorship
cargo run --release -p econ-settlements -- run --government "dictatorship in place 12" --chronicle 12
cargo run --release -p econ-settlements -- run --lean "family 3"
```

`--chronicle` tells what happened in a place, by its number, or in the largest
(0). `--government` holds every place, or one, to democracy, aristocracy,
merchants, scholars or dictatorship; `none` goes back to step 2's fixed rule.
`--lean` lets one source of a say count more or less than by itself: heads,
wealth, learning, family or force.

### First, fitted to the agents' steps 7 and 8

- **The levy is handed in by itself,** and the agents say what was levied. The
  purse no longer reckons it from lower pay.
- **Many customers raise craftsmen's pay by a quarter at most,** not by half.
  With the agents' new movers, this kept the trades in the towns in balance (96 to
  97% of full towns' livings taken); more or less made little difference.

### What a council does

Nothing stores what kind of government a place has. Each spring, from a hamlet
up:

| | Rule |
|---|---|
| **Say** | Everybody of 14 or more has a part of each source in section 6. Heads count for less the larger the place, learning for more. Force grows with the guards, and is all the captain's |
| **Name** | As in section 6. "A few" are 5% of the grown or fewer who hold half of the say. It changes after five years |
| **Seats** | 1 in a hamlet, 5, 12 or 24 above. For three years, and sooner if something happens: danger, a rising, a lost leader, conditions 10% better or worse. Whoever has a fifth of the say can't be left out |
| **Works** | Each on the council weighs what a building would bring *them* against what it costs them in levy, as the agents themselves would judge it. The unschooled misjudge by up to 30%, the patient care more for what lasts. More than half of the say decides |
| **For themselves** | Each asks for the share of all pay that is best for them. It is worth more the larger their own say and ambition, and less the more people grumble and the fewer guards there are. The middle one is taken. It grows by a point of pay a year at most, and half of it is spent in the place |
| **Guards** | 5% of the grown while raiders are about, and about 4% for a ruler at any time. Each costs half a worker's pay in arms and keep |
| **Levy** | What works, guards and they themselves take: 10% at most |

**Raiders** come to a village or town about once in 65 years, for three years.
Then somebody on the council leads the guards. Afterwards they send them home, or,
if bold and ambitious enough, keep them and rule.

**A ruler** who dies or leaves is followed by a child of theirs who is as bold,
or by nobody.

**A rising:** people count how much is taken, how much of it is given back, how
little say they have, how many guards there are and how many neighbours join.
15% of the grown must rise, and more where there are guards. If they win, those
who sat have no standing left and can't sit again for 20 years; other families
keep a fifth of theirs; and heads count for more for a generation.

### What came of it

**Left free,** one, few and many all rule somewhere (6 runs of 50,000 people,
villages and towns):

| | Share of places, over a century | Levy | For themselves | Guards | People in it |
|---|---|---|---|---|---|
| Many: democracy | 68% | 1.3% | 0.2% | 0.3% of the grown | 550 |
| A few: aristocracy | 22% | 1.8% | 0.6% | 0.7% | 1,110 |
| One: dictatorship | 11% | 4.8% | 1.7% | 3.5% | 730 |

- **That is the mark we set:** about one place in ten under one ruler (section
  15). It stays near that in a country of a million for 200 years (8 to 11%).
- **Places change.** In a century three in four villages and towns are governed
  in two or three ways.
- **Larger places fall to a few families,** since fewer of their people can meet.
- **Of those who lead the guards, more than half keep them.** Half of those rule
  for six years or less, the longest for 76. One in four hands over to a child.
- **A village wins a rising once in about 270 years.** Every one was against a
  ruler. Nearly as many fail.
- **Nobody was ruled by merchants.** People own too much alike as long as nothing
  can be owned but coins and goods.

**The same villages, held to one or another** (every third village of 50,000
people, 12 pairs of runs, 40 years):

| Held to | People, against democracy | Levy | For themselves | Won risings in 40 years |
|---|---|---|---|---|
| Democracy | | 1.0% | 0.0% | 0 |
| Scholars | 0.6% fewer (±0.4) | 1.3% | 0.2% | 0 |
| Aristocracy | 1.2% fewer (±0.6) | 1.5% | 0.4% | 0 |
| Dictatorship | **9.1% fewer (±0.8)** | 4.8% | 1.4% | 3.6, or one in 11 years |
| Nothing (free) | 1.1% fewer (±0.3) | 1.7% | 0.4% | 0.2 |

Under a ruler slightly fewer fall ill, so it isn't that. More likely it is the
levy, and the grievance over it, which is six times what it is in a democracy.
How much is due to each wasn't measured.

**Held and leaned,** everywhere, for a century (4 runs each of 50,000 people):

| | What they become |
|---|---|
| Held to democracy, aristocracy, scholars or dictatorship | 100% stay so |
| Held to merchants | Reads as democracy, for the reason above |
| Family counts 3 times | 90% aristocracies, not 24% |
| Heads count 3 times | 87% democracies, not 65% |
| Learning counts 5 times | 72% rule by scholars, not 0% |
| Wealth counts 5 times | 86% democracies |
| Force counts 3 times | 23% dictatorships, not 11%; they take more and last longer |

**Against step 2's fixed rule** a country has 3% fewer people after a century
(58,200 and 59,800), and 1.6% of pay is levied, not 0.8%. Most of the difference
is guards and what those who govern take. Held to democracy, it has 1% fewer.

**A village's story,** as it came out of one run:

```
Place 27, a village of 897 people in the plain:
  year   7: raiders are about
  year   7: Matilda Townsend (farmer, 37) leads the guards
  year  10: the danger is past, but Matilda Townsend (farmer, 40) keeps the guards, and rules
  year  13: 54% of the grown rise against Matilda Townsend (farmer, 43), and throw them out
  ...
  year  47: John Swift (teacher, 48) leads the guards
  year  50: the danger is past, but John Swift (teacher, 51) keeps the guards, and rules
  year  57: one has the say, who has the guards
  year  60: John Swift (teacher, 61) dies, and their child Geoffrey Crane (farmer, 34) rules
  year  65: 71% of the grown rise against Geoffrey Crane (farmer, 39), and throw them out
  year  69: the many have the say
  year 116: a few families have the say
```

(Names are made up from a person's number. Children seldom had their parents'
second name around 1300.)

**Speed:** the settlements now add 6 to 7% to the agents' time, over the 5%
aimed at: about 7% at 500,000 people, 6% at five million, 6.6% at ten million.
Nearly all of it is the spring meeting, most of that fetching everybody from
memory once more. It was 15% at first. What brought it down: seats for three
years, one pass over the people instead of several, councils shared out among
the cores, and a faster search for new markets.

### Tests

36, run with `cargo test -p econ-settlements`. `tests/governing.rs` has what
section 13 asks of councils: free, held and leaned; one ruler against many; a
council against the fixed rule; locally only; who holds an office; guards
against raiders; and those thrown out.

### Set right on the way

1. **New rulers took all they could at once,** and fell within a year. What they
   take now grows by a point a year at most.
2. **A few hamlets threw out the same family every spring for decades,** and had
   it back by the next. A rising took from everybody's standing alike. Now those
   who sat lose theirs, and can't sit for 20 years.

### Worth knowing

- **Councils differ in what they take, hardly in what they build.** Wells,
  streets, schools and hospitals are so well worth their cost that nearly every
  council wants them all, patient or not. Only roads are refused now and then, by
  4 to 10%, and mills by 1 to 3%.
  The thriftiest fifth levy 1.7%, the least thrifty 2.2%. So "patient and
  impatient councils build different things" (section 13) doesn't hold yet.
- **Guessed, since the agents can't tell:** what homes to be had, a healer's house
  and a school are worth to people.
- **Left out,** and still in section 6's design: owners of mills and taverns, and
  pay for guards and rulers (both need the agents' step 9); refusing the levy, and
  lowering it or letting more people in because of grumbling, beyond taking less
  for themselves; a hall for themselves. Turning strangers away is step 5's.
- **Guards still work at their trade** and aren't paid. Only their arms and keep
  cost something.

## 19. Crime in place of raiders (a design, January 2027)

(As it was designed. Section 20 has what was built, and where this was wrong.)

**Decided:** raiders shouldn't just happen, like a bad harvest. They come from the
most disgruntled of the people themselves. The rest of this section is proposed.

**Where the line runs,** as everywhere: what somebody feels and chooses is the
agents' part, built by their session. What people do to each other (bands, whom
they rob, guards, punishment) is the settlements'.

### Who turns to it

Somebody who has **had enough**. That is worked out on the spot from what a person's
record already holds:

> had enough = grievance + hunger + half of how far security and standing have
> fallen below what they are used to (at most 1)

- **Below 0.25 nobody thinks of crime,** however well it would pay. This matters
  more than anything else here (see the trial).
- **Above it, crime is a choice like any other:** how satisfied would I be if I did
  this? What it brings stands in place of pay, and being caught is a danger to them
  alone.
- **What holds them back** is conscience. It weighs less the more they have had
  enough, and more with caution, with attachment to the place and with small
  children. Then comes the threshold of section 6 of the agents' design, as for
  every big step.

### Two crimes

| | Stealing | Living by robbery |
|---|---|---|
| **What** | Takes food or coins from a neighbour, once | Gives up their trade and robs with others, mostly elsewhere |
| **Mostly who** | The hungry, with children to feed | The bold, with little to lose |
| **How big a step** | Small | As big as moving away |
| **Lasts** | That quarter | Until it pays less than honest work, or they are caught |
| **They lose** | Little, unless caught | Pay, experience in their trade, standing |

### What the agents need for it

| Handed in, for each place | |
|---|---|
| What stealing and robbery would bring in a quarter, from here | Nothing unless told. Then nobody can, and no result changes |
| The chance of being caught, and how bad that is | |
| The share of what a home holds that it may expect to lose to thieves | So that people feel less secure, and weigh it when choosing where to live |
| What is done to named people | Killed, hurt, banished, or made to stop. (Fines are payments, which their step 9 has) |

| Comes back | |
|---|---|
| Who stole this quarter | By number, as for payments |
| Who lives by robbery | The same, each quarter |

- **No room is needed in a person's record,** which is full at 64 bytes. Living by
  robbery can be one more value of `busy`, beside studying and apprenticed.
- **It costs little time.** In ordinary times one adult in 200 has had enough and
  need weigh it; in a famine one in nine.
- **Coins only change hands.** What is taken from homes one quarter is given to the
  robbers' homes the next, through payments. Nothing is made or lost.

### What the settlements do with it

- **Bands.** Robbers from places near each other join up. Three are enough; the
  boldest leads.
- **Where they strike.** Where much is to be had and few guard it, within a few
  steps, but not at home. So rich, unguarded villages and market towns.
- **A raid** empties some homes, the well-off ones first, and a few people are hurt or
  killed. The more robbers there are, the less each gets. That keeps their number
  down, as full trades do.
- **Guards** are hired when robbery costs those with a say more than guards would.
  That replaces the fixed 5%. What follows stays: a captain may keep them and rule.
- **Punishment:** thieves pay back. Robbers who are caught are banished or killed. How
  hard a place is depends on who sits on its council.
- **Locally only.** A council cares about those who rob *here*. Driving them off sends
  them to the neighbours. Those who live here and rob elsewhere don't trouble it.
- **Another way out:** food for the hungry, or a lower levy, leaves fewer who have had
  enough. A council can weigh that against guards.

**Anger has two ways out.** Where many share it, they rise together (section 18).
Where few do, they turn on others alone.

### What should come of it

- **Hard rulers breed robbers,** who rob the places around. Those hire guards, and some
  captains keep them. So one dictatorship may lead to the next. This could run
  away, and is the first thing to check.
- **Famines bring waves of crime** that fade over a few years.
- **Places that see to their poor** have fewer robbers of their own, though not
  fewer visits from others'.

### A trial: who would turn to it?

Throwaway code around the real people and settlements (after step 3, and the
agents' step 8). People were only asked; nobody robbed. 4 countries of 60,000,
everybody in them from 16 to 49 in fair health, without an office and not
studying. Robbery was taken to bring 300 farthings a quarter, about half as much
again as work does, with a chance of 0.5% a quarter of being killed.

| | Have had enough | Would turn to robbery, of 1,000 | Under many | Under a few | Under one ruler |
|---|---|---|---|---|---|
| Ordinary times | 0.5% | 0.8 | 0.1 | 0.9 | 7.1 |
| Food at twice its price, half a year on | 4.3% | 3.7 | 1.6 | 3.1 | 29 |
| Then three times, three quarters on | 11.4% | 29 | 24 | 24 | 110 |
| A year after the famine | 1.5% | 2.5 | 2.6 | 2.3 | 2.3 |
| Three years after | 0.3% | 0.2 | 0.2 | 0.2 | 0.0 |

- **Without "had enough" as a condition it goes wrong.** Weighed like any other trade,
  robbery would tempt 42 adults in 1,000 in ordinary times and 340 in the famine,
  and most of them not disgruntled at all: it just pays better.
- **Caution must count by itself.** Without it those who turned were *more* cautious
  than others, since the cautious care most about having coins. With it they are
  bolder (0.40 on average, not 0.50).
- **The most disgruntled aren't young toughs.** 94% are from the poorest fifth, with
  2.7 children on average, and only one in seven is under 30. That is why stealing
  is there beside robbery.
- **The famine figures are too high** for a real run: with so many robbers each would
  get much less.

Starting guesses, to be tuned once it runs: conscience 0.05 x (1 - had enough) x
(0.5 + attachment) x 2 x caution x (1 + children at home), and 1.5 times the usual
threshold for robbery.

### How we would know it works

| Test | What should happen |
|---|---|
| Nothing handed in | No result changes |
| Who they are | They have had enough; bolder and poorer than others |
| Ordinary times | About one adult in 1,000 lives by robbery. A village is raided about once in a generation |
| Famine | Many more steal and rob, the hungry first; back to usual within about three years |
| Food for the hungry in a famine | Less stealing |
| A hard ruler against a council of many | More robbers from there, and more robbery around it |
| Guards in one place | Fewer raids there, more next door |
| A robber's life | Some go back to work once it pays less or the danger grows |
| Governments | Still one, few and many; about one place in ten under one ruler, and no chain of dictatorships that never ends |
| Coins and people | Add up every quarter |
| Speed | A person's quarter no slower than now in ordinary times |

## 20. Policing and punishment as built (January 2027)

(As it was then, with a stand-in for who turns to crime. Section 23 replaced that, and
took out stealing, bands and raids. What is said here of how those who govern come to
hire guards and punish hard still holds. The numbers don't.)

**Decided:** harsh rulers usually have much stronger policing and punishment, so that
has to be accounted for by itself. And who turns to crime is the agents' to decide;
their session builds it (step 10 of their design).

So the settlements now have all of their side of section 19: guards, courts,
punishment, bands and raids. For who turns to crime they have a **stand-in**
(`tempted.rs`), to be thrown away once the agents decide it themselves.

```
cargo run --release -p econ-settlements -- run --people 250k --years 150
cargo run --release -p econ-settlements -- run --no-crime
cargo run --release -p econ-settlements -- run --punishment 100
cargo run --release -p econ-settlements -- run --government dictatorship
```

A run ends with a table of crime, by who keeps order. `--punishment` holds all
places equally hard, from 0 to 100. In the settings, `policing` has the rest. To tell
what policing does from what the ruler does, set `guards_catch` (guards catch nobody)
or `changes` (punishment never gets harder) to 0.

### Nobody is set to be harsh

It follows from who decides, as the levy does:

| | Goes up with | Goes down with |
|---|---|---|
| **Guards** | What crime costs those with a say, in coins and in danger. For one ruler also what keeps them in power | What guards cost, half a worker's pay each. At most 5% of the grown |
| **Hardness,** 0 to 1 | What crime costs them; their own share of the say, times how much people grumble, for fear keeps people down | That those who are punished are *their own people*. It weighs most with councils of many, and with those attached to the place |

Hardness moves by 0.2 a year at most. People hold it against those who govern: it
adds to the anger behind a rising.

### Who is caught

- **Thieves, by their neighbours,** in places small enough to know each other. But
  people who resent those who govern tell them nothing.
- **Thieves, by guards,** the more of them there are for each person. So a hated ruler
  loses the first way, and makes up for it with the second.
- **Robbers, on a raid,** mostly when guards drive them off; and **at home,** where
  guards look for them.

### What is done to them

| Hardness | A thief | A robber |
|---|---|---|
| 0 | Pays back what was taken | Is banished for ten years |
| 0.5 | Pays twice that; nearly half are flogged | Three in eight are hanged, the rest banished |
| 1 | Half are hanged; the rest pay three times that and are flogged | Is hanged |

### Bands and raids

Robbers who use the same market meet there. They go out alone or in bands of up to
12, to where there is much to take and little to fear, up to six steps away, but never
where one of them lives. What they take goes to their homes the next quarter. Word of
what robbery brings, and of who was caught, goes round each market, and fades.

### What came of it

**The same villages, held to one way of governing** (every third village, 8 runs of
50,000 people, the last 40 of 50 years):

| Who decides | Hardness | Guards, of the grown | Grievance | Robbers living there, of 1,000 grown | Thefts a year, of 1,000 grown | Raids on a village in a century |
|---|---|---|---|---|---|---|
| Many | 0.00 | 0.1% | 0.015 | 0.2 | 0.3 | 5.4 |
| A few | 0.01 | 0.1% | 0.027 | 0.8 | 1.1 | 5.6 |
| **One** | **0.90** | **3.8%** | **0.102** | **0.0** | **0.0** | **0.0** |
| One, but guards catch nobody | 0.91 | 3.9% | 0.107 | 8.0 | 0.5 | 16.9 |
| One, but punishment stays mild | 0.00 | 3.6% | 0.094 | 0.0 | 2.6 | 0.0 |
| One, with neither | 0.00 | 3.8% | 0.097 | 6.1 | 33 | 9.4 |

- **You were right that it has to be accounted for.** A ruler makes people seven times
  as resentful as a council of many. By itself that would breed some 35 times the
  robbers and 100 times the thefts. Policing and punishment bring both to nearly
  nothing.
- **They do different work.** Guards stop robbery. Hard punishment stops theft.
- **Nobody told them to be harsh.** The levy, the guards and the hardness all come
  from a ruler weighing what is best for the ruler.
- **Order has its price:** a levy of 4.6%, not 0.9%, and 6% fewer people (565 a
  village, not 600).
- So **section 19 was wrong that hard rulers breed robbers.** They breed people who
  would be robbers.

**Left free** (one country of 250,000, over 150 years):

| | Hardness | Guards, of the grown | Robbers, of 1,000 grown | Thefts a year, of 1,000 grown | Raids in a century |
|---|---|---|---|---|---|
| No guards (82%) | 0.01 | 0 | 0.7 | 0.8 | 5 |
| Under 1% guards (6%) | 0.06 | 0.5% | 0.3 | 0.6 | 19 |
| 1% or more, under a council (9%) | 0.20 | 2.2% | 0.4 | 0.3 | 52 |
| Ruled by one (4%) | 0.59 | 4.0% | 0.0 | 0.2 | 0 |

- **Those with guards under a council are raided most** because they hire guards
  where raids are common, not the other way round. That guards do help shows in the
  table before.
- **When a ruler has just gone,** the anger is still there and the guards aren't. Places
  still known as dictatorships have 2.1 robbers in 1,000 grown, though those with a
  ruler have none.
- **One ruler is rarer than before:** 3 to 6% of villages and towns after 150 years in
  countries of 60,000, and 5 to 12% after 200 years in countries of 100,000. Most
  captains go home.

**A famine** (food at twice, then three times its price; 6 runs of 50,000):

| Year | Robbers, of 1,000 grown | Thefts a year, of 1,000 grown | Places ruled by one, of about 80 |
|---|---|---|---|
| Before | 0.4 | 0.6 | 0.5 |
| First | 39 | 195 | 0.3 |
| Second | 15 | 1,268 | 0.2 |
| First after | 0.9 | 13 | 0.2 |
| Third after | 0.1 | 0.1 | **30** |
| Thirteenth after | 1.0 | 0.2 | 21 |

Crime is gone within two years. The rulers aren't: guards hired against the wave end up
as the captains' own, and a good third of the villages are ruled by one three years
later.

### Worth knowing

- **Crime feeds itself, slowly.** Guards cost a levy, some captains keep them, and both
  anger people. Without crime 2 in 1,000 adults have had enough, and that doesn't
  change in 200 years. With it they become 25 to 50, and robbers go from about 0.3 to
  between 1 and 3 in 1,000. Of two countries of 100,000 followed closely, one levelled
  off after some 80 years and the other was still rising after 200. To be watched
  once the agents decide for themselves.
- **It is finely balanced.** Conscience at 0.008 or 0.006, or a captain who can rule
  with slightly fewer guards, was the difference between 5% and 25% under one ruler after
  150 years. The numbers were chosen for a country that stays mixed. They aren't
  measured from anything.
- **Different from section 19, after trying it:** people think of crime from 0.12 of
  having had enough, not 0.25 (else nobody ever does in quiet times); caution counts in
  fear, not in conscience; nobody is quite without fear; robbery must be better than
  stealing, not only than work (else a tenth of all adults rob in a famine); and
  somebody can rob alone.
- **Speed: crime costs too much as it is.** With it the settlements add 21% to the agents'
  time, without it 6.5%. Of the difference, over half is only reading through everybody
  once more, which the stand-in must do and the agents needn't. The aim of 5% is still
  missed without it too.
- **What the stand-in can't do:** those hanged or banished live on and only rob no more,
  and those flogged come to no harm. With the agents' step 10 the `hanged` column will
  be real deaths. Robbers keep their trade and pay, here as there.
- **Left out:** a raid endangers everybody in the place alike, not those who are
  robbed; no council weighs feeding the hungry against hiring guards; no
  prisons (they were mostly for those awaiting trial).

### Tests

44 in all. `tests/order.rs` has: no crime, no guards and no rulers; robbers are people
of the place; one ruler against many, with and without policing and punishment; a
harder hand everywhere; and a famine. `World` checks every quarter that coins add up,
with those that robbers carry home.

## 21. Services: public, private or both (a design, January 2027)

**Asked:** what a city has to offer its people (police and whatever else restrains
crime, healthcare, water, infrastructure), and whether it should be private. This
section is the proposal, as it was made. You gave the go-ahead for it without a watch by
turns and a court. Section 22 has what was built and what came of it, which differs here
and there.

**In short:**

- **Neither all public nor all private.** It depends on the service. Where nobody can be
  kept from using a thing, nobody will pay for it alone, so it is public or it isn't
  there: drains, streets, guards. Where the user can be charged, either works, and then
  the question is who goes without.
- **Each council decides, service by service,** as it does with works and the levy. So it
  comes about naturally, and differs between places. It can also be held all private or
  all public, to compare the two on the same people.
- ~~The cheapest police is a full granary.~~ **This was wrong.** In the trial it did far more
  against theft in a famine than guards did, but the trial took a granary that halves the
  rise in price and costs nothing. Once it has to be paid for it doesn't (section 22).

### What a place has to see to

Nothing is forced on a council. A place without the service bears the third column.

| Service | From | Without it | Public or private? | Today |
|---|---|---|---|---|
| **Water:** shared wells, in towns a conduit from a spring | Any | More illness, for everybody | Public, with room for private: a well in one's own yard, carriers who sell it at the door | Wells, from the purse |
| **Drains, clean streets** | Town | More illness, the more the larger it is | Public. Nobody can be charged | Built, from the purse |
| **Streets, roads, bridges** | Hamlet | No plots for homes, dear goods | Public. A bridge can take a toll, so it may be private | Streets and roads, from the purse |
| **Order:** watch, guards, court | Hamlet | Theft and raids | Public | Guards (section 20) |
| **Granary** | Village | Famine, and the crime it brings | Public. A private store helps too, but sells when food is dearest | Not built |
| **Food for the hungry** | Village | The poorest die in a famine | Public, or a gift of the rich | The agents can take it (step 9); nobody gives it |
| **Healing** | Village | More deaths | **Either** | Mixed: the purse builds the house, the ill pay the fee |
| **Hospital** | Town | A little more illness | Mostly public | Built, from the purse |
| **School** | Village | Few read | **Either** | Mixed, as healing |
| **Mills** | Village | Dearer food | Private. With only one, its owner can ask too much, so the council may cap the price | Built, from the purse |
| **Homes, taverns, bathhouses, fairs** | Any | | Private | Homes. The rest is step 4 |

**Around 1300** it was mixed like this. London's conduit, begun about 1245, gave water
free at Cheapside, and carriers sold it on to houses ([Great
Conduit](https://en.wikipedia.org/wiki/Great_Conduit)). Venice paid doctors from the
late 13th century ([Ell, 1986](https://muse.jhu.edu/article/403191/pdf)), while a cure
in Bologna could be a private contract
([Pomata](https://web.stanford.edu/class/history13/Readings/pomata.html)). English
towns had to keep a night watch by a law of 1285 ([Statute of
Winchester](https://en.wikipedia.org/wiki/Statute_of_Winchester)).

### What restrains crime

Five ways. They suit different rulers, which is what makes them a choice:

| | Costs | Works best | Its danger |
|---|---|---|---|
| **A granary** | Filling it in good years | In a famine, when most crime happens | None when full; dear to fill when it is too late |
| **Watch by turns:** each household gives a few nights | No coins, but days of work | Where people stand behind those who govern. It catches thieves, and raises the alarm in a raid | None: no captain commands it |
| **Paid guards** (built) | Half a worker's pay each | Anywhere, even under a hated ruler | The captain may keep them, and rule |
| **A court:** neighbours judge | A hall and a clerk | Those robbed get something back, and punishment angers people less | A ruler would rather judge alone |
| **Hard punishment** (built) | Nothing | Against theft | It angers people |

So a village of equals should come to watch by turns and a court, and a ruler to guards
and the gallows. Today only guards and punishment are on offer.

### Three questions, not one

"Private or public" is really three things, and each can go either way:

1. **Who builds and owns it?** The purse, or somebody who earns from it and leaves it to
   their children.
2. **Who pays for its use?** The user, the purse, or the purse for the poorest only.
3. **Who sets the price?** The owner, or the council.

For each service a place would keep the **share of the price that the purse pays** (from
0, all private, to 1, free), and **for whom** (everybody, or the poorest).

- **A private owner** opens one when there are enough who can pay. So private services
  come to towns first, and to poor villages not at all. The price is what brings the
  owner most; a second one nearby brings it down.
- **Each on the council** weighs what the purse's share would bring *them* against their
  part of the levy, as with works now. The rich can pay for themselves, and would vote
  for little. The poor would vote for more, if they have a say.
- **Owners grow rich, and wealth has a say.** That is the missing way to rule by
  merchants, which has never come about so far (section 18).
- **Held:** `--services private` or `--services public`, everywhere or in one place, as with
  `--government`.

### Trials: what hangs on it?

Throwaway code around the settlements as built (section 20). Only the fee, or what a
service does, was changed.

**Who pays the healer and the teacher** (4 runs of 50,000 people; 20 years as usual, then
30 with the change everywhere):

| | People | Seen by a healer, of 1,000 a year | Grown who read | Who read, among the poorest fifth of 14 to 29 |
|---|---|---|---|---|
| As now: 20 farthings each | 57,100 | 314 | 5.8% | 1.0% |
| Healer free | 57,600 | 319 | 5.9% | 1.1% |
| Healer at three times the fee | 56,300 | 303 | 5.6% | 1.1% |
| Healer at six times | 55,100 | 286 | 5.4% | 0.8% |
| No healers | 54,400 | 0 | 5.9% | 0.9% |
| **School free** | 57,200 | 314 | **8.8%** | **3.4%** |
| School at three times the fee | 57,000 | 314 | 3.2% | 0.2% |

- **Healing can be private.** It matters much that there is a healer, and little who pays:
  even at six times the fee nine in ten still go. Free for all would cost 1.2% of all
  pay, about doubling the levy, for at most 1% more people. Free for the poorest fifth
  would cost about a quarter of a percent.
- **School is where it matters.** Free, half as many more read, and three times as many
  of the poor. At three times the fee hardly any poor child learns. It would cost 0.1% of
  all pay. Who reads may become a healer or teacher, and has a say by learning.

**What each is worth** (the same runs; the service does nothing any more, everywhere):

| | People after 30 years | Deaths of 1,000 a year |
|---|---|---|
| As now | 57,100 | 37.6 |
| No good water | 55,800 | 38.6 |
| No drains | 56,700 | 37.9 |
| No hospitals | 56,900 | 37.7 |
| None of these, and no healers | 51,900 | 42.0 |

Water is worth more than drains and hospitals together. That hangs on the guess
that wells take away a tenth of illness. One run of 50,000 differs from the next by
some 600 people, so drains and hospitals may be worth more or less than this. And it
only counts illness: with no levy at all, so that nobody builds, a country ends with
little more than half of the people and no towns (section 17).

**In a famine** (food at twice its price, then three times; 4 runs of 60,000):

| | Thefts of 1,000 grown, first and second year | Robbers of 1,000 grown | Of 1,000 of the poorest fifth, died in three years | Ruled by one, six years after |
|---|---|---|---|---|
| Nothing | 182, 809 | 42, 106 | 122 | 0% |
| Guards, as now | 185, 1,242 | 44, 17 | 115 | 31% |
| Food for the hungry, no guards | 182, 809 | 42, 110 | 115 | 0% |
| Guards and food for the hungry | 185, 1,245 | 44, 18 | 102 | 31% |
| **Granary** (half the rise in price), no guards | **25, 143** | 6, 48 | 98 | 0% |
| **Granary and guards** | **26, 180** | 6, 41 | 93 | 20% |
| (No famine) | 0.7, 0.8 | 0.3, 0.3 | 88 | 0% |

- **Food for the starving saves lives but stops no crime.** It cost about 1% of pay in the
  worst year and, with guards, saved nearly half of the poor who would have died of the
  famine. But those who steal and rob mostly aren't starving. They have lost their
  savings and can see where it ends.
- **A granary does both.** It keeps food within reach of everybody, so far fewer fall.
- **Guards stop robbers, hardly thieves,** and leave three villages in ten under a captain.

What is said of crime here rests on the stand-in for who turns to it, and has to be
measured again with the agents' step 10. (It has been: section 23.)
**What filling the granary costs isn't counted, and it turned out to matter most** (section
22).

### How it would be built

| | What | Needs from the agents |
|---|---|---|
| **a** | The council sets how much of the healer's and teacher's fees the purse pays. Granary, watch by turns, court | Nothing |
| **b** | Food for the hungry, and fees paid only for the poorest | Food: nothing. Fees: one small thing, that homes with less than so many coins don't pay |
| **c** | Owners: mills, water at the door, and step 4's taverns and baths. Price caps. Pay for guards, healers and teachers in the purse's service | Nothing. Payments are there since their step 9 |

It should come before step 4's taverns: they are then just one more private service.

### How we would know it works

| Test | What should happen |
|---|---|
| Held all private, and all public | Private: fewer of the poor read, a lower levy. Public: the other way round |
| Drains and guards, held all private | There are none |
| Many against a few | More is paid by the purse where many have a say |
| A village of equals, and one ruler | Watch by turns and a court; guards and hard punishment |
| A famine with and without a granary | Less crime and fewer deaths with it |
| One mill, and two | The second brings the price down; a cap does too |
| Owners | Some grow rich, and now and then merchants rule |
| Coins | Add up, with fees, pay and owners' earnings |

### Left out, unless you want them

Fire and rules against thatch; inspectors of weights, bread and ale; prisons; an orphans'
home; guards that the rich hire for themselves.

## 22. Services as built (January 2027)

(What is built still holds, and what councils choose. The numbers were measured with section
20's stand-in for crime, and some have changed. Section 23 has them anew.)

```
cargo run --release -p econ-settlements -- run --people 250k --years 150
cargo run --release -p econ-settlements -- run --services private
cargo run --release -p econ-settlements -- run --services "public in place 12" --chronicle 12
```

A run ends with a table of what places offer, who has it and who pays. In the settings,
`services` has the rest. Code: `services.rs`, and `payments.rs` for the coins that go to or
come from single homes.

### Who owns what

- **Streets, drains, wells and guards** are the purse's, or there are none. Nobody can be
  charged for them.
- **Mills, healer's houses and schools** can be the purse's or people's own. Anybody with
  coins to spare can take a part: an eighth of a mill, or half of a healer's house or a
  school. In a village the richest home has about 6,000 farthings and a mill costs 8,000,
  so hardly anybody could have a whole one.
- **Owners get what the others pay,** once the building is kept up, each quarter, as coins
  in their home. They leave it to their wife or husband, else to their eldest child there,
  else to the purse. So does who moves away.
- **At the founding** the mills and healer's houses belong to the homes that have most.

### What it costs

| | The user pays | At most |
|---|---|---|
| **Mill** | A toll on food | What the mill saves them, 3% of what food costs |
| **Healer** | The healer's 20 farthings, and something for the house if it is private | 6 more |
| **School** | The teacher's 20 farthings, and something for the school if it is private | 40 more |

- **Who has the only one asks the most people will bear.** With more of them the price
  comes down.
- **The council may cap it,** at a tenth more than what keeps the building up and brings the
  owner the usual return, 2.5% of its cost a quarter.

### What each council decides, every spring

| | Each who sits weighs |
|---|---|
| **Leave it to owners, or not** | The price they would pay against their part of the levy. A levy goes by what one earns and a price doesn't, so who earns little would rather pay the levy. The impatient would rather not tie up the coins |
| **How much of the healer's and the teacher's fee the purse pays,** from nothing to all | The same, and that some go without because of the price. The patient count that for more with schools |
| **A cap** | Nearly everybody is for one, but those who own much of it and speak for few others |
| **Food laid in** | How often food has been dear, as far as people remember, against what it costs to fill and what spoils, 2% a quarter |
| **Food for the hungry** | How attached they are to the place |

- **A farthing levied counts for more than a farthing,** the more so the more people
  grumble and the more is levied already. 15% of what the purse pays out on fees and food
  goes to clerks, or astray.
- **They would rather leave things as they are:** something else must be a quarter better.
- **The granary** buys food while it costs the usual, and sells a third of what it has each
  quarter at the usual price when food is a quarter dearer.

All of these numbers are guesses.

### What came of it

**Councils decide, or held one way** (4 runs each of 50,000 people, the last 30 of 60
years):

| | Councils decide | All private | All public |
|---|---|---|---|
| People | 57,100 | 56,300 | 54,900 |
| Seen by a healer, of 1,000 a year | 312 | 310 | 317 |
| Grown who read | 9.7% | 4.0% | 10.6% |
| Who read, among the poorest fifth of 14 to 29 | 3.8% | 0.6% | 4.2% |
| Levy | 1.6% | 0.8% | 4.8% |
| Villages and towns under one ruler | 2% | 1% | 24% |
| Mills, and healer's houses, that are private | 86%, 85% | 97%, 95% | 0%, 0% |

- **Left to decide, councils mix it:** private mills and healer's houses, and free schools. The
  purse pays 82% of what teachers ask and 28% of what healers do. That is close to what
  section 21's trials said was worth it, though no council is told so.
- **Either extreme is worse.** All private, few of the poor read. All public, the levy is
  three times as high, and a quarter of the places end up under one ruler.

**By who decides** (left free; 4 countries of 100,000, years 30 to 70):

| | The purse pays, of healing | Of schooling | Given to the hungry at most, of pay | Levy |
|---|---|---|---|---|
| Many | 28% | 81% | 0.8% | 1.6% |
| A few | 25% | 82% | 0.9% | 1.7% |
| One | 15% | 40% | 0.4% | 4.5% |

- **One ruler pays for half as much as the others,** and takes nearly three times the levy.
- **Between many and a few there is hardly a difference.** Those with a say earn about the same
  as the others, so they have no other interest. Left free, that is. Held for 40 years, a few
  pay for 66% of schooling and many for 80%.

**In the long run** (2 countries of 200,000, after 150 years):

| | People | Levy | Many | A few | One |
|---|---|---|---|---|---|
| Before services | 240,500 | 1.6% | 61% | 31% | 8% |
| **Councils decide** | 234,500 | 2.3% | 69% | 16% | 15% |
| All private | 225,100 | 1.3% | 38% | 55% | 8% |

- **Free schools spread the say.** Who reads has more of it, so fewer places are run by a few
  families. Paying for schools alone does this, and paying for healers alone doesn't.
- **But twice as many places come under one ruler.** The levy is higher, and people are more
  resentful: 0.040 in democracies, not 0.026. More of them turn to crime, more guards are
  hired, and more captains keep them. Without crime nobody rules alone. **So it hung on the
  stand-in for who turns to crime, and is gone without it** (section 23).
- **It has 2.5% fewer people than before services.** So for the number of people alone, they
  don't pay. Two countries are few, but both say the same. (**This is gone too:** section
  23 has 245,100.)

**A famine** (food at twice, then three times its price, after 30 years; 4 runs of 50,000):

| | Food, in times the usual | Died in 3 years, of 1,000 of the poorest fifth | Thefts of 1,000 grown, first and second year | Levy before it | People 8 years later |
|---|---|---|---|---|---|
| No famine | 1.0, 1.0 | 88 | 1, 2 | 1.5% | 56,300 |
| No food laid in or given | 1.9, 2.8 | 125 | 356, 1,461 | 1.6% | 53,300 |
| **As councils decide** | 1.9, 2.8 | 114 | 326, 1,443 | 1.5% | 53,300 |
| A quarter's food laid in everywhere | 1.8, 2.7 | 112 | 470, 1,365 | 2.7% | 52,700 |
| Three quarters' food everywhere | 1.5, 2.6 | 107 | 334, 1,091 | 5.1% | 51,500 |

- **Granaries don't pay, and section 21 was wrong about them.** They save some of the poorest
  in a famine. But one large enough to matter takes three times the levy in all other
  years, and the country ends with fewer people, not more. Against theft they do little or
  nothing until they hold several quarters' food.
- **Councils find that out by themselves.** Fewer than one in a hundred keeps a granary, until
  there has been a famine. Then they lay food in, for as long as people remember.
- **Food for the hungry does nearly as well,** and costs nothing in ordinary years.

**Owners** (4 runs of 50,000):

| | Councils decide | All private |
|---|---|---|
| Owners in a village or town | 5.5 | 13.6 |
| They earn from it in a quarter, beside their pay | 61, beside 151 farthings | 53, beside 154 |
| Coins in their homes, against the others' | 1,069 and 1,018 | 1,119 and 1,005 |
| Seats they have, against their share of the grown | 4%, 1.2% | 7%, 3.0% |
| Tolls, of what food costs | 1.1% | 2.2% |

- **They earn two fifths more than others but don't grow rich,** since people spend what they
  have beyond a cushion. That is the agents' side. So **merchants still never rule.**

**Speed:** services add about 2% to the agents' time. The settlements add 10% in all without
crime, and 32% with it (500,000 people). Before this step that was 7% and 29%, measured the
same way on the same day. (The 21% in section 20 was from another day.) The aim is still 5%.

### Set right on the way

1. **Councils forgot what a levy does to people.** At first they weighed a farthing levied
   like a farthing paid as a price, paid for nearly everything, and there were three
   times as many risings and rulers as before. Now it counts for more, as it does where they decide what to take for
   themselves.
2. **Owners kept building mills under a cap,** as each new one raised the price the cap
   allowed. A price only pays for as many as there is use for now.
3. **Councils raised a levy for the granary while food was too dear to buy.**

### Tests

52 in all. New in `tests/services.rs`: held public and held private; owners live where what
they own stands, and get what others pay; granaries take some of the price off in a famine
and cost much in other years; and places lay in food once they have known one. Smaller ones
beside the code: one mill, two, and a cap; who earns little would rather pay a levy; what a
granary buys and sells; and who inherits. `World` checks every quarter that coins add up,
with fees, tolls, earnings, and what the granary buys and sells.

Two older or planned tests are looser than first written. In a famine robbers are most in its
first year now, not its second, so the test takes the worse of the two. And the shares who
read, public against private, differ by more than half, not twofold, after 40 years.

### Worth knowing

- **"Held private" goes for what one can charge for.** The purse still sees to streets, drains,
  wells and guards. With nothing public at all a country has about half the people and no
  towns (section 17).
- **The purse doesn't buy back** what people own. A council that wants a public mill waits
  until the owners leave or die without heirs, or builds its own.
- **The purse pays for everybody or nobody.** Only for the poorest would cost far less, but
  needs something small from the agents: that homes with little don't pay the fee.
- **Left out:** water sellers and wells of one's own, private bridges and granaries, pay for
  healers and teachers in the purse's service, a watch by turns, a court.

## 23. Crime by each person, policy by each place (January 2027)

**Decided:** crime happens with each person. What is the settlements' is policy, such as how
many guards to hire.

```
cargo run --release -p econ-settlements -- run --event "year 21: food x2" --event "year 22: food x3"
cargo run --release -p econ-settlements -- run --guards 20
cargo run --release -p econ-settlements -- run --punishment 100
```

`--guards` and `--punishment` are new or changed: they hold a policy everywhere, to see what
it does. Code: `order.rs`. The stand-in (`tempted.rs`) and the bands (`raids.rs`) are gone.

### Where the line runs

| Each person (`econ-agents`, its step 10) | Each place |
|---|---|
| Whether to rob others this quarter. Only who has had enough thinks of it, and weighs what it brings against conscience and the risk | **How many guards** it hires |
| | **How hard it punishes** |
| | What it levies, and what it gives back (services, food for the hungry) |

A place tells its people two numbers, and is told who robbed:

- **What it brings:** a fifth of what an average home there holds, about a quarter's pay.
- **The risk:** the chance of being caught, times how bad that is. In a small place neighbours
  tell, unless they resent those who govern: about 1 in 6 is caught in a village of 600,
  and 1 in 30 in a town of 4,000. So the larger a place the more it needs guards. They
  catch up to half by themselves.

What follows is only carried out: each robber takes from one home of their own place, and
gets the coins a quarter later. Who is caught pays, or hangs where the hand is hard. That
is a real death now. Each robber has a chance of 1 in 20 to kill somebody.

**Taken out:** stealing beside robbery, bands that meet at the market, raids on other places,
banishing and flogging. They were things people do, or needed what the agents don't have.

### What each policy does

**A famine** (food at twice, then three times its price, after 20 years; 4 runs of 50,000):

| Held everywhere | Robberies a year, of 1,000 grown, first and second year | Taken in the second, of all pay | Levy before it | People 8 years later |
|---|---|---|---|---|
| **As councils decide** | 23, 160 | 4.9% | 1.3% | 53,200 |
| No guards | 23, 234 | 7.4% | 1.3% | 53,200 |
| 5 guards in 1,000 grown | 10, 129 | 3.8% | 1.5% | 53,200 |
| 10 guards | 5, 79 | 2.2% | 1.8% | 53,000 |
| 20 guards | 2, 40 | 0.9% | 2.3% | 52,800 |
| 40 guards (and punishment gets hard by itself) | 0.4, 6 | 0.1% | 5.6% | 51,800 |
| All who are caught hanged | 5, 22 | 0.9% | 1.3% | 53,300 |
| 20 guards, and all who are caught hanged | 0, 0.3 | 0.0% | 2.4% | 52,700 |

- **Guards work.** Five in 1,000 halve robberies as they begin, ten halve them again.
- **Kept in all years they cost more than they save.** In ordinary times there are 0.1 to 0.3
  robberies a year among 1,000 grown people. So councils hire nobody then, and they are
  right.
- **They hire once it has begun,** from nobody to 18 in 1,000 by the second year, and have sent
  nearly all home within eight. So they are always a year late.
- **Hanging is the cheapest policy, and no council of many wants it.** It could be one of
  theirs. In the second year it hangs 2.4 in 1,000.

**Who governs** (all places held to it; 4 runs of 50,000, the last 40 of 50 years):

| | Robberies a year, of 1,000 grown | Guards, of 1,000 grown | Hardness, 0 to 1 | Levy |
|---|---|---|---|---|
| Many | 0.15 | 0 | 0.00 | 1.2% |
| **One** | **0.02** | **38** | **0.90** | **4.7%** |
| One, but guards catch nobody | 0.30 | 38 | 0.90 | 4.7% |
| One, but punishment stays mild | 0.13 | 36 | 0.00 | 4.2% |
| One, with neither | 0.80 | 37 | 0.00 | 4.4% |

**Harsh rulers still have to be accounted for by themselves.** Their people would rob five times
as often as under many. Guards and the gallows bring it to a seventh.

### What it changed

**In the long run** (2 countries of 200,000, after 150 years without bad years):

| | People | Levy | Many | A few | One |
|---|---|---|---|---|---|
| With the stand-in (section 22) | 234,500 | 2.3% | 69% | 16% | 15% |
| **Now** | 245,100 | 1.5% | 88% | 12% | 0% |

- **Nobody rules alone in ordinary times.** Without robbers there are no guards, and so no
  captain to keep them.
- **After a famine some do.** Of three countries with two famines each, 2 to 9% of villages and
  towns fell to a captain within five years. Half of them were free again after some
  fifteen years, and nearly all after forty. In a century 15 to 23 captains seized power,
  and some 320 sent the guards home.
- **Leaned towards force** (`--lean "force 3"`) it is 46 to 49% after a famine, and still nobody
  without one. Held to it, all are, as before.

**Services, measured again** as in section 22 (4 runs of 50,000, the last 30 of 60 years):

| | Councils decide | All private | All public |
|---|---|---|---|
| People | 57,600 | 56,200 | 57,200 |
| Grown who read | 9.9% | 4.0% | 10.8% |
| Who read, among the poorest fifth of 14 to 29 | 3.7% | 0.8% | 4.6% |
| Levy | 1.4% | 0.7% | 3.4% |
| Villages and towns under one ruler | 0% | 0% | 0% |
| Mills, and healer's houses, that are private | 83%, 82% | 97%, 96% | 0%, 0% |

- **All public is no longer so bad.** It costs more than twice the levy, but no place ends up
  under one ruler for it. That came from the stand-in.
- **Services are worth it in the long run.** With councils that decide there are 245,100
  people after 150 years, and 228,200 with all private (2 countries of 200,000 each). All private,
  60% of places are run by a few families, not 12%, since fewer people read.
- **Who owns mills** earns two fifths more than others and still doesn't grow rich.
- **Granaries still cost more than they are worth.** In the famine of section 22:

| | Died in 3 years, of 1,000 of the poorest fifth | Robberies of 1,000 grown, first and second year | Levy before it | People 8 years later |
|---|---|---|---|---|
| No famine | 89 | 0.1, 0.1 | 1.4% | 56,600 |
| No food laid in or given | 126 | 28, 144 | 1.3% | 53,700 |
| **As councils decide** | 114 | 29, 142 | 1.4% | 53,900 |
| A quarter's food laid in everywhere | 102 | 29, 125 | 2.1% | 53,700 |
| Three quarters' food everywhere | 98 | 26, 148 | 3.9% | 53,300 |

**Governments, measured again** as in section 18:

- **The same villages held as dictatorships** have 7.3% fewer people after 40 years than as
  democracies (±0.2, 12 pairs of runs), and a levy of 4.7%, not 1.2%. It was 9.1%.
- **Against step 2's fixed rule,** councils cost a country 1% of its people after a century, not
  3% (2 countries of 200,000), with a levy of 1.4%, not 0.8%.
- **Between many and a few** there is still hardly a difference. They pay for 84% and 86% of
  schooling, and levy 1.3% and 1.5%.

**Speed:** the settlements add 9% to the agents' time, where it was 18 to 19% before this step,
measured the same day on the same machine. What crime adds is too small to tell from one run
to the next. (The machine was slower than the day before, which makes the share look smaller
than section 22's 32%.) The aim is still 5%. What is left is mostly the spring meeting.

### Tests

50 in all. `tests/order.rs` is written anew: nobody robs, and nobody is guarded against; whoever robs is
told by the agents, and each robbery is seen to, paid for or hanged for; a famine brings a
wave of robberies and of guards, and both pass; guards and a hard hand each keep people from
robbing, and guards cost a levy; and one ruler against many, with and without policing.
In `tests/governing.rs` the century left free has a famine now: nobody rules alone before
it, some do after, and most of those are gone by its end.

### Worth knowing

- **Who is to hang and moves away that same quarter gets away.** 3 of 71 did.
- **People rob in their own place only.** So a harsh ruler's people don't trouble their
  neighbours any more, as they did in section 20.
- **Crime in a famine is still a great deal:** in the worst year 4 in 100 grown people rob in a
  quarter. The agents' `conscience` and `robs_above` are what to change, or `takes` here.
- **Councils look back, not ahead.** They go by what was robbed lately. None keeps guards because
  it remembers a famine, as they do with food.
