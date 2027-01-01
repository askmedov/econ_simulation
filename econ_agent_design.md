# People who each decide for themselves: a design

Status: **steps 1 to 9 built** (section 11): people live, and decide
on healers, saving, their trade, where to live, whom to marry, whether to have
children, school, and how much to rest. The code is in
`rust/econ-agents`. One more step, people who turn to crime (10), is proposed in
section 12 and not built. Written December 2026, last changed January 2027.

- **Decided** marks what the user has settled.
- The rest is proposed, and open to change.
- Every number is a starting guess to calibrate, except what was measured:
  the timings in section 9 (a trial with made-up people) and the results in
  section 11.

An earlier version had families decide, inside the existing engine. It is in
the git history (commit `f6ebd29`).

## 1. The idea

A small simulation of its own, made of individual people. Each has an age,
health, schooling, a trade, a place, wealth, a family and a mind. Every
quarter each grown person looks at their own life, works out how satisfied
they are, and decides what to do: see a healer, study, change trade, move,
save or spend, marry, have a child, or carry on.

Nobody decides for a group. How many people leave a village or take up
weaving is only the sum of what each one chose.

**Decided:**

1. It **stands alone**, independent of the existing engine, for now.
2. **Each person decides for themselves.** No row stands for several people,
   and no rate is set for a place and then shared out.
3. Everyone decides **every quarter**, and it must be quick: hundreds of
   thousands of people first, then a start with about **10 million** that may
   grow threefold in a century.
4. The setting is still an economy of around 1300.
5. No divorces for now.
6. People pay healers a small fee.
7. People judge security, family and standing half against their own past
   and half against their neighbours.
8. Rest waited until there was a time budget. It came with schooling, in
   step 5.
9. Married couples share one purse, and both must agree on moving and on
   children.
10. **Decisions take time, and people differ in how long.** Each person is
    born more or less decisive: the decisive jump at a chance, the hesitant
    need a bigger gain or a few quarters. Chance plays a part.
11. Herding is allowed: people do rush to the same good place.
12. **This work covers the agents only.** Prices, pay, openings, harvests and
    events come from outside. The agents take them as given and answer with
    what they want. The economy, and interactions between agents, are
    separate work.
13. **Goods count toward standing,** beside what a person holds. Otherwise
    nobody would have a reason to buy any.

## 2. What differs from the existing engine

| | Existing engine | This one |
|---|---|---|
| Who decides | Rules for a whole place, or a family | Each grown person |
| A row of people | Can stand for many (`count`) | Always one person |
| How many leave | A rate for the place, shared out | The sum of personal choices |
| Changing trade | Workers let go and placed by chance | A person applies for an opening |
| Step | A month | A quarter |
| World around | Lords, credit, councils, towns, crafts | None: conditions are handed in (section 8) |
| Answers | What an event does to a region | How people's own choices add up |

It shares no code with the existing engine and changes none of its results.
If it works well, the two can be joined later through the narrow door in
section 9.

## 3. One person

| | What is held | Changes by |
|---|---|---|
| Age | In quarters | Time |
| Health | 0 to 1 | Food, warmth, illness, age, healers |
| Schooling | Quarters taught, and whether they read | Study |
| Days | How they divide them between work, rest and school; an office takes some | Their decisions, and the office |
| Trade | Which one, or none | Choice, if there is an opening |
| Experience | Quarters in the present trade | Work; starts again on changing |
| Place | Where they live | Moving |
| Wealth | Coins, a store of food, and goods, which wear out | Pay, spending, gifts, inheritance |
| Family | Spouse, mother, father, children at home | Marriage, birth, death |
| Traits | Decisiveness, caution, patience, thrift, attachment, ambition | Drawn at birth, near the parents' |
| Expectations | What they are used to, by part of satisfaction | Slowly, with experience |
| Hopes of pay | What they think each trade pays (the same for all in a place: it is common talk) | What they see, over some quarters |
| Saving | How many quarters' living they would keep; a home keeps the average of its grown people's | Their decisions |
| On their mind | The change they are thinking of, and how strong the urge is | Each quarter's thinking (section 6) |
| Plan | A course begun, or a pause after a big change | Their decisions |
| Satisfaction | By part | Worked out each quarter, never set |
| Office | None, on the council, guard, captain or ruler | Whoever runs the place gives and takes it; ends with death or moving |
| Grievance | How they feel about being governed, 0 to 1 | What is taken of their pay; fades |

**Children** under 14 don't decide. Their parents feed them and choose
whether they help at home, go to school (from 7) or are apprenticed (from
12). From 14 they decide for themselves, and may leave home.

**Couples** are two people with two minds.

- They share one purse, one store of food and one home.
- What touches both (moving, having a child, a small child's schooling)
  needs both. One proposes once their own mind is made up; the other agrees
  unless it leaves them clearly worse off.
- Everything else (trade, study, the healer) each decides alone.
- Small children go where their parents go.

## 4. Satisfaction

| Part | Measured by |
|---|---|
| Food and warmth | Share of need met this quarter |
| Health | Own health |
| Security | Quarters they could live on what they hold |
| Family | Married or not, children living, recent deaths |
| Standing | Wealth (what they hold and the goods they own), trade and schooling against neighbours |
| Rest | The share of their days they rest |

Each part runs from 0 to 1. Needs come first, so they multiply the rest:

> satisfaction = food and warmth x health x (weighted average of the other
> parts)

- Food, warmth and health are judged against need: nobody gets used to
  starving. The others are judged half against the person's own past, half
  against people of their place.
- What people are used to rises faster (about a year) than it falls (about
  three), so a loss hurts for longer than a gain pleases.
- Traits tilt the weights: the thrifty care more for security, the ambitious
  for standing.

## 5. How a person decides

One question answers every choice: **"how satisfied would I be if I did
this?"** The same small function scores every option, with only what the
option changes put in: other pay, another place, fewer coins, better health.
That keeps choices comparable, new ones easy to add, and the whole thing
fast.

> score = satisfaction expected over the years ahead that I care about
>         - what it costs me now - the risk, as I feel it

Patience sets how many years count, caution how much risk weighs, attachment
the cost of leaving.

Each quarter, a person:

1. **Looks** at their own state and at what their place shows: prices, pay,
   openings, the healer, the school.
2. **Lists** at most about a dozen options they can really take:

| Choice | What they weigh | Costs | Can be refused because |
|---|---|---|---|
| Carry on | Life as it is | Nothing | Never |
| See a healer | Better health | A fee | No healer, or the healer has no time left |
| Study | Standing, better work and better trades later | A fee, and pay (or a child's help) lost now | No seat left, or a parent says no |
| Rest more or less | Rest against pay | Pay, or rest | Never |
| Apprentice a child | A better trade, learned by 14 | A master's fee, and the child's help | No opening, or a parent says no |
| Change trade | The best one or two trades open here | Experience | More want it than there is room |
| Move | About three places they have heard of | The journey, kin, experience | No home there |
| Save more or less | Safety later against comfort now | Comfort, or safety | Nothing spare |
| Marry | Three people they have met | Setting up a home | The other says no, no home, too little saved |
| Have a child | Family against food and coins | Food | Spouse unwilling, age, health |

3. **Scores** each option.
4. **Thinks it over.** The best option, with a little chance in how each
   looks that day, is what they have on their mind. Whether they act on it
   now, later or never is section 6.

**One big change at a time** (trade, place, a course of study), then a pause
of about two quarters. Healer, saving, marriage and children can come beside
it.

**Nobody knows everything.** People hear of a few places and meet a few
people, not all of them. That is truer to life, and it keeps each person's
work small however large the country.

## 6. Making up one's mind

Being dissatisfied is not yet deciding. Each person carries an **urge** to
make the change on their mind, and acts once it passes their **threshold**.

> urge = 0.7 x last quarter's urge + the gain they see now + a little chance
>
> they act when: urge > their threshold x how big a step it is

**Decisiveness sets the threshold.** It is drawn when a person is made: near
the parents' for a child, from the whole range for the first people. A
typical threshold is 0.036 (in points of satisfaction, 0 to 1), set in step 2
to suit the gains people really see: a trade that pays 40% more is worth
about 0.02 to them. Four people in five have between half and about double
that. It is a trait of its own,
apart from caution: one can fear risk and still decide quickly.

**Bigger steps need more:**

| Step | Size |
|---|---|
| Save more or less, rest more or less | 0.1 |
| See a healer | 0.2 |
| Change trade, apprentice a child | 1 |
| Study | 1.25 |
| Move, marry | 1.5 |

Children are different: they come unless a couple hold back, which either of
the two does if another child would leave them worse off by a tenth of their
threshold (section 11, step 4).

The small steps are decided on the spot: if the gain passes the
threshold this quarter, they do it, whatever else is on their mind. Only the
big ones build up an urge, one at a time. The wish to marry is an urge of its
own beside it.

**What this gives**, for changing trade and leaving chance aside:

| Gain they see | Decisive (threshold 0.02) | Typical (0.04) | Hesitant (0.08) |
|---|---|---|---|
| Small: 0.008 | Fourth quarter | Never | Never |
| Fair: 0.03 | At once | Second quarter | Fifth quarter |
| Great: 0.09 | At once | At once | At once |

- **A small gain never moves most people.** The urge fades by itself, so it
  levels off at about three times the gain. That is habit.
- **A great need moves everyone.** In a famine even the hesitant leave within
  a quarter or two.
- **Chance** nudges the urge up or down each quarter, so two people alike in
  everything may act in different quarters, and somebody near the edge
  sometimes jumps.
- **Second thoughts.** If life improves, the gain shrinks and the urge fades.
  If the chance is gone (the opening filled, the person married), or another
  option looks better, half the urge carries over to the new one: they are
  still restless.
- **What is on their mind stays on their list.** A place someone is thinking
  of moving to is weighed again next quarter, along with newly heard ones.

**Herds come in waves.** When a village does well, the decisive arrive first.
The rest follow over the next quarters, or find the openings filled and the
pay fallen, and think again. That is how a rush looks in life, so nothing
is done to prevent it.

It costs almost nothing: two small numbers a person (the change on their
mind and the urge) and one comparison.

## 7. A quarter

One place at a time, each core taking a place of its own:

| Step | What happens |
|---|---|
| 1. Live | Its people work, are paid, eat, fall ill, are born and die |
| 2. Sum up | The averages of the place's people, for judging against neighbours |
| 3. Decide | Everyone there looks, scores and puts in a request |
| 4. Settle | Requests are granted as far as the openings given allow, and carried out |

Then, once, between places: homes are promised to those who asked to move.
They set out as the next quarter begins. The conditions for the next quarter
come from outside (section 8).

**Deciding only reads; settling only writes.** While a place's people decide,
nobody changes anything, so the order they are taken in can't matter. They
see their own place as it stands and **other places as they were last
quarter**. News takes time to travel, and so no place has to wait for
another. In settling:

- **Openings, healers and school places** go to those they suit best (most
  experienced, most ill, longest waiting), and chance breaks ties. The rest
  stay as they are and may try again next quarter.
- **Marriage** needs both to say yes, and a home. Homes go to new couples
  first, and what they leave to newcomers.
- **Moves** are settled last, between places. If a place has no home
  left, the last to be taken stay where they were.

Refusals matter: a trade everybody wants fills up, so the next person thinks
again.

## 8. What is handed in, and what comes back

The agents are a part, not a whole economy. Each quarter, for each place:

| Handed in | Comes back |
|---|---|
| Price of food, firewood and goods | How much of each was bought, and the coins spent |
| Pay in each trade | Who worked in each trade, and how well |
| The levy: the share of all pay that is taken | How much was taken, and the grievance people hold |
| Who holds an office | Who died or left in office |
| Openings in each trade, and what a master asks | How many wanted in, how many got in, and how many were apprenticed |
| Room with the healer and the teacher, and their fees | How many came, and the fees paid |
| Homes to be had, and how many newcomers are let in | Who came and who left, and how many lodge with others |
| How much illness is about, and danger: the share a plague or a war kills in the quarter | Births and deaths |
| Coins to and from the homes of named people | What was paid and taken, and what couldn't be |
| Food for those who can't buy it | How much was used, and how many people it reached |
| How much a day's rest gives, and how fast grief passes | |

- **Five trades:** farming, woodcutting, crafts, healing, teaching. Three more
  (building, innkeeping, guarding) are there only where pay and openings for
  them are handed in.
- **Coins** come in as pay and go out as spending. The agents account for
  every one; where they go next is not their affair.
- **A person's own family is built here:** marriage, children, sharing a
  purse, inheriting, moving house. Any other dealings between agents (trade,
  hiring, lending, passing on news) are separate work.
- **What the agents don't work out:** harvests, prices, pay, how many
  openings there are, events.

**For testing, a stand-in** hands in fixed numbers. It has no market in it. A
real economy, the existing engine or a new one, can take its place later.

**A script** changes what is handed in, whoever hands it in: "year 5: food
x3" (section 11, step 6).

Without a council nobody pays for the poorest, so everyone pays the healer's
fee for now.

## 9. Making it fast

### What it has to do

Starting from 10 million people and growing to 30 million over a century is
about 20 million people on average, for 400 quarters: **8 billion
decisions.** The time to beat is 300 ns for one person's quarter on one core
(a century in 10 minutes on 4 cores), and the target 100 ns (3.5 minutes). A
nanosecond, ns, is a billionth of a second.

### The trial (December 2026)

Throwaway code with made-up people of the real size (64 bytes) and made-up
rules of about the real weight. Each quarter everybody worked, ate, aged,
fell ill, gave birth, died, and scored 13 options, each now and in the years
ahead. About 0.9% changed trade and 0.9% moved a quarter. On 4 cores of a
2.1 GHz Xeon. Every way of doing it gave the **same results to the last
bit**, so they did the same work.

**How people lie in memory** (10 million, 4 cores; ns for one person's
quarter on one core):

| | One person at a time | 16 at once |
|---|---|---|
| Scattered about, found by pointers | 207 | 108 |
| **One record a person, side by side** | 140 | **69** |
| Blocks of 16 people | 141 | 72 |
| A column for each attribute | 145 | 79 |

(Here only those with a reason weighed their options: see below.)

**How the scoring is done** (30 million, everybody weighing everything):

| | ns | A quarter | A century, growing from 10 to 30 million |
|---|---|---|---|
| One person at a time | 210 | 1.6 s | 7.0 min |
| 16 at once, left to the compiler | 136 | 1.0 s | 4.5 min |
| **8 at once, by vector instructions** | **94** | **0.71 s** | **3.1 min** |
| 16 at once, by vector instructions | 98 | 0.74 s | 3.3 min |

(The century is reckoned from the quarter, not run.)

**The rest:**

| Question | Answer |
|---|---|
| 500,000 people? | 0.012 s a quarter |
| Only those with a reason weigh everything? | 67 ns against 98: a third less |
| One place at a time, or step by step over everybody? | 98 against 105 ns at 30 million; 69 against 88 at 10 million |
| More cores? | 4 cores do 3.7 times the work of one |
| Rules twice as heavy (25 options)? | 163 ns, 8 at once; 383 ns one at a time |
| Memory at 30 million? | 2.8 GB a run, so a pair fits in this machine's 15 GB |
| Does it slow as people are born, die and shuffle? | No: 85 ns after 100 years at 500,000 (but see "Room to grow" below) |

Timings repeat to within about a tenth, so gaps smaller than that, such as
records against blocks, mean nothing.

**What it can't say.** The rules were made up, and there was little of the
market in it. The real ones may well be heavier; the trial shows there is
room for about twice the weight before the 300 ns limit comes near.

### What it settles

1. **Rust**, in a crate of its own (`rust/econ-agents`), needing none of the
   others.
2. **One record of 64 bytes a person, side by side**, by place and by home.
   It is the simplest way and none was faster. The blocks of 16 proposed
   before are dropped.
3. **Everybody weighs everything, every quarter.** It fits the target, so
   nobody has to be passed over. Letting only those with a reason weigh
   everything is kept in reserve, for a third more speed.
4. **Eight people scored at once.** Each rule is written once and used for
   one person or eight, with the same results: one for finding mistakes,
   eight for running. Ordinary PCs have these instructions; sixteen at once
   was no faster.
5. **No assembly.** Vectors twice as wide gained nothing, so the arithmetic
   is no longer what holds it back, and arithmetic is all that assembly
   could speed up. It wasn't tried.
6. **No graphics card for now** (this machine has none to try).
7. **One place at a time, start to finish.** A small gain now, larger as
   steps are added, since each step would go over everybody again.

And, as before:

- **Homes hold the family.** The purse, the food store, the couple and their
  small children belong to a home. No searching memory for a spouse.
- **Dates in place of counters** (born in quarter 812), and small whole
  numbers where they are enough (traits, the parts of satisfaction).
- **Shared work once a place:** pay by trade, averages, the places heard of.
- **Whole numbers for coins and totals**, so that sums come out the same on
  any number of cores.

**Room to grow.** The trial gave each place a fixed room, a quarter more than
its people. Over a century places filled up and moving stopped. The real one
must let places grow: each takes room in small lots (of 64 people, say) and
asks for another when it is full.

**Rules are written for one person, away from the layout.** A rule says "I,
with my coins and my fears"; how people lie in memory is hidden behind it.
The trial ran one set of rules on four layouts this way, so either can still
be changed without the other.

**Luck of their own.** Each person's chance comes from the run's seed, who
they are, the quarter and the question asked. So a run gives the same result
on one core or eight, and two runs with and without an event share all their
luck until the event touches someone.

**The narrow door.** People see the world only through what is handed in, and
touch it only through what comes back (section 8). So any economy that can
give the one and take the other can hold them, the existing engine included.

## 10. How we would know it works

| Test | What should happen |
|---|---|
| One person, fixed conditions | The ill and well-off see a healer; the poor put it off; the young study and the old don't; the hungry move |
| Alone or in a crowd | A person decides the same whatever order people are taken in |
| Cores | The same result on one core and on four |
| Coins and people | Every coin that comes in is held or spent; people add up |
| Steady conditions | People, trades and satisfaction settle and don't drift for 100 years |
| Variety | People in the same spot with different traits choose differently |
| Decisiveness | Given the same chance, the decisive act quarters earlier, and small gains move only them |
| A village that does well | People come in a wave over several quarters, the decisive first |
| Food dear for a year | Many more move, the best off least (the poorest can't all pay the journey); marriages and births fall, then recover |
| Many die, and pay is raised | The widowed marry again, and people have more children. (Empty homes alone draw few: see step 6) |
| Pay in crafts halved | Craftsmen change trade over some quarters, not at once |
| Speed | Timed at 500,000, 10 and 30 million people at every step; a step that slows a person's quarter past 300 ns is not done |

**Herding is expected, but should look like life.** A rush should build up and
die down over several quarters. What would be wrong is a whole country
swinging back and forth in step, year after year, and never settling. If the
100-year run shows that, the first things to look at are how far
decisiveness differs, how fast the urge fades, and the pause after a big
change.

## 11. Order of work, once agreed

0. **The trial** (section 9). Done.
1. **People and time.** Built; results below. Nobody decides anything yet.
   - The person, the home, and places that can grow (sections 3 and 9).
   - A quarter of life: ageing, earning and eating at the pay and prices
     handed in, health, illness, births to couples, deaths, inheriting.
   - Satisfaction by part, and what people are used to (section 4).
   - A stand-in with fixed conditions, and a report: people, ages, health,
     satisfaction, coins.
   - Checks: people and coins add up, the same results on one core and on
     four, deaths by age as set, a hungry quarter lowers health and
     satisfaction. Timed at 500,000, 10 and 30 million.
   - No new marriages yet, so births fall off as couples age: it can be
     judged over some years, not a century.
2. **Making up one's mind.** Built; results below. The scoring, the urge and the threshold, with
   the healer, saving and changing trade. Timed again.
3. **Moving.** Built; results below.
4. **Marriage and children.** Built; results below. From here on a century
   can be judged.
5. **Study and apprenticeship,** with the time budget and rest. Built;
   results below.
6. **Changing conditions** by a script, and paired runs with and without
   them. Built; results below.

7. **Choosing a place to live** by more than pay, with the settlements in
   mind. Built; results below.
8. **Being governed, and governing:** the levy, grievance, offices, and what
   life in a place offers. Built; results below.
9. **What buildings and owners need:** coins to single homes, food for the poor,
   better rest, comfort in grief, three more trades. Built; results below.

With the first six the agents stand on their own. What else they need to live
in settlements is in section 12. **Handled separately:** an economy
around the agents, with land and workshops, and dealings between agents, such
as lending, contacts and rumours.

### Step 1: what was built and measured (December 2026)

To run it, and to time it (from `rust/`):

```bash
cargo run --release -p econ-agents -- run --people 500k --years 20 --event "year 10: food x3"
```

```bash
cargo run --release -p econ-agents -- time
```

**Speed** (4 cores of a 2.1 GHz Xeon):

| People | A quarter | One person's quarter, on one core | Memory |
|---|---|---|---|
| 500,000 | 0.005 to 0.006 s | 42 to 48 ns | 44 MB |
| 10 million | 0.11 s | 42 to 43 ns | 0.8 GB |
| 30 million | 0.30 to 0.31 s | 39 to 41 ns | 2.4 GB |

One person at a time in place of eight takes 78 ns. The target is 100 ns with
everything in, so about 60 are left for deciding, moving and marrying. In
the trial scoring alone took much of its 94, so this will need watching.

**Checks**, all passing (`cargo test -p econ-agents`):

| Check | Result |
|---|---|
| People, families, homes and coins add up | Every quarter for 20 years; every run also stops if people or coins don't |
| The same result on 1, 3 or 4 cores, by ones or by eights | To the last bit, in good times and bad |
| Deaths by age | 99.5% of the table's over all ages; each age group within a tenth |
| Births | 96% of what wives in good health would have |
| A long hunger | Health falls below half and satisfaction to almost nothing, over three times as many die, births halve; health is back within six quarters |
| Used to it | Most of a gain is got used to in 4 quarters, of a loss in 12 |
| Places | Grow past what they were founded with, and can die out |

**A run of 500,000 for 20 years** with food three times as dear in year 10:
satisfaction holds at 0.43, falls to 0.37 in the dear year, rises to 0.44 the
year after and settles again. Only 2% go hungry that year, because homes live
on their savings, which fall by two fifths. As foreseen, births dwindle (51 to
9 per 1,000 a year) for want of new marriages.

**Settled while building:**

- **Learning a trade** takes six quarters, from three fifths of a practised
  worker's output. For now a child takes up its mother's trade or its
  father's at 14, and stays at home.
- **Homes** buy the food they lack, then firewood, then a quarter's food to
  keep, and spend on goods half of what they hold beyond a year's living.
  This stands in for the choice to save or spend, which comes in step 2.
- **Inheriting.** What a home holds stays with whoever is left in it. From
  an emptied home it goes in equal shares to the children living in the
  place. With none, it goes out of the agents' hands and is reported.
- **Orphans** go to a grown brother or sister in the place, or else to a home
  that luck picks, with what their own home held.
- **Grief** for a spouse or small child is full, for a grown child or by a
  grown child half, and fades by a fifth a quarter.

### Step 2: what was built and measured (December 2026)

**How each option is scored.** A person looks 2 to 16 quarters ahead, the
patient furthest. One rule reckons what they would then earn, hold, own and
how healthy they would be, and how satisfied that would leave them on
average; each option changes only its own numbers in it. It counts the
chance of dying, which is why the ill go to a healer, and the quarters as a
beginner, which is why the impatient seldom change trade.

- **Healer:** makes good half of the health that is missing, for 20
  farthings (a third of a quarter's food). For a child the same sum is done
  on its behalf.
- **Saving:** keep a quarter's living more, or less.
- **Trade:** all trades with an opening are weighed. Teaching asks that one
  reads. The unknown in a new trade counts against it, most for the cautious.
- **Openings** go to those they suit: in healing and teaching the most
  taught first, then by luck; elsewhere by luck.

**The stand-in** now has work for a fixed share of a place's people in each
trade, on the land for all, and gives healers time for 15 people each. It
still has no market.

**Speed** (4 cores of a 2.1 GHz Xeon):

| People | A quarter | One person's quarter, on one core | Memory |
|---|---|---|---|
| 500,000 | 0.009 to 0.010 s | 67 to 76 ns | 42 MB |
| 10 million | 0.17 to 0.18 s | 68 to 72 ns | 0.8 GB |
| 30 million | 0.51 to 0.53 s | 67 to 70 ns | 2.3 GB |

About 30 ns are left of the 100 for moving, marriage and study. The first
version took 92. Gathering people's details one by one cost more than the
scoring, so now eight records are fetched together and turned round, rows
into columns, and what a home tells its people is prepared once a home. One
person at a time takes 220 to 260 ns, so taking eight is now worth more than
three times the speed.

**What people do** (each is a test, `cargo test -p econ-agents`):

| Case | Result |
|---|---|
| Pay in crafts is halved | Of 11,600 craftsmen 10 leave in the first quarter and 96 in the second; then most, about 590 a quarter, in the fourth and fifth, dying down over five years. The decisive go first (0.72 on average for the first year, 0.54 for the later ones, 0.42 for those who stay) |
| A trade pays 40% more, open to all | A tenth of the farmers go within two years, the decisive ones |
| It pays four times as much | 83% go |
| It pays the same | Nobody goes |
| Falling ill | The healer sees people of health 0.68 on average, the others have 0.94; with little room, only the worst (0.58); when the fee is out of most people's reach, a sixth as many |
| With healers and without | 6% fewer die with them |
| Saving | The thrifty would keep 9 quarters' living, the least thrifty 7; five years later still so |
| Openings | Never more get in than there is room for; the rest stay and may ask again |

**Run for 20 years** with food three times as dear in year 10: people live on
their savings (which fall by a third), go to the healer less, and changes of
trade rise from almost none to 0.3% a quarter. Within three years all is as
before.

**Set again:** the chance of dying, now that healers save lives, so that
deaths still match the table (99.7%). Children's traits may now differ more
from their parents' (0.35 in place of 0.125), or people would grow more and
more alike with each generation.

**Worth knowing:**

- **More pay satisfies only a little.** Half as much again for craftsmen
  lifts their satisfaction by 0.012. Once fed and warm people compare
  themselves, and what everybody gets lifts nobody. That follows from what
  was decided (half own past, half neighbours).
- **People save much:** about two years' living on average. It brings them
  both security and standing, and nothing threatens it yet (no theft, tax or
  bad harvests).
- **In quiet times hardly anyone changes trade** (about 0.01% a quarter):
  children take up a parent's trade, so healing and teaching stay full.
  (Step 5 changed that.)

### Step 3: what was built and measured (December 2026)

**Places heard of.** Each place knows eight others: its four nearest
neighbours, the nearest town, and three far off, one of which changes every
other quarter with the news (larger places are talked of more). Each quarter
a person weighs three of the eight, always including the one on their mind.

**What they weigh.** The same rule as for a trade, with pay, prices and
openings there as they were last quarter, and:

- **The journey:** 8 farthings a head for each step on the map, 120 at most.
- **Kin and habit:** up to 0.03 of satisfaction for the most attached, in full
  after ten years in a place.
- **The unknown:** up to 0.03 for the most cautious, more the farther off.
- **Their trade:** kept if there is an opening in it, or else they farm.
- **Who goes:** a couple or a single person, with their small children and
  their share of the purse, food and goods. Grown children stay behind and
  keep theirs. So people reckon with what *they* would earn and hold there.

**Couples.** One asks once their mind is made up. The other says no if it
would lose them more than a quarter of what they need to see to act
themselves. The one who asked then keeps half the urge.

**Leaving.** Homes are promised as the quarter ends, by luck if too many ask,
and people set out as the next begins. No big change is weighed for two
quarters after.

**The stand-in** now makes places differ: land pays up to a fifth more or
less, towns pay a fifth more in the other trades, and food there is a tenth
dearer. A place has homes for 1.3 times the households it was founded with,
and takes in 3% a quarter at most.

**Speed** (4 cores of a 2.1 GHz Xeon; it varies by about a tenth from run to
run):

| People | A quarter | One person's quarter, on one core | Memory |
|---|---|---|---|
| 500,000 | 0.011 to 0.012 s | 88 to 96 ns | 0.05 GB |
| 10 million | 0.22 to 0.26 s | 88 to 103 ns | 0.9 GB |
| 30 million | 0.69 to 0.77 s | 92 to 102 ns | 2.7 GB |

The higher figures are from the first two years, when many move. Side by side
with step 2, moving adds about 15 to 20 ns, of which weighing the places is
about 12. **So the target of 100 ns is nearly used up,** with marriage and
study still to come. The limit of 300 is far off.

At first carrying out the moves took longer than weighing them: every place
was read again, twice, for the few who move, long after it had left the
core's own memory. That is why people now set out as the next quarter begins,
when their place is read anyway.

**What people do** (each is a test, `cargo test -p econ-agents`):

| Case | Result |
|---|---|
| Pay in one town falls by 60% | Of 1,637 grown people 1, 103, 178, 187, 155… leave each quarter, two thirds within three years. The decisive go first (0.57 on average for the first ones, 0.47 later, 0.44 for those who stay), and the attached stay (0.53 against 0.49) |
| Pay in one village doubles | To 377 people come 0, 2, 6, 16, 51, 72, 81… a quarter |
| Better land and worse | In a country of 100,000, villages on good land gain 5,300 in six years, those on poor land lose 4,400 |
| Every place alike | 0.05% move a quarter, by chance |
| No homes to be had | Nobody moves |
| Couples | 78 times in two years one kept the other from moving, against 418 married people who moved; if one always objects, no couple moves |
| Food three times as dear for a year | Ten times as many move. Of the best-off fifth fewest go; the poorest go no more often than the middle, since they must pay the journey |
| Left alone | It settles: 0.15% move a quarter after five years, hardly anyone more than twice in six years, and no swinging back and forth |
| Adding up | Everyone who leaves arrives, with their family and coins, and no place takes in more than it has homes for |

**Set right on the way:** people who died were counted in their trade until
the next quarter, so their openings came up a quarter late.

**Worth knowing:**

- **Stale news can drive people.** When food turns dear everywhere at once,
  people first hear of other places as they were, cheap, so the rush comes
  in the first months, and many arrive to find it as dear there.
- **In quiet times few move:** about 0.6% a year. Around 1300 many moved to
  marry or to serve in another home. People still look for a wife or husband
  in their own place only.
- **Kin elsewhere are out of sight.** Children who live in another place are
  not counted, mourned or left anything. With none in the place, what the
  dead leave goes out of the agents' hands as before.

### Step 4: what was built and measured (December 2026)

**Meeting.** Each quarter every single person from 15 on looks at three
others of the other sex in their place, out of the 24 nearest to the age that
suits them. Parents and children, and brothers and sisters, can't marry.

**What they weigh.** The same rule as for everything else, with two purses,
two earners, both their small children, and:

- **A family of one's own.** Missing one comes with the years: not at all
  until 17, in full from 34. Before that the young have the home they were
  born to.
- **The child to come,** which will have to be fed, unless she is past 45.
- **Age:** four years between them, he the older, suits best. Each year more
  or less takes off 0.006, and so does looking again late in life (0.004 a
  year past 45).
- **Liking:** up to 0.02 either way, by chance.

**Asking.** The wish to marry grows and fades as other urges do, and is kept
apart from them. Past the threshold they ask the one they like best. The
other says yes only if they gain by it too and their own wish is strong
enough. If turned down, half the wish is left.

**A home.** Whoever has a home of their own takes the other in. Or else they
need one of the homes to be had, 200 farthings to set it up and a quarter's
living to begin with. Each brings their small children and their share of
the home they leave.

**Children** come by the chances for her age and health, unless the couple
hold back. Each of the two weighs another child, and it is enough if one of
them doesn't want it. Holding back works three times in four.

**Speed** (4 cores of a 2.1 GHz Xeon, taking turns with step 3 on the same
machine; both vary by about a tenth):

| People | Step 3 | Step 4 | A quarter now | Memory |
|---|---|---|---|---|
| 500,000 | 91 to 124 ns | 110 to 114 ns | 0.014 s | 0.05 GB |
| 10 million | 93 to 95 ns | 105 to 115 ns | 0.26 to 0.29 s | 0.9 GB |
| 30 million | 98 ns | 111 to 116 ns | 0.83 to 0.87 s | 2.7 GB |

(One person's quarter on one core. A first run, just after building, gave 127
ns at both 500,000 and 30 million.)

So marrying and children add about 15 ns, and **the target of 100 ns is passed
by a little; the limit is 300.** Most of it is the single looking around (9
ns for each person in the country, though only a fifth to a quarter are single
and grown), the rest the weddings and the weighing of children.

**What people do** (each is a test):

| Case | Result |
|---|---|
| Left alone, with room for homes | First marriages at 21 for her and 24 for him (half earlier, half later), he 3 years older; 4% of those aged 15 to 19 are married, 93% of those aged 35 to 44 |
| If women never want to | No weddings, though 575 men ask in the last quarter |
| No homes to be had | A third fewer marry: only where one has a home already |
| Food three times as dear for a year | Weddings fall from 9.8 to 2.8 per 1,000 people a year and births from 43 to 14. The year after, 16.5 marry: those who waited. Four years on all is about as before |
| A great dying (one in six), then pay up by half | Weddings half as many again as in quiet times for two years, and births up from 42 to 49 per 1,000 |
| **A century alike** | 100,000 people become about 110,000 in 40 years and stay there. Births and deaths settle at 37 to 41 per 1,000 a year, satisfaction at 0.44, moving by less than 0.01 between the last two thirds, and trades keep their shares |
| Adding up | Coins, people, homes and families, over every quarter; the same on any number of cores |

**Why the century levels off:** places run out of homes, which the stand-in
limits to 1.3 times those at the founding. Couples then wait, marry later and
have fewer children. With four times the homes, people grow by about 0.4% a
year. A threefold growth in a century takes 1.1% a year, so it would need
fewer deaths or more births than are set now.

**Set right on the way:**

- At first more people married when food was dear, since that got them out of a
  crowded, hungry home. They now reckon with the child to come, and need
  something saved to begin with.
- Then girls married at 15, for the child. The wish for children now comes
  with the years, like the wish to marry.

**Worth knowing:**

- **Nearly everybody marries,** men a little more than women. Priests, monks,
  nuns and servants who couldn't marry are not there yet.
- **They look in their own place only.** In a small village few suit, so
  close neighbours marrying across places would matter there.
- **Savings keep growing** for the whole century (from 280 to 810 farthings a
  head), more slowly each decade. Pay and prices are fixed, so nothing takes
  it back; an economy around them would.

### Step 5: what was built and measured (December 2026)

**A quarter's days** go to work, rest and school. Pay is for a usual
quarter, with three days in ten of rest (Sundays and holy days). Each
quarter every grown person weighs resting 4% of their days more or less, as
they weigh saving. Rest now counts toward satisfaction beside security,
family and standing, judged in the same way: half against their own past, half
against their neighbours.

**Children** help at home from 7, more each year, up to three tenths of a
practised worker's work at 14. That is what a home gives up when a child goes
to school or to a master.

**School,** from 7 on and at any age after.

- A pupil needs a seat, and pays 20 farthings a quarter. A grown one also
  gives up three tenths of their days.
- What they weigh: standing; more work done in crafts (up to a tenth),
  healing and teaching (up to a quarter); the hope of a learned trade; the
  fees; and what isn't earned meanwhile.
- They think of two years at a time, but weigh it again every quarter and stop
  when it no longer gains them anything, or they can't pay.
- After two years they read. Only those who read can teach, and healers and
  teachers are taken on by how long they were taught.
- Grown people learn more slowly: at 40 less than a third as much.

**Apprenticeship,** from 12 to 14.

- A master takes a child on if his trade has an opening, for 60 farthings, or
  for nothing if it is his own child. It earns nothing until 14, and then
  begins with what it has learned.
- **Nobody is born to a trade any more.** At 14 the other children take up
  their mother's or father's if there is still room. If not they farm, where
  there is always work.

**Parents** choose for a child, with its traits (near theirs) deciding how
soon. A mother or father can say no to the cost, as a couple can to moving.

**Speed** (4 cores of a 2.1 GHz Xeon, taking turns with step 4 on the same
machine):

| People | Step 4 | Step 5 | A quarter now | Memory |
|---|---|---|---|---|
| 500,000 | 99 to 105 ns | 113 to 124 ns | 0.014 to 0.016 s | 0.05 GB |
| 10 million | 100 to 101 ns | 114 to 115 ns | 0.29 s | 0.9 GB |
| 30 million | 108 to 110 ns | 114 to 121 ns | 0.86 to 0.90 s | 2.6 GB |

So all of it adds about 14 ns. The target was 100 and the limit is 300.

**What people do** (each is a test):

| Case | Result |
|---|---|
| Who goes to school | 3 to 4% of children from 7 to 13, under 1% from 14 to 24, nobody older. Those who go are more ambitious (0.68 against 0.49) and patient (0.80 against 0.48) |
| Five times the fee | A ninth as many quarters taught |
| No teachers | Nobody is taught |
| Parents who object to any cost | A tenth as many quarters taught |
| Apprentices | Of 100,000 people 140 children in three years: 76 to crafts, 49 to teaching, 14 to healing |
| Food three times as dear | People rest 26% of their days in place of 33% |
| Resting three fifths of one's days | Pay falls by two fifths, as it should |
| Trades over fifty years | Crafts go from 16% of workers to 15%, healing and teaching stay near 2%, woodcutting falls from 7% to 6% |
| A century alike | People, births, deaths and satisfaction settle as in step 4. Of the grown, 7% read, as many as at the founding |

**Set right on the way:**

- When children no longer followed their parents at all, crafts fell from 17%
  of workers to 2%: they pay too little more than farming to draw strangers.
  Hence the parents' trade at 14, where there is room.
- A child about to come of age wasn't counted in its trade until the next
  quarter, so its place could be given out twice.
- With rest counting too, every other gain weighs a tenth less. The threshold
  and the costs counted in satisfaction were lowered by as much.

**Worth knowing:**

- **Better pay hardly makes people rest more** (34% of their days either way
  when pay rises by half for 15 years). Around 1350 many are said to have
  worked less once pay was up. Here more pay also makes a day's work worth
  more, and the two about cancel out.
- **Woodcutting shrinks slowly,** since it pays less than farming. With an
  economy around them its pay would rise until enough took it up.
- **Apprentices live at home.** Around 1300 they lived with their master, so
  a move to town as an apprentice isn't there yet.

### Step 6: what was built and measured (December 2026)

**A script** has a change on each line: when, where (everywhere unless told),
and what is multiplied by how much.

```text
# a bad harvest, then a plague that begins in the towns
years 5-6: food x3, firewood x1.5
year 8 quarters 3-4, in towns: danger 15%, illness x3
year 9 quarter 1 to year 9 quarter 3: danger 15%
from year 10: pay x1.3, pay in crafts x0.8
year 12, within 2 of place 60: food x4
```

- **Where:** in towns, in villages, in place 3, in places 3-20, within 5 of
  place 40, in 30% of places.
- **What:** food, firewood, goods, illness, pay, openings (either also in
  one trade), homes, newcomers, healer room, healer fee, seats, school fee, apprentice
  fee. Danger is given as it is, since there usually is none.
- It changes what is handed in and nothing else, so it will work with any
  economy put around the people.
- Four are ready in `rust/econ-agents/scripts`: `famine`, `plague`, `crafts`
  and `local`.

**Danger** is new. The healthy survive most illnesses, so even with everybody
ill in every quarter of a year only about 15% more die. A plague that takes
four in ten couldn't be told that way.

**Paired runs** live the same country with and without the script (from
`rust/`):

```bash
cargo run --release -p econ-agents -- compare --script econ-agents/scripts/famine.txt
```

```bash
cargo run --release -p econ-agents -- compare --event "from year 5: pay in crafts x0.5" --times 8
```

- Both have the same people and the same luck. They are one run up to the
  year the script begins, which also saves the time of a second.
- It is done four times, each time with luck of its own. A difference that may
  be chance stands in brackets: less than three standard errors.
- **The same people are followed for five years in both,** by how well off
  they were, by trade, by where they lived and by age.
- A single village's goods a tenth dearer for a quarter make no difference
  that shows in any column in ten years: little is left to chance.

**What changes do** (100,000 people, on average over 4 or 8 pairs; each is
also a test, with fewer people):

| Change | What follows |
|---|---|
| **Famine:** food three times as dear for two years, half as dear again in the third | People 12% fewer after three years, 9% after thirteen. In the first year they live on their savings; most deaths come in the second. Weddings fall by more than half and then catch up |
| **Plague:** danger 15% a quarter, two quarters in towns and then three everywhere; then pay up by 30% | People 43% fewer, and still 40% after 35 years. The widowed marry at once (67 more weddings per 1,000 people that year). Better paid, they have 1 to 3 more children per 1,000 people a year |
| **Pay in crafts halved** for good | Of the craftsmen 20% have another trade five years on, against 0.1%. The most go in the second year, then ever fewer. Only they are less satisfied (0.427 against 0.450) |
| **A bad year around one place** (13 of 175 places) | A third fewer people there by the end of the next year, and 2.5% more elsewhere |

**The famine, by how well off people were as it began:**

| | Died within five years, without and with | Moved | Satisfaction of the survivors |
|---|---|---|---|
| Poorest fifth | 11% and 31% | 4% and 9% | 0.443 and 0.336 |
| Second | 12% and 16% | 1% and 12% | 0.448 and 0.406 |
| Third | 13% and 14% | 1% and 11% | 0.448 and 0.432 |
| Fourth | 13% and 13% | 0% and 10% | 0.448 and 0.446 |
| Richest | 15% and 15% | 0% and 7% | 0.447 and 0.459 |

(The old hold more than most, hence the deaths among the richest without a
famine.) The plague
kills rich and poor alike: 48% and 52%.

**Nothing swings back and forth.** Seven years after a famine the gap in
satisfaction is all but gone (0.004 at the most from then on). The gaps in weddings and moves shrink year by year.

**Speed.** A person's quarter takes as long as in step 5: taking turns on the
same machine, slower that day, 133 to 139 ns against 135 to 139. Four pairs
of 100,000 people over 17 years take 2.3 s. One pair of 10 million over 7
years takes 26 s and 4.8 GB.

**Worth knowing:**

- **In a famine the richest fifth are more satisfied than without it.** Half of
  what people compare themselves with is their neighbours, and those have
  become poorer. For the same reason, and because people have got used to
  less, satisfaction is a little above the usual for some years after.
- **Empty homes alone draw few people.** After the plague the towns stay
  emptier than the villages, since pay is the same in every place whoever is
  left. With an economy around them, places short of hands would pay more.
- **Nobody flees a plague.** People see pay, prices and homes elsewhere, not
  danger. (Mended in step 7.)
- **Food is dear for farmers too,** as they are paid in coins. Around 1300
  those with land enough did well when grain was dear. That comes with an
  economy, and with land.

### Step 7: what was built and measured (December 2026)

**What people now weigh** when they think of moving, besides pay, prices and
homes:

- **Illness.** They expect to be as well as people are on average where so
  many fall ill.
- **Danger.** They count only the share of the time ahead they would live to
  see.
- **A new trade.** If the best paid trade with an opening there pays them at
  least a tenth more than their own would, from the start, they come for that.
  Only those who read come to heal or to teach. A wife or husband may take up a
  trade there too.
- **A home to marry in.** Where couples find no home, the single count three
  quarters of what marrying would give them for a place that has some. (They
  still have to find somebody there.) It counts for as much as the share of
  couples turned away here.

**What is promised.** A home and the opening go together: whoever gets only one
of them stays, and may ask again. A wife or husband for whom no opening is left
farms.

**Those who come alone** take a room, three of them as much space as a family.
They keep their own purse. When they marry they need a home like anybody else.

**For whoever builds the places:** `newcomers` says how many are let in (a
family counts as one), `lodgers` comes back, `lay_out` says where places lie,
and `add_place` adds one that those around hear of at once.

**What people do** (each is a test):

| Case | Result |
|---|---|
| Danger of 5% a quarter in towns, homes for all elsewhere | Of 7,379 townspeople 26, 3,000, 824, 943, 742 leave in the first five quarters: three in four. 1,022 die. Nobody comes once it is known |
| Illness doubled in towns that pay a fifth more | 26 come in five years instead of 484, and 1,502 leave instead of 34 |
| Illness doubled in one town | A quarter leave in five years, the decisive rather than the others (0.64 against 0.45) |
| Work for 1,500 craftsmen in each of three towns, and no more farmers wanted there | 846 farmers come and start as beginners. In ten years the towns fill to 1,460 and never go over |
| Openings for healers and teachers | 142 who read come for them, and nobody who doesn't |
| No homes in half the places | Weddings fall by 13%, against 18% if nobody left to marry |
| Newcomers turned away from a town that pays double | Nobody comes. 130 weddings there, against 156 with 839 newcomers |
| A new place that pays a fifth more | It has 25, 37, 63 and 71 people after 5, 10, 15 and 20 years |

**The same trials as in section 12,** where few places have homes to spare:

| Change from year 5 on | Before | Now |
|---|---|---|
| Illness doubled in towns | 1.6% of townspeople had moved after ten years | 20% |
| Danger of 5% a quarter in towns | 0.6% moved, 90% died | 38% moved, 61% died |
| No new homes in half the places | 18% fewer weddings | 13% fewer |
| Farm pay doubled in towns, with homes | 5.7% of villagers moved | 7.7% |
| Crafts pay doubled in towns, with homes | 2.1% of villagers moved | 2.1% |

(Without any of these 1.7% of townspeople and 2.0% of villagers move. In the
last row the towns' own farmers take the openings first.)

**With the settlements around them.** Tried on a copy of the settlements' code,
with nothing changed there. In a country of a million after a century, the two
cities have 10,700 and 10,400 craftsmen for 11,900 and 11,300 livings: 90% and
92% full, against 83% and 86% before. They are 7 to 10% larger. Two countries
of 500,000 gave the same picture. The numbers don't swing, and the settlements'
own tests pass.

**Large places** (one person's quarter on one core, in ns):

| People in one place | 2,500 | 20,000 | 80,000 | 200,000 |
|---|---|---|---|---|
| Before | 155 | 582 | 3,586 | 7,282 |
| Now | 151 | 155 | 196 | 247 |

People are now looked up by number when somebody is born or dies, marries or
moves, instead of going over everybody. That alone changed no result.

**Speed.** Step 7 itself adds about 6%: 157 to 174 ns against 151 to 161, taking
turns on the same machine. Ten million people take 0.43 s a quarter on 4
cores (173 ns a person on one core, 0.9 GB), 30 million 1.24 s and 2.6 GB.

**What came out otherwise than expected:**

- **People don't come back after a danger just because it is over.** Of 16,900
  townspeople 2,200 were left a year after it ended, and 2,600 twenty years
  later. Pay is the same whoever is left, so nothing draws them. With pay a third
  up afterwards the towns had 8,600 and were still growing. The rise has to come
  from the economy or the settlements.
- **Illness moves more people than I thought:** I expected a few, and it is a
  fifth over ten years. The gain is small, but it is there every quarter, so I
  think the decisive get to it in the end.
- **A great city still takes longer,** about 1.6 times as long a
  person at 200,000 as at 2,500, and 1.3 times at 80,000. The aim was a fifth
  more at most.

### Step 8: what was built and measured (January 2027)

**The levy** is a share of all pay, handed in by itself. Pay is handed in as it is
before the levy. People are paid what is left, and weigh that wherever they weigh
pay, here and elsewhere. What is taken comes back in whole farthings. It adds
up over the place, so a hundredth of small pay isn't lost in rounding.

**Grievance** goes from 0 to 1 and stands beside satisfaction. Each quarter a
quarter of it fades, and the levy adds to it:

> 0.22 x the share taken x (1 + 10 x how insecure they are + 10 x how hungry +
> 10 x how far security and standing are below what they are used to)

Those in office feel three tenths of that. Children feel none. **Where nothing
is taken there is no grievance,** whatever else goes wrong: hunger alone isn't
blamed on a council.

After three years of a levy with nothing in return, by what homes hold a head:

| Levy | Poorest fifth | Second | Third | Fourth | Richest fifth |
|---|---|---|---|---|---|
| 1% | 0.02 | 0.02 | 0.01 | 0.01 | 0.01 |
| 3% | 0.08 | 0.07 | 0.07 | 0.06 | 0.05 |
| 5% | 0.14 | 0.13 | 0.12 | 0.11 | 0.10 |
| 10% | 0.30 | 0.26 | 0.25 | 0.23 | 0.20 |
| 20% | 0.63 | 0.55 | 0.51 | 0.48 | 0.42 |
| 40% | 0.99 | 0.99 | 0.99 | 0.98 | 0.87 |

- Satisfaction hardly shows it: a levy of 10% costs 0.001 on average, and the
  poorest fifth 0.003.
- In a famine (food three times as dear) a levy of 5% brings 0.27 instead of
  0.10.
- Two years after the levy ends, 0.02 is left of 0.25.

**Leaving.** A grievance counts for going to places that take a smaller share
than this one does. Where as much is taken, it counts for nothing. Tried
with a levy in every second place and homes for all, over ten years. Of 52,600
people there:

| Levy there | Left for the pay alone | Left, with the grievance |
|---|---|---|
| None | 1,200 | 1,200 |
| 5% | 1,900 | 3,100 |
| 10% | 3,400 | 7,800 |
| 20% | 9,000 | 25,300 |

**Offices.** Whoever runs the place writes `office` in a person's record between
quarters. When somebody in office dies or moves away, `left_office` says who, and
which of the two. Given to one grown person in ten, for ten years:

| Office | Days it takes | Adds to standing | Pay, of the usual | Satisfaction at first | After ten years | Moved away |
|---|---|---|---|---|---|---|
| None | | | | 0.445 | 0.435 | 39 of 6,577 |
| Council | 10% | 0.15 | 85% | 0.484 | 0.451 | 3 |
| Guard | 35% | 0.05 | 48% | 0.456 | 0.429 | 7 |
| Captain | 35% | 0.2 | 48% | 0.496 | 0.447 | 3 |
| Ruler | 35% | 0.3 | 48% | 0.522 | 0.459 | 2 |

**What life offers.** `country.prospects(place).under(conditions, who)` tells for
each person, from 0 to 1, what life would offer if the place were like that from
now on. It is the function they decide with, without what they are used to and
without the neighbours. It takes about 19 ns a person, and can be asked for a
few people only.

| Change | Everybody | Poorest fifth | Richest fifth |
|---|---|---|---|
| Levy of 5% | -0.0014 | -0.0018 | -0.0011 |
| Levy of 10% | -0.0029 | -0.0038 | -0.0022 |
| Illness down 30% | +0.0078 | +0.0075 | +0.0079 |
| Illness doubled | -0.0266 | -0.0256 | -0.0271 |
| Food 10% cheaper | +0.0009 | +0.0017 | +0.0005 |
| Food three times as dear | -0.1364 | -0.2004 | -0.0802 |
| Danger of 1% a quarter | -0.0242 | -0.0223 | -0.0257 |

It sees pay, prices, the levy, illness and danger. It doesn't see what a healer,
a school or a free home is worth to those who would use them: a council that
weighs those must still reckon that itself.

**Nothing new handed in changes nothing.** A run of 25 years with a danger, illness
and lower pay comes out the same to the last printed digit as before this step. So do 60
years of the settlements around these people, and their own tests pass. With
the levy handed in openly (three lines changed on a copy) their country looks much
the same, and people can tell what is taken.

**Speed.** No slower, taking turns on the same machine: 133 to 134 ns a person
with 500,000 people against 133 to 135 before, and 136 ns with ten million, both
before and after (0.34 s a quarter on 4 cores, 0.9 GB). This machine isn't the one
step 7 was timed on, and **great places fare much worse on it:** about 0.2 µs a
person with 20,000 in one place, 0.7 with 80,000 and 0.8 with 200,000, where step 7's
took 0.16, 0.20 and 0.25. It was the same before this step. I haven't looked into
why; that memory is slower to reach here is a guess.

**For whoever builds the places:**

- Hand in `levy`, and leave pay as it is. To lower pay as well would take it
  twice.
- `earned` is what people got after the levy, `levied` what was taken.
- **Nobody in office is paid for it unless you do so.** Guards lose half their
  pay, and after some years are less satisfied than their neighbours. Since step
  9 they can be paid.
- The average grievance stands in `place.usual.grievance`, and each person's in
  their record.

**What came out otherwise than expected:**

- **The levy hurts the poorest about 1.7 times as much as the richest,** not eight
  times as in the settlements' trial. That one followed people for five years as
  they grew poorer. This asks them once, about the years they look ahead to.
- **Poverty drives people out of office.** At first guards left more often than
  others, because their lost pay weighed more than the office did. What leaving
  an office costs had to be set at more than twice my first guess.

### Step 9: what was built and measured (January 2027)

All of it is handed in with the other conditions of a place, each quarter. Left
as it is by default, it changes nothing.

| Handed in | Usual | What it is |
|---|---|---|
| `payments` | None | For each: who, how many farthings (below 0 to take), and whether it is `lasting` |
| `relief` | 0 | Food for so many grown people for the quarter |
| `rest_gives` | 1 | How much a day's rest gives |
| `comfort` | 1 | How many times as fast as usual grief passes |
| `pay` and `openings` for building, innkeeping, guarding | 0 | As for the other trades |

| Comes back | |
|---|---|
| `given`, `taken` | Farthings paid to homes and taken from them |
| `unpaid` | What is left of payments that couldn't be made in full, and whose |
| `relief_used`, `relieved` | Food used, in thousandths of a grown person's quarter, and how many people live in the homes that got some |

**Coins to one home.** They come and go once pay is in and before anything is
bought, in the order they are listed. Never more is taken than the home holds.
Every coin is accounted for, each quarter. What is `lasting`, such as rent or
wages, is reckoned with when people think about the years ahead; a gift or a fine
isn't. Asked of 933 people living alone, what life would offer them:

| 100 farthings a quarter in rent | A fine of 100 | Nothing | A gift of 100 | 100 a quarter in wages |
|---|---|---|---|---|
| 0.345 | 0.374 | 0.376 | 0.377 | 0.386 |

**Guards can now be paid.** One in ten of those aged 20 to 45 made a guard, for
five years:

| | Coins a head at home | Satisfaction |
|---|---|---|
| Unpaid | 434 | 0.451 |
| Paid 95 a quarter | 521 | 0.465 |

**Food for the poor.** It goes to the hungriest homes first, until they are as
well fed as the next, and then to all of these alike. It is eaten at once and
can't be kept or sold. Two years with food at three times its price, and food
for 5% of the people handed in:

| Of each 100 people who died within five years | No famine | Famine | With relief |
|---|---|---|---|
| Poorest fifth | 11.3 | 25.5 | 16.3 |
| Second fifth | 12.3 | 14.7 | 13.5 |
| Richest fifth | 15.0 | 15.0 | 15.0 |

Enough for 5% saves about two thirds of the poorest fifth who would have died
of it. (`scripts/relief.txt`)

**Better rest** pleases as the settlements' trial found, and draws people. With
a day's rest giving half as much again:

| | |
|---|---|
| Satisfaction at once | +0.009 |
| After two years | +0.001 |
| After six years | Nothing |
| When it ends | -0.009, gone in some four years |
| Came to such places in ten years | 1,547, against 201 as usual |
| Left them | 172, against 370 |

(For the last two rows one place in four had it, with room for all who came.)

**Comfort in grief.** With `comfort` at 2, 20% of a great grief is left after a
year, not 43%. Few grieve at any one time, so over a whole country it adds only
about 0.001 to satisfaction.

**Three more trades.** With work for one grown person in 50 in each, in every
second place, they filled within ten years: 0.95% of all workers in each, out of
1%. Three years after the work was gone, 0.05% were left. They must pay well
above the land to fill (this was at 320 farthings): at 240, where crafts pay 220,
fewer than half the places were taken.

**Nothing new handed in changes nothing.** The run of 25 years with a danger,
illness, lower pay and a levy comes out the same to the last printed digit. So do
60 years of the settlements around these people; their code builds unchanged,
and their own tests pass.

**Speed.** As before, taking turns on the same machine: 130 to 137 ns a person
with 500,000 people, before and after, and 134 ns with ten million against 133.

| A quarter with | ns a person |
|---|---|
| Nothing new | 129 |
| 1 in 20 people paid or charged | 133 |
| Everybody paid or charged | 166 |
| Famine | 212 |
| Famine, with relief | 200 |

One place of 200,000 people seems about 5% slower than before (on average 860 ns
against 810, over six runs each that differ by more than that). Places of up to
20,000 aren't. I haven't looked into why.

**For whoever builds the places:**

- **Name people by their number (`id`), in the place where they live.** Somebody
  who died or moved away since is not found, and the payment comes back in
  `unpaid`. `left_office` tells of those in office only, so owners must be
  looked up.
- **Hand in lasting payments every quarter.** People count on what was paid last,
  and forget it once it stops.
- **Coins paid here must come from somewhere.** The agents count them, but don't
  check that what an owner gets was spent by somebody else.
- **Who owns what, and who inherits it, is not in a person's record.** Mother,
  father and spouse are, so an heir can be found.
- **Guards can be had in two ways:** as an office (which takes a share of the
  days of somebody who keeps their trade) or as a trade of their own.
- In scripts: `relief 5%`, `rest x1.5`, `comfort x2`, `openings in building x2`.
  Payments can't be scripted, as they name people.

**Known limits:**

- Who thinks of moving takes lasting payments to go along, in step with pay there.
  That is right for rent from elsewhere and wrong for local wages; what keeps
  somebody in office in place is the office.
- Lodgers don't reckon with lasting payments, and nobody does when choosing whom
  to marry. All get and pay them, though.
- People don't hear of relief or comfort elsewhere, so neither draws anybody.

## 12. Living in settlements (steps 7 to 9 built, 10 proposed)

Another session designs and builds settlements: places that grow by building
and are run by councils of these people (`settlement_design.md` and
`rust/econ-settlements`, on the branch `claude/bold-edison-ctva3k`). Its first
step already runs around the agents. This section is about what the agents need
to live there well.

**Where the line runs:** what a person feels, knows and chooses for themselves
and their family is the agents'. Votes, risings, ownership, levies and what is
built are the settlements'.

### What works as it is

Homes, jobs and pay by trade, prices, illness, danger, room with the healer and
at school, and fees are all handed in for each place. Who is old, rich,
schooled or bold can be read from the people.

### What didn't, before step 7

**People choose where to live by pay, prices and whether a home is free.
Nothing else a place offers draws anybody or drives them away.** Tried with
`compare` (100,000 people, 4 pairs, the same people ten years on):

| Change from year 5 on | What people did |
|---|---|
| Illness doubled in towns | 1.6% of townspeople had moved, against 1.5% |
| Danger of 5% a quarter in towns | 90% of townspeople died, and 0.6% moved, against 1.5% |
| No new homes in half the places | A sixth fewer weddings, and nobody more moved to where there were homes |
| Farm pay doubled in towns, with homes | 5.7% of villagers moved, against 2.0% |
| Crafts pay doubled in towns, with homes | 2.1% of villagers moved, against 2.0%. (Townspeople took the few openings) |

**And they look elsewhere only for work in their own trade, or on the land.** A
farmer can't go to town to become a weaver. Around the real settlements it
shows: in a country of a million after a century, the two cities have 9,700 and
9,500 craftsmen for 11,300 livings each, though they pay a third more than
villages do. Around 1300 towns lived on people from the country.

### Step 7: choosing a place to live

**Built** (results in section 11). This is what was proposed:

| | Before | Proposed |
|---|---|---|
| **Health and danger** | Not weighed, here or elsewhere | In the same question as everything else: how satisfied would I be there? More illness lowers the health they expect, danger the chance of living to enjoy it. No new weight to make up |
| **Work** | Own trade, or farming | Also the best paid trade with an opening there, as a beginner. Learned trades only for those who read, as at home. The opening is promised with the home |
| **A home to marry in** | No reason to move | Singles who wish to marry, where no home is to be had, count part of what marrying would give them for places that have one |
| **Who may come** | One number of homes for local couples and strangers. Turning strangers away would also stop the young of the place from marrying | A second number: how many newcomers are let in. Unlimited unless told |
| **Those who come alone** | Each takes a whole home | They take a room, a third of a home, until they marry. They keep a purse of their own. The place is told how many live so |
| **What they have heard of** | Neighbours fixed at the start. The settlements write in the nearest town and city themselves | The settlements hand in where places lie and what is new, so that people hear of a new hamlet or inn |

**What to expect:**

- **Health will seldom move people by itself.** The settlements' trial puts
  illness doubled at 0.018 less satisfaction on offer, while moving asks for an
  urge of about 0.054. It should tip the choice between places, and move the
  decisive.
- **Danger will.** At 5% a quarter, with nine quarters in mind, somebody
  expects to be dead by then in more than a third of all cases. Most should flee
  within a quarter or two, if there are homes elsewhere. That they may carry
  a plague along is for whoever hands in the danger.
- **The settlements must be tuned again.** They let scarce craftsmen earn up to
  1.5 times the usual so that enough would come. With people from the country
  coming too, less will do.

**Large places, too.** (Mostly mended with step 7.) Two things take longer the more people live in one place:
each birth looks for the father among everybody, and each mourner is checked
against all who died. With two cities of 16,000 a quarter is not noticeably
slower. By the code I expect a person's quarter to take several times as long at
80,000. To be measured first, then mended by looking people up in a sorted list.
A place's people are gone over by one core, so a great city needs quarters in
the end.

### Step 8: people who are governed, and who govern

**Built** (results in section 11). This is what was proposed:

Every record has two bytes left. They would go to these two, so it stays at 64
bytes. After that there is no more room.

| | What it is | What it does |
|---|---|---|
| **Office** (1 byte) | None, on the council, guard, captain, ruler. The settlement gives and takes it | Takes some of their days, as school does. Adds to standing. Makes them slower to leave. Ends with death or moving away, and the settlement is told |
| **Grievance** (1 byte) | How they feel about being governed | Grows with the share of their pay that is taken, faster if they are hungry or worse off than they are used to, slower if they hold office. Fades over about two years. Makes leaving likelier |

- **Why not use satisfaction?** People take for granted what everybody has. In the
  settlements' trial a levy of 10% with nothing in return cost 0.0002. That is
  how people are, and it shouldn't be bent to make councils look
  important. A grievance stands beside satisfaction and isn't part of it.
- **The levy is handed in by itself,** not hidden in lower pay. Otherwise nobody
  could tell a levy from bad times.
- **What people do about it together** (whom they back, refusing to pay, rising
  up) is the settlements' affair. They read the grievance and the traits.
- **What life offers here.** Councils judge a work by how much better it makes
  life on offer, for each person. The agents know how to reckon that: the same
  function people decide with, without what they are used to and without the
  neighbours. They should offer it for a person, their home and any conditions,
  so that it isn't worked out twice in two ways.

### Step 9: what buildings and owners need

| Needed for | Handed in |
|---|---|
| Owners of mills, taverns and houses; what rulers take | Coins to or from the home of a named person. Never more than it holds; what couldn't be paid is told. Counted, so that coins still add up |
| Almshouse | Portions of food for those who can't buy it, the hungriest first; how many were used is told |
| Tavern, green, bathhouse, feast days | How much a day's rest gives |
| Whatever comforts people in grief | How fast grief passes |
| Builders, innkeepers, guards | Three more trades, which fill the tables' room for eight |

Better rest pleases those who live there for a few years at most, until they are
used to it. With step 7 it also draws newcomers, for whom it is new. So it is a
reason to come more than a reason to be happy.

### Step 10: people who turn to crime

**Decided by the user:** raiders shouldn't just happen, like a bad harvest. They
come from the most disgruntled of the people: "So basically it's crime." And, as
their settlements' session passed on: "harsh rulers usually have much stronger
policing systems and punishment". That is controlled for on the settlements'
side; the agents must feel it.

**Proposed: all the rest.** It starts from the settlements' design
(`settlement_design.md`, section 19) and a trial made there. Nothing is built.

**Where the line runs:** who turns to crime and who gives it up is the agents'.
What people do to each other is the settlements': bands, whom they rob, what
they get, guards, punishment.

#### Who thinks of it

> had enough = grievance + (1 - provided) + half of how far security and standing
> are below what they are used to (at most 1)

- **Below 0.25 nobody thinks of crime,** however well it would pay. In the trial 1
  adult in 200 was above it in ordinary times, and 1 in 9 late in a hard famine.
  Without this bar a dear harvest tempted a third of all adults, most of them
  not disgruntled at all.
- It is worked out from what the record holds, for those **aged 16 to 49**. Who is
  studying, apprenticed or in office doesn't think of it, nor does anybody in the
  two quarters after a big change, as with other big steps.
- `Person::had_enough()` tells it, so that a council can count them too.

#### Two crimes

| | Stealing | Living by robbery |
|---|---|---|
| **What it is** | Once, from a neighbour. They keep work and home | In place of their work, until they give it up |
| **What they see in it** | So many more coins in the home's purse | So much a quarter in place of pay. Less if they are in poor health; skill in a trade doesn't count |
| **What they lose** | Nothing else | Their trade and what they have learned in it, and how it is looked up to |
| **Being caught** | The chance, and what is done to those caught, this once | The same every quarter, for them alone |
| **Conscience** | c x (1 - had enough) x (0.5 + attachment) x 2 x caution | The same, x (1 + their children) |
| **Size of the step** (section 6) | 0.2, as for a healer: decided on the spot | 1.5, as for moving: an urge builds up first |

- Both are weighed like everything else: **how satisfied would I be if I did
  this?** `c` starts at 0.05. That is a guess. For comparison, the most attached
  lose 0.027 by leaving their place.
- **Children hold people back from robbery but not from stealing.** (My change to the
  settlements' design.) Most who have had enough are poor parents, and hungry
  children are why they would steal.
- **Fear and conscience are two things.** Having had enough lessens conscience and
  never fear. Otherwise the angriest places would stay the most criminal however
  well they are policed. Fear is the chance of being caught times what follows:
  dying, lost health, a fine. The cautious feel it up to twice as much, the
  boldest hardly at all.
- **Caution counts by itself,** in conscience too. Without it the trial's robbers were
  more cautious than others, because the cautious value coins most.

#### Living by robbery, and giving it up

- **Their place in their trade is free for others.** They aren't counted among the
  workers, aren't paid, and pay no levy.
- **Each quarter they weigh it against work:** any trade with an opening, or the
  land, where there is always work. They start there as beginners. The bar of 0.25
  doesn't count here but conscience does, and it weighs more as they calm down. So
  a wave should fade once the famine is over.
- **Who moves away gives it up.** They arrive as others do, and can turn to it again
  there, if they have had enough there too.
- **A married person needs the other's consent** to live by robbery, as for moving.
  The other weighs the home's income, the danger of losing them and the shame, and
  agrees unless clearly worse off. Nobody asks before stealing once.
- **If they are killed,** it is as with any death: the family grieves and inherits,
  and children left alone are taken in.

#### Those who fear it

- **Thieves make everybody less secure.** A place hands in the share of what a home
  holds that it may expect to lose in a quarter. What is held then counts for less,
  both in how secure people feel and when they choose where to live or whether to
  save.
- **Killed by raiders:** the place can hand in names, or a danger for all. A danger is
  foreseen, and people flee it; names aren't.
- **Robbed in spite of a levy:** a levy should buy safety. So it would bring up to
  twice the grievance where much is stolen. **Off to begin with,** because it could
  feed itself: robbery, grievance, more robbers. To be tried with the settlements
  first.

- **Harsh punishment makes people bitter.** A place hands in how harshly it punishes,
  from 0 to 1. That adds to everybody's grievance each quarter, as the levy does:
  at 1 as much as a levy of 10% (a guess). So order can be bought with fear as
  long as the guards are there, and the anger is still around for a year or two when
  they are gone.

#### Handed in and told

| Handed in, for each place | Usual | |
|---|---|---|
| `stealing`, `robbing` | 0 | Farthings one theft brings, and robbery in a quarter. At 0 nobody can |
| `thief_caught`, `robber_caught` | 0 | The chance of being caught in a quarter |
| `punished`: `killed`, `hurt`, `health`, `fine` | 0 | What those who are caught expect: the share killed, the share hurt and how much of their health that takes, and the farthings of a fine. (Being banished isn't foreseen) |
| `harshness` | 0 | How harshly people are punished here, 0 to 1, for the grievance |
| `thieves_take` | 0 | The share of what a home holds that it may expect to lose in a quarter |
| `sentences` | None | For each: who, and `Killed`, `Hurt` (how much of their health), `Banished` or `Stopped` |

| Comes back | |
|---|---|
| `stole` | Who stole this quarter, by number |
| `robbers` | Who lives by robbery, by number |
| `not_done` | Sentences that couldn't be carried out: nobody of that number lives here, or no place would take them |

- **Coins go through step 9's payments,** a quarter later: taken from those robbed,
  paid to the thief or robber. So they add up, and nothing is made or lost. Fines
  are payments too.
- **The banished** go to the best of the places they have heard of that has a home or
  a room, whether or not they can pay the journey. Husband or wife and small
  children go along. If no place has room, they stay, and that is told.
- **The hurt** lose health, and mend as from any illness.

#### Room and time

- **No new room in the record.** Living by robbery is one more value of `busy`, and
  one more change to have on one's mind. Stealing leaves no trace.
- **Little time in ordinary times.** The bar is a few sums for all, and hardly anybody
  passes it. In a famine about one in nine needs the full weighing. To be measured.

### How we would know it works

| Test | What should happen |
|---|---|
| Nothing new handed in | Steps 8 to 10 change no result |
| Illness doubled in towns | Fewer come and a few more leave, the decisive first |
| Danger in towns | Most who can pay the journey flee while it lasts, and people come back after |
| Openings in crafts in a town, none on the land | Farmers come from the villages, start as beginners, and stop coming once it is full |
| No homes in half the places | The young marry elsewhere; weddings fall by less than now |
| Newcomers turned away | Nobody comes, and local couples marry as before |
| A century with settlements | Cities fill most of their livings. No swinging back and forth |
| A levy with nothing in return | Grievance rises, most among the poor; it fades once the levy ends |
| On the council | They work less and leave less often |
| Coins to one home, food for the poor | Every coin and portion accounted for; only the needy fed |
| Who robs (10) | All have had enough; they are bolder and poorer than others |
| Ordinary times (10) | About one adult in 1,000 lives by robbery |
| Famine (10) | Many more steal and rob, the hungry first. Back to usual within about three years |
| Food for the hungry in that famine (10) | Less stealing |
| Robbery pays less, or is more dangerous (10) | Some go back to work, as beginners |
| Twice the chance of being caught (10) | Less crime, among the angriest too; the cautious give it up first |
| Harsh punishment for some years, then none (10) | Little crime while it lasts, grievance up; more crime for a while once it ends |
| A robber killed, banished or stopped (10) | People and coins still add up; the banished live elsewhere with their family |
| Speed | One place of 2,500, 20,000, 80,000 and 200,000 people: a person's quarter within a fifth of the same. Ten million people below 300 ns |

### In what order

**Step 7 first, then step 8, then step 9.** (All are built.) Whether places grow hangs on it, whatever kind of council they
have, and the settlements' next steps are being tuned against how people move.
Step 8 is needed for the settlements' step 3 (who has a say). Of step 9, coins to
single homes are needed by then too; relief, rest and grief by their step 4; more
trades only once a building needs them. Each step is built when the user says
so.

**Step 10 in two parts,** if the user wants it: first stealing, robbery and the
sentences, tried with made-up gains and dangers; then, once the settlements hand
in real ones, the numbers set to fit (conscience, the bar, a levy that doesn't buy
safety). Until it is there, the settlements keep their chance raiders.

## 13. Still open

1. **Land.** Owning it matters much around 1300, but adds buying, selling and
   inheriting. Until then a farmer is simply paid what is handed in.
   (It belongs with the economy, which is handled separately.)
2. **How strong a grievance should be** (step 8). It is built beside satisfaction
   and not part of it. The numbers are guesses, to be set against how often
   places rise up once the settlements read it.
3. **When to use the new trades.** Builders, innkeepers and guards can stay within
   crafts until the settlements hand in pay and openings for them. There is no
   room for a ninth trade.
4. **Crime** (step 10). Three choices of mine, for the user to settle: that a
   husband or wife must consent to robbery; that children hold people back from
   robbing but not from stealing; that being robbed in spite of a levy adds to
   grievance, but only once it is clear that this doesn't feed itself.
