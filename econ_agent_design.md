# People who each decide for themselves: a design

Status: **a design, nothing built.** Written December 2026.

- **Decided** marks what the user has settled.
- The rest is proposed, and open to change.
- Every number is a starting guess to calibrate, or a target to measure
  against. Nothing here has been timed yet.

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
8. Rest waits until there is a time budget, which comes with schooling.
9. Married couples share one purse, and both must agree on moving and on
   children.
10. **Decisions take time, and people differ in how long.** Each person is
    born more or less decisive: the decisive jump at a chance, the hesitant
    need a bigger gain or a few quarters. Chance plays a part.
11. Herding is allowed: people do rush to the same good place.

## 2. What differs from the existing engine

| | Existing engine | This one |
|---|---|---|
| Who decides | Rules for a whole place, or a family | Each grown person |
| A row of people | Can stand for many (`count`) | Always one person |
| How many leave | A rate for the place, shared out | The sum of personal choices |
| Changing trade | Workers let go and placed by chance | A person applies for an opening |
| Step | A month | A quarter |
| World around | Lords, credit, councils, towns, crafts | Only what a person needs in order to choose |
| Answers | What an event does to a region | How people's own choices add up |

It shares no code with the existing engine and changes none of its results.
If it works well, the two can be joined later through the narrow door in
section 9.

## 3. One person

| | What is held | Changes by |
|---|---|---|
| Age | In quarters | Time |
| Health | 0 to 1 | Food, warmth, illness, age, healers |
| Schooling | Years taught, and whether they read | Study |
| Trade | Which one, or none | Choice, if there is an opening |
| Experience | Quarters in the present trade | Work; starts again on changing |
| Place | Where they live | Moving |
| Wealth | Coins and a store of food | Pay, spending, gifts, inheritance |
| Family | Spouse, mother, father, children at home | Marriage, birth, death |
| Traits | Decisiveness, caution, patience, thrift, attachment, ambition | Drawn at birth, near the parents' |
| Expectations | What they are used to, by part of satisfaction | Slowly, with experience |
| Hopes of pay | What they think their trade will pay | What they see |
| On their mind | The change they are thinking of, and how strong the urge is | Each quarter's thinking (section 6) |
| Plan | A course begun, or a pause after a big change | Their decisions |
| Satisfaction | By part | Worked out each quarter, never set |

**Children** under 14 don't decide. Their parents feed them and choose
whether they study, are apprenticed or help at home. From 14 they decide for
themselves, and may leave home.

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
| Standing | Wealth, trade and schooling against neighbours |
| Rest | Days not worked (once there is a time budget) |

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
| See a healer | Better health | A fee | No healer, or no time left |
| Study | Better trades and pay later | A fee, and pay lost now | No teacher, or full |
| Change trade | The best one or two trades open here | Experience | More want it than there is room |
| Move | About three places they have heard of | The journey, kin, experience | No home there |
| Save more or less | Safety later against comfort now | Comfort, or safety | Nothing spare |
| Marry | One to three people they have met | Setting up a home | The other says no |
| Have a child | Family against food and coins | Food, time, risk | Spouse unwilling, age, health |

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
typical threshold is 0.25 (in points of satisfaction, 0 to 1). Four people
in five have between half and about double that. It is a trait of its own,
apart from caution: one can fear risk and still decide quickly.

**Bigger steps need more:**

| Step | Size |
|---|---|
| Save more or less | 0.1 |
| See a healer | 0.2 |
| Change trade, study | 1 |
| Move, marry, have a child | 1.5 |

The two small steps are decided on the spot: if the gain passes the
threshold this quarter, they do it, whatever else is on their mind. Only the
big ones build up an urge, one at a time.

**What this gives**, for changing trade and leaving chance aside:

| Gain they see | Decisive (threshold 0.10) | Typical (0.25) | Hesitant (0.40) |
|---|---|---|---|
| Small: 0.05 | Third quarter | Never | Never |
| Fair: 0.15 | At once | Second quarter | Fifth quarter |
| Great: 0.50 | At once | At once | At once |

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
| 2. Post | The place posts prices, pay, openings and its people's averages |
| 3. Decide | Everyone there looks, scores and puts in a request |
| 4. Settle | Requests that compete within the place are settled and carried out |

Then, once, between places: those who move are handed over, and every
place's new posts become known.

**Deciding only reads; settling only writes.** While a place's people decide,
nobody changes anything, so the order they are taken in can't matter. They
see their own place as it stands and **other places as they were last
quarter**. News takes time to travel, and so no place has to wait for
another. In settling:

- **Openings, healers and school places** go to those they suit best (most
  experienced, most ill, longest waiting), and chance breaks ties. The rest
  stay as they are and may try again next quarter.
- **Marriage** needs both to say yes.
- **Moves** are carried out last, between places. If a place has no home
  left, the last to be taken stay where they were.
- **Prices and pay** then move with what was wanted and what there was.

Refusals matter: a trade everybody wants fills up and its pay falls, so the
next person thinks again.

## 8. The world around them

Just enough for the choices to mean something:

- **Places** (villages of about 500, some towns, a city or two: 20,000 at
  10 million people), each with land, homes, and distances to the
  others.
- **Five trades:** farming, woodcutting, crafts, healing, teaching.
  Farming's yield a head falls as more farm the same land; its harvest comes
  once a year, so food must last.
- **Three things to buy:** food, firewood, goods.
- **Coins** are fixed in number and only change hands. Healers and teachers
  live on the fees people pay them.
- **Events** can be put in: a bad harvest, a plague, a slump in crafts.

**Two ways to run it.** First with a **fixed world**, where prices, pay and
openings are given and people only respond, to check that each choice makes
sense. Then with a **live world**, where their choices move all of these.

Left out: lords, taxes, councils, credit, trade with a world beyond, owning
land. Without a council nobody pays for the poorest, so everyone pays the
healer's fee for now.

## 9. Making it fast

### What it has to do

Starting from 10 million people and growing to 30 million over a century is
about 20 million people on average, for 400 quarters: **8 billion
decisions.**

| Time for one person's quarter, on one core | 30 million, a quarter, 4 cores | The century, 4 cores |
|---|---|---|
| 500 ns (the first guess, written plainly) | 3.8 s | 17 min |
| 300 ns (**must**) | 2.3 s | 10 min |
| 100 ns (**target**) | 0.75 s | 3.5 min |

(A nanosecond, ns, is a billionth of a second.) At the target, 500,000 people
take about 0.013 s. These are sums, not timings. For comparison, the existing
engine takes about 585 ns a person a *month* at ten million (PLAN.md, "Rust
engine", section 11).

### Where the time goes

1. **Thinking:** scoring a dozen options. At first this is nearly all of it.
2. **Fetching people from memory.** The existing engine's lesson: it goes
   over its people about fifty times a month, and past the processor's own
   fast memory it spends its time waiting (PLAN.md, "Rust engine", section
   6). At the target speed, going over 30 million people once a quarter needs
   about 5 GB a second, which is comfortable. Four times would need 20, and
   memory would set the pace again.

So: think less, think many at a time, and fetch each person once.

### The options

**A. The language**

| | Speed | Price |
|---|---|---|
| Python | 50 to 100 times too slow | |
| **Rust, compiled** (proposed) | The base | None: the project knows it |
| **Rust with vector instructions** (proposed for the scoring) | Perhaps 4 to 8 times on the scoring | One harder piece of code |
| C or C++ | As Rust | Gives up safety with many cores |
| Assembly by hand | Perhaps 0 to 20% beyond vector Rust, on the piece rewritten | Rewritten at every change of a rule and for every kind of processor; mistakes are hard to find |
| Graphics card | Perhaps 10 times or more on the scoring | Needs such a machine (this one has none); births, moves and settling suit it badly |

**Assembly isn't where the speed is.** Rust already becomes assembly; what a
hand adds is mostly the vector instructions, and Rust can use those
directly. It also does nothing about waiting for memory. It stays possible:
one function can be written in assembly inside Rust later, if a profile shows
the compiler doing badly there.

**B. How people lie in memory**

| | Good | Bad |
|---|---|---|
| Objects scattered about | Easy to write | A wait for memory at every person: the slowest |
| One record a person, side by side | All of a person comes at once; simple | Vector instructions fit badly |
| A column for each attribute | Vector instructions fit | A person is spread over 25 places in memory |
| **Blocks of 16 people**, each block with its small columns (proposed) | Both: a person comes at once, and 16 can be scored together | More care in writing it |

**C. What is worked out**

| | Saves | Price |
|---|---|---|
| Everybody weighs everything every quarter | Nothing | |
| **Everybody looks; those with a reason weigh everything** (proposed) | Perhaps two thirds of the thinking | None if the reasons are right |
| Everybody weighs only once a year | Three quarters | Against the design: people must be able to act in any quarter |

A reason is: something is well short, something has just changed (a birth, a
death, a lost job, a price), a change is already on their mind, or it is
their turn to look around, about once a year. The others have decided too:
to carry on.

**D. More machine**

| | |
|---|---|
| **More cores** (built in from the start) | Places are nearly independent, so 32 cores should give most of eight times 4 cores, until memory sets the pace |
| Several machines | Not needed at this size |
| One agent for several people | Against the design |

### The proposal

1. **Rust**, in a crate of its own (`rust/econ-agents`), needing none of the
   others.
2. **One place at a time, start to finish.** A village of 500 fits in a
   core's own fast memory, so all four steps of its quarter run while its
   people are at hand, and they are fetched once a quarter, not fifty times.
   A city is split into wards. This matters most at 30 million.
3. **Blocks of 16 people**, kept by place and by home.
4. **Small people: 64 bytes for all a quarter needs**, with small whole
   numbers for what needs no more (traits, schooling, the parts of
   satisfaction), and dates in place of counters (born in quarter 812, not
   an age rewritten every quarter). Rarely needed things lie apart. 30
   million take about 2.5 GB, so a pair of runs fits this 15 GB machine.
5. **Homes hold the family.** The purse, the food store, the couple and
   their small children belong to a home, whose people lie side by side. No
   searching memory for a spouse.
6. **Look first, weigh if there is a reason** (C above).
7. **Vector scoring:** 16 people at once where the processor can (as here),
   8 or 4 elsewhere, with the same results.
8. **Shared work once a place:** pay by trade, averages, the places heard of.
9. **Whole numbers for coins and totals**, so that sums come out the same on
   any number of cores.
10. **Room set aside at the start** for growth; none asked for during a
    quarter. (At ten million, asking for memory cost the existing engine
    minutes.)

**Rules are written for one person, away from the layout.** A rule says "I,
with my coins and my fears"; how people lie in memory is hidden behind it.
So the layout can still change without rewriting the rules, and so can the
scoring, even to a graphics card. That is the protection against having
chosen wrong today.

**Luck of their own.** Each person's chance comes from the run's seed, who
they are, the quarter and the question asked. So a run gives the same result
on one core or eight, and two runs with and without an event share all their
luck until the event touches someone.

**The narrow door.** People see the world only through what a place posts,
and change it only through requests. Anything that can post and settle can
hold them, the existing engine included, later.

### Choosing by measuring

The gains above are estimates. Before step 1, a small throwaway trial with
made-up people, the real size of a person and a scoring of about the real
weight:

| Tried | At | Timed on |
|---|---|---|
| Records, columns, blocks of 16 | 500,000, 10 and 30 million | 1 and 4 cores |
| One person at a time, and by vector | the same | the same |
| Everybody weighing, and only those with a reason | the same | the same |
| One place at a time, and step by step over everybody | the same | the same |

The fastest wins, unless a simpler one comes within a quarter of it. Then the
simpler one does.

## 10. How we would know it works

| Test | What should happen |
|---|---|
| One person, fixed world | The ill and well-off see a healer; the poor put it off; the young study and the old don't; the hungry move |
| Alone or in a crowd | A person decides the same whatever order people are taken in |
| Cores | The same result on one core and on four |
| Coins and people | Conserved every quarter |
| Ordinary years | People, prices and trades settle and don't drift for 100 years |
| Variety | People in the same spot with different traits choose differently |
| Decisiveness | Given the same chance, the decisive act quarters earlier, and small gains move only them |
| A village that does well | People come in a wave over several quarters, the decisive first |
| Bad harvest | The poor leave first; marriages and births fall, then recover |
| Plague | Pay rises, survivors marry and move into empty places |
| Slump in crafts | Craftsmen change trade over some quarters, not at once |
| Speed | Timed at 500,000, 10 and 30 million people at every step; a step that slows a person's quarter past 300 ns is not done |

**Herding is expected, but should look like life.** A rush should build up and
die down over several quarters. What would be wrong is a whole country
swinging back and forth in step, year after year, and never settling. If the
100-year run shows that, the first things to look at are how far
decisiveness differs, how fast the urge fades, and the pause after a big
change.

## 11. Order of work, once agreed

0. **The trial** (section 9), which settles the layout. Thrown away after.
1. **People and time:** the person, ageing, births and deaths, satisfaction
   worked out and nothing decided. Timed.
2. **Deciding in a fixed world:** the scoring, the urge and the threshold,
   with the healer, saving and changing trade. Timed again.
3. **Moving.**
4. **A live world:** choices move prices, pay and openings.
5. **Marriage and children.**
6. **Study and apprenticeship,** with the time budget and rest.
7. **Events,** and paired runs with and without them.
8. **Later:** owning land, lending, starting a workshop, contacts and
   rumours, joining the existing engine.

## 12. Still open

1. **Land.** Farmers of a place share its land equally at first. Owning it
   matters much around 1300, but adds buying, selling and inheriting.
   (Proposed: later.)
