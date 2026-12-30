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
3. Everyone decides **every quarter**, and it must be quick with
   **hundreds of thousands** of people.
4. The setting is still an economy of around 1300.
5. No divorces for now.
6. People pay healers a small fee.
7. People judge security, family and standing half against their own past
   and half against their neighbours.
8. Rest waits until there is a time budget, which comes with schooling.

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
section 8.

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
| Traits | Caution, patience, thrift, attachment, ambition | Drawn at birth, near the parents' |
| Expectations | What they are used to, by part of satisfaction | Slowly, with experience |
| Hopes of pay | What they think their trade will pay | What they see |
| Plan | A course begun, or a pause after a big change | Their decisions |
| Satisfaction | By part | Worked out each quarter, never set |

**Children** under 14 don't decide. Their parents feed them and choose
whether they study, are apprenticed or help at home. From 14 they decide for
themselves, and may leave home.

**Couples** are two people with two minds. Proposed:

- They share one purse, one store of food and one home.
- What touches both (moving, having a child) needs both. One proposes; the
  other agrees unless it leaves them clearly worse off.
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
4. **Chooses** by chance, the better the likelier, with carrying on always
   among them. A small gain is mostly ignored; that is habit.

**One big change at a time** (trade, place, a course of study), then a pause
of about two quarters. Healer, saving, marriage and children can come beside
it.

**Nobody knows everything.** People hear of a few places and meet a few
people, not all of them. That is truer to life, and it keeps each person's
work small however large the country.

## 6. A quarter

| Step | What happens | How |
|---|---|---|
| 1. Live | Work, pay, eating, warmth, health, births, deaths | Each person |
| 2. Post | Each place posts prices, pay, openings, averages of its people | Each place |
| 3. Decide | Everyone looks, scores and puts in a request | Each person, all at once |
| 4. Settle | Requests that compete are settled and carried out | Each place |

**Deciding only reads; settling only writes.** In step 3 everybody sees the
same world as it stood, and nobody changes it, so the order people are taken
in can't matter. In step 4:

- **Openings, healers and school places** go to those they suit best (most
  experienced, most ill, longest waiting), and chance breaks ties. The rest
  stay as they are and may try again next quarter.
- **Marriage** needs both to say yes.
- **Moves** are carried out last: people leave one place's list and join
  another's.
- **Prices and pay** then move with what was wanted and what there was.

Refusals matter: a trade everybody wants fills up and its pay falls, so the
next person thinks again.

## 7. The world around them

Just enough for the choices to mean something:

- **Places** (about 100 to 500), each with land, homes, and distances to the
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

## 8. Making it fast

**Target:** 500,000 people, a quarter in **0.1 s on 4 cores**; 100 years in
about 40 s. Tenfold fewer people should take about a tenth of the time.

**Is that within reach?** In this project's earlier test a small decision
for each person took 8.5 billionths of a second in Rust on one core
(`STATUS.md`). The one here is far richer. Allowing half a millionth of a
second a person, 60 times as much, 500,000 people take 0.25 s on one core
and about 0.06 s on four, which leaves the rest for settling. The first step
of the build measures it.

How:

1. **Rust**, in a crate of its own beside the others (`rust/econ-agents`),
   needing none of them.
2. **Small people.** All that a decision reads fits in 64 bytes, one gulp of
   memory for the processor; the rest (parents, history) sits in another 64
   that is read only when needed. 500,000 people take about 64 MB.
3. **Neighbours in memory.** People are kept side by side by place, and put
   back in order about once a year.
4. **All cores at once.** Deciding only reads, so people can be shared out
   among cores freely. Settling is shared out by place.
5. **Work shared once.** What is the same for everybody in a place (pay by
   trade, averages, the places heard of there) is worked out once for the
   place, not by each person.
6. **Short lists.** At most about a dozen options, never all places or all
   possible spouses.
7. **Cheap ways out.** Options that can't happen are dropped before scoring:
   the healthy don't weigh the healer, the married don't weigh marrying.
8. **No memory asked for** during a quarter; the dead leave room that the
   newborn take.

**On tables.** People still lie one after another in memory, because that is
what makes it fast. The change is in who decides: each entry is one person,
and the decision is written for one person ("I, with my coins and my
fears"), not for a column.

**Luck of their own.** Each person's chance comes from the run's seed, who
they are, the quarter and the question asked. So a run gives the same result
on one core or eight, and two runs with and without an event share all their
luck until the event touches someone.

**The narrow door.** People see the world only through what a place posts,
and change it only through requests. Anything that can post and settle can
hold them, the existing engine included, later.

## 9. How we would know it works

| Test | What should happen |
|---|---|
| One person, fixed world | The ill and well-off see a healer; the poor put it off; the young study and the old don't; the hungry move |
| Alone or in a crowd | A person decides the same whatever order people are taken in |
| Cores | The same result on one core and on four |
| Coins and people | Conserved every quarter |
| Ordinary years | People, prices and trades settle and don't drift for 100 years |
| Variety | People in the same spot with different traits choose differently |
| Bad harvest | The poor leave first; marriages and births fall, then recover |
| Plague | Pay rises, survivors marry and move into empty places |
| Slump in crafts | Craftsmen change trade over some quarters, not at once |
| Speed | Timed at 100,000, 300,000 and 500,000 people at every step |

**The main risk** is herding: everybody sees the same good place and goes at
once, then all come back. Four things work against it: chance in choosing,
hearing of only a few places, openings that run out, and the pause after a
big change. The 100-year run shows whether they are enough.

## 10. Order of work, once agreed

1. **People and time:** the person, ageing, births and deaths, satisfaction
   worked out and nothing decided. Timed at 500,000.
2. **Deciding in a fixed world:** the scoring, with the healer, saving and
   changing trade. Timed again.
3. **Moving.**
4. **A live world:** choices move prices, pay and openings.
5. **Marriage and children.**
6. **Study and apprenticeship,** with the time budget and rest.
7. **Events,** and paired runs with and without them.
8. **Later:** owning land, lending, starting a workshop, contacts and
   rumours, joining the existing engine.

## 11. Still open

1. **Couples.** Do they share one purse and need both to agree on moving and
   children (proposed), or is each fully on their own?
2. **Land.** Farmers of a place share its land equally at first. Owning it
   matters much around 1300, but adds buying, selling and inheriting.
   (Proposed: later.)
3. **Small children's schooling.** Do both parents decide, or the one who
   gains by it? (Proposed: both, as with moving.)
