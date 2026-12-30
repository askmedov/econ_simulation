# Families that act on how satisfied they are: a design

Status: **a design, nothing built.** Written December 2026.

- **Decided** marks what the user has settled.
- The rest is proposed, and open to change.
- Every number is a starting guess to calibrate, unless it is given as
  today's.

## 1. The idea

Families have needs and hopes. When life falls well short of them, a family
looks for something to do about it: see a healer, change a member's trade,
move away, and later marry off or apprentice its children. What many
families choose changes pay, prices, land and villages, and that changes how
satisfied everyone is next month.

**Decided:**

1. The agent goes into the existing economy of around 1300.
2. The **family** decides, not each person.
3. Satisfaction sets **how many** families leave a place and **which**. The
   place's score then only guides where they go.
4. No divorces for now.
5. Grown, unmarried children may leave on their own.
6. Families pay healers a small fee; those on the council's relief pay
   nothing.
7. Families judge security, family and standing half against their own past
   and half against their neighbours.
8. Rest waits until there is a time budget, which comes with schooling.

## 2. What the engine does today

| | Today (Rust engine) | With this design |
|---|---|---|
| Age, health, trade, married or not | Each person's | The same |
| Coins, land, grain, animals, debts, loans | Each family's | The same |
| Traits (caution, thrift, nerve, learning, attachment, patience) | Each family's | The same, and they also weigh its choices |
| Skill | Drawn at birth, never changes | Joined by experience in a trade |
| Reading | A share of each place's people | The same at first; a child's own later |
| Satisfaction | None | New, each family's |
| Changing trade | Trades with too many workers let some go by chance, and they join a short trade by chance | Families choose who goes, and where |
| Healers | Hired by the council; they see those most at risk, for free | Families choose to go, and pay if they can |
| Leaving | The place's score sets how many; traits and hunger share it out among families | Each family's own situation sets both |
| Marrying | By chance, less where a wage can barely feed a family | The family's own means decide (later) |

## 3. Who the agent is

**The family** holds the wealth, has the traits and makes the choices.

**Its members** differ in age, health, trade and experience, and each counts
in how satisfied the family is.

**Grown, unmarried children may leave on their own.** They compare
staying with going. The family then loses a worker and has one mouth less to
feed, so a crowded holding pushes its young out and a short-handed one keeps
them.

What the agent gains:

| New | Held by | For |
|---|---|---|
| Satisfaction, by part | Family | Seeing what is wrong |
| What it expects, by part | Family | Judging whether life is good or bad |
| Months it has been dissatisfied | Family | Not acting on one bad month |
| Months until its next big decision | Family | Not flipping back and forth |
| Months in the present trade | Person | The cost of changing trade |

## 4. Satisfaction

It is worked out each month from parts, never set directly. Each part runs
from 0 (as bad as can be) to 1 (nothing lacking).

| Part | Measured by | Whose |
|---|---|---|
| Food and warmth | Share of the need eaten; share of the firewood needed | Family |
| Health | Members' health | Each member |
| Security | Months of grain and coins in store, land held, less debts | Family |
| Family | Recent deaths; grown members still unmarried | Each member |
| Standing | Wealth a head | Family |

**Members.** A part that belongs to members is their average, with the
worst-off counting extra: one very sick child moves a family more than five
members with colds.

**Needs come first.** Food and warmth, and health, multiply the rest:

> satisfaction = food and warmth x health x (weighted average of security,
> family and standing)

So no standing in the village makes up for hunger. Traits tilt the weights:
a thrifty family gives security more.

**Rest is left out for now.** It belongs in satisfaction, but the engine
doesn't track the days each person works. It can come with a time budget,
which schooling needs too.

## 5. What a family expects

- **Food, warmth and health** are judged against actual need. Nobody gets
  used to starving.
- **Security, family and standing** are judged half against the family's own
  past few years and half against its neighbours.
- **Expectations rise faster than they fall**: over about one year up and
  three years down. A loss hurts for longer than a gain pleases.

A part's **shortfall** is what the family expects less what it has, never
below zero. Shortfalls, not satisfaction itself, start a decision.

## 6. How a family decides

Each month:

1. **Notice.** Is any part well short, and has it been for several months
   (about three)? If not, carry on.
2. **List** what could help the part that is furthest short.
3. **Drop** what it can't do: no coins, no opening, nowhere better to go.
4. **Compare.** For each, the expected gain less its cost and risk. Patient
   families accept a longer wait for the gain; cautious ones mind the risk
   more.
5. **Choose by chance**, the larger the gain the likelier, with doing
   nothing always among the choices. Families in the same spot don't all act
   in the same month.

**Big decisions** (a member changes trade, the family moves) come one at a
time, followed by a pause of about six months. **Small ones** (seeing a
healer, saving, spending) can come in any month. Saving, lending and holding
back grain stay as they are now in `minds.rs`.

**Emergencies skip the wait.** Today's rules for fleeing famine, plague and
raiders stay as they are. A family that flees doesn't also weigh a move.

## 7. The first version: three decisions

### Moving

- A family weighs life here against the best place it could reach: the
  likely living and safety there, less the journey, the land and kin left
  behind, and the risk.
- Land, attachment and small children hold it back. Having no land, and
  neighbours who have already left, make it likelier to go.
- Where it goes stays as now: better places, nearer ones, larger ones, the
  market town, or beyond.

**This reverses an earlier choice, so it needs care.** The first version of
minds let each family's hunger push it out on top of its place's score.
In ordinary years 53% more people left (PLAN.md, "Rust engine", section 8).
The steadier minds fixed that by letting the place alone decide how many go.
To keep it from coming back:

- The place's score stops driving departures altogether, so that hunger and
  danger don't count twice. It still guides where people go and who comes
  from beyond.
- What else the score holds must live on in the family's own view: a small
  village's handicap (nobody to marry, no plough team), land to spare, and
  the lord's take. Otherwise small villages would stop dying out.
- Departures are calibrated to today's in ordinary years: 2.5% of young
  single people a year, 0.2% of landless families, and a fifth of that for
  landholders.

### Changing trade

- **The market sets the openings; families choose who fills them.** Orders
  decide how many workers each trade wants, as now, and a twentieth of the
  gap closes each month, as now.
- Openings go to those who gain most by taking them. A family sends the
  member who gains most and loses least experience, often a young one.
- If too few come forward, a trade with too many workers lets its least
  experienced go, so that food and firewood still get made.
- A newcomer makes about 60% of what a practised worker does, and catches
  up over a year and a half.
- Young people coming of age choose the same way. Today they all join the
  trade most short of workers.

### Seeing a healer

- A family with a sick member decides whether to go, and pays a small fee.
- The fee goes to the council, which pays the healers as now, so coins are
  conserved.
- Families on the council's relief pay nothing.
- Healers' time still limits how many are seen, the most at risk first.
- Villages without a council have no healers, as now. Going to a healer in
  the market town can come later.

Expected: poor families just above relief put off care, and a council with
fees can afford more healers.

## 8. How choices feed back

| Choice | What it changes | Which then |
|---|---|---|
| Many leave a village | More land for each family that stays | Raises their security, slows the leaving |
| Many join a trade | More goods, lower prices and pay there | Fewer want to join |
| Few join a trade | Its goods grow dear | Draws workers |
| Many see healers | Healers run out of time | Only the most at risk are seen |
| Neighbours grow rich | Expectations rise | Satisfaction can fall while living improves |

The last is meant: a richer village isn't always a more satisfied one.

## 9. An example: a bad harvest

A family of six has little land and a month of grain left.

1. Food and security fall far short.
2. It could borrow, sell an animal, send a son into a trade, or move.
3. It owes too much already, so no one will lend.
4. Selling the animal feeds it now but hurts the next ploughing. The trade
   helps only if there are openings. Moving means giving up the land.
5. A cautious family sells the animal; a bolder one sends the son to weave.

In the first version borrowing and selling animals still follow today's
rules; only the trade and the move are weighed.

## 10. How we would know it works

| Test | What should happen |
|---|---|
| Switched off | Exactly today's results, number for number |
| Ordinary years | People, deaths, prices and departures within chance of today's |
| Drought | The landless leave first; landholders sell animals first |
| Plague | Survivors have more land and better pay, and satisfaction recovers |
| Wool slump | Weavers change trade over months, not at once |
| Small villages | Some still dwindle and die out |
| Forty years | Nothing drifts (the stress test) |
| Every month | Coins are conserved and people add up |

**What each decision adds** is measured too: first satisfaction worked out
but driving nothing, then each of the three decisions switched on alone.

**Speed.** Minds cost 11% at 100,000 people. Only dissatisfied families
weigh their choices, and the best place to go is worked out once per place,
not per family. Aim: no more than another 15%.

**Where it lives.** Settings in `econ_sim/config.py` like every other
number, the rules in the Rust engine only, with a random stream of its own
so that paired runs still share their luck.

## 11. Order of work, once the design is agreed

1. Satisfaction, measured and shown in the records and the viewer. Changes
   nothing.
2. Changing trade, with experience.
3. Seeing a healer.
4. Moving, last of the three: it changes long runs the most.
5. **Later:** marriage and children, then apprenticeship and schooling (with
   a time budget and each child's own reading), then selling land and
   animals and borrowing as weighed choices.
6. **Left out for now:** divorce, crime, protest, contacts, rumours,
   serfdom.

## 12. Still open

Nothing that stops the first step. The numbers marked as guesses are settled
by calibration as each step is built. Marriage and children, apprenticeship
and schooling, and the time budget need a design of their own before their
turn comes.
