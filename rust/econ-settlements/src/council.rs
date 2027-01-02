//! Running a place: who sits, what they decide, who commands the guards, and
//! when people have had enough.
//!
//! A council settles things once a year, in spring. It serves those who have a
//! say, in proportion to it, and it knows and cares only about its own place.
//! Everybody is heard, and the seats filled anew, only every few years, and
//! whenever something is the matter: counting the whole place takes far longer
//! than a few who sit together.

use crate::building::{Building, BUILDINGS};
use crate::chronicle::{Event, What, Who};
use crate::kind::Kind;
use crate::say::{Remembered, Rule, Say, Source, Weights};
use crate::settings::{Governing, Settings};
use crate::settlement::{Settlement, CRAFTS};
use econ_agents::luck::{Ask, Luck};
use econ_agents::person::{Person, CAPTAIN, COUNCIL, FARMING, GUARD, NOBODY, NOTHING, NO_OFFICE, RULER};
use econ_agents::place::Home;
use econ_agents::{Conditions, Country, LeftOffice, Place};
use std::ops::Range;

/// What a place remembers of how it is run. (Who holds which office, its
/// people know themselves: `Person::office`.)
#[derive(Clone, Debug, PartialEq)]
pub struct Council {
    pub seats: Vec<Seat>,
    /// Who commands the guards, if anybody does, and whether they rule alone.
    pub captain: u32,
    pub ruled: bool,
    pub guards: u32,
    /// How many of them are wanted against robbers and thieves; and the most
    /// there have been since somebody came to lead them.
    pub against_crime: u32,
    pub muster: u32,
    /// What it is called, and since which quarter; and what it has looked like
    /// lately, for how many years.
    pub rule: Rule,
    pub since: i32,
    pub lately: (Rule, u8),
    /// How much each building is worth to those who have a say, for what it
    /// costs. (0: they don't want it.)
    pub wants: [f32; BUILDINGS],
    /// The share of all pay that those who have a say spend on themselves; and
    /// the part of the whole levy that goes on that and on guards against
    /// nobody but their own people.
    pub court: f32,
    pub on_themselves: f32,
    /// How much people still speak of having risen, 1 when they just have.
    pub risen: f32,
    pub risings: u16,
    /// Years sat, by who sat, in order of their numbers; it fades.
    sat: Vec<(u32, f32)>,
    /// Who was thrown out, and until which quarter they can't sit again.
    thrown_out: Vec<(u32, i32)>,
    /// Whether everybody is to be heard next spring, whoever's turn it is.
    hears_all: bool,
    asked: Asked,
    /// What `Seat::need` is on average.
    pub(crate) need: f32,
    /// How much each source of a say counts here, if not as in the country.
    pub weights: Option<Weights>,
}

impl Default for Council {
    fn default() -> Council {
        Council {
            seats: Vec::new(),
            captain: NOBODY,
            ruled: false,
            guards: 0,
            against_crime: 0,
            muster: 0,
            rule: Rule::default(),
            since: 0,
            lately: (Rule::default(), 0),
            wants: [0.0; BUILDINGS],
            court: 0.0,
            on_themselves: 0.0,
            risen: 0.0,
            risings: 0,
            sat: Vec::new(),
            thrown_out: Vec::new(),
            hears_all: false,
            asked: Asked::default(),
            need: 1.0,
            weights: None,
        }
    }
}

/// An office given to somebody, by where they stand in their place, or taken
/// back.
pub(crate) type Given = (u32, u8);

/// What a draw is for.
#[derive(Clone, Copy)]
enum Draw {
    Stands,
    Backed,
    Bold,
    Rises,
    Enlists,
    Asked,
    /// How somebody misjudges a building, one for each.
    Misjudges = 32,
}

fn draw(luck: &Luck, id: u32, what: Draw) -> f32 {
    luck.draw(id, Ask::Founding, what as u32)
}

/// Somebody who sits, as they were when they were chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// Their number in the country.
    pub id: u32,
    /// Their part of all the say there is, and that of those behind them too.
    pub say: f32,
    pub weight: f32,
    traits: [u8; 6],
    schooling: u8,
    worth: Worth,
    /// How much more a farthing is to them than to others, by what they earn: the
    /// average pay a head, in times that in their home.
    pub(crate) need: f32,
}

impl Seat {
    /// How much of what they weigh is their own good; the rest is that of those
    /// who back them.
    pub(crate) fn own(&self) -> f32 {
        self.say / self.weight
    }

    pub(crate) fn caution(&self) -> f32 {
        of_255(self.traits[CAUTION])
    }

    pub(crate) fn attachment(&self) -> f32 {
        of_255(self.traits[ATTACHMENT])
    }

    pub(crate) fn thrift(&self) -> f32 {
        of_255(self.traits[THRIFT])
    }

    pub(crate) fn patience(&self) -> f32 {
        of_255(self.traits[PATIENCE])
    }

    /// What something is worth to them, by what it is worth to them alone and
    /// to others.
    fn weighs(&self, of: usize, others: &Worth) -> f32 {
        self.own() * self.worth[of] + (1.0 - self.own()) * others[of]
    }
}

/// What a little less of something, or more, is worth to somebody: the levy,
/// illness, dear food, dear goods, work for craftsmen, and danger.
type Worth = [f32; 6];

/// What people answered, when they were last asked what things are worth to
/// them.
#[derive(Clone, Debug, Default, PartialEq)]
struct Asked {
    /// How things were: pay in the crafts and on the land, food and illness.
    when: [f32; 4],
    others: Worth,
}

impl Asked {
    fn now(conditions: &Conditions) -> [f32; 4] {
        [conditions.pay[CRAFTS], conditions.pay[FARMING], conditions.food_price as f32, conditions.illness]
    }

    /// Whether things are about as they were.
    fn holds(&self, conditions: &Conditions) -> bool {
        Asked::now(conditions).iter().zip(self.when).all(|(now, then)| (now - then).abs() <= 0.1 * then)
    }
}

impl Council {
    pub fn sits(&self) -> bool {
        !self.seats.is_empty()
    }

    fn remembered<'a>(&'a self, property: &'a [(u32, f32)], s: &Governing) -> Remembered<'a> {
        let weights = self.weights.unwrap_or(s.weights);
        Remembered { sat: &self.sat, property, captain: self.captain, ruled: self.ruled, risen: self.risen, weights }
    }

    /// Whether nothing but force counts here.
    fn held_by_force(&self, s: &Governing) -> bool {
        self.weights.unwrap_or(s.weights).iter().enumerate().all(|(k, &w)| (w > 0.0) == (k == Source::Force as usize))
    }

    fn force_counts(&self, s: &Governing) -> f32 {
        self.weights.unwrap_or(s.weights)[Source::Force as usize]
    }

    /// How much of a levy somebody who sits would rather pay than bear a
    /// certain danger to people's lives.
    pub(crate) fn danger_worth(&self, x: &Seat) -> f32 {
        let weighs = |of: usize| x.weighs(of, &self.asked.others);
        (weighs(DANGER) / weighs(LEVY).max(1e-3)).min(200.0)
    }

    fn nobody_rules(&mut self) {
        (self.ruled, self.captain) = (false, NOBODY);
    }
}

/// How much more a farthing is to those who earn less than others (`Seat::need`).
struct Needs {
    /// What is earned a head.
    earned: f32,
    average: f32,
}

impl Needs {
    fn of(place: &Place) -> Needs {
        let earned = place.homes.iter().map(|home| home.earned as f32).sum::<f32>();
        let people = place.people.len().max(1) as f32;
        let mut needs = Needs { earned: earned / people, average: 1.0 };
        needs.average = place.homes.iter().map(|home| home.members as f32 * needs.of_home(home)).sum::<f32>() / people;
        needs
    }

    fn of_home(&self, home: &Home) -> f32 {
        (self.earned * home.members as f32 / home.earned.max(1) as f32).clamp(0.25, 4.0)
    }
}

/// What more than half agree to, each asking for some amount with the weight
/// behind them: the one in the middle.
pub(crate) fn agreed(mut asked: Vec<(f32, f32)>) -> f32 {
    asked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = 0.5 * asked.iter().map(|x| x.1).sum::<f32>();
    let mut behind = 0.0;
    let middle = asked.iter().find(|x| {
        behind += x.1;
        behind >= half
    });
    middle.map_or(0.0, |x| x.0)
}

fn of_255(x: u8) -> f32 {
    x as f32 / 255.0
}

/// Whether somebody with the guards behind them would rather rule.
fn is_bold(p: &Person, luck: &Luck, s: &Governing) -> bool {
    let bold = 0.6 * of_255(p.ambition) + 0.4 * (1.0 - of_255(p.caution));
    bold + s.boldness_varies * (draw(luck, p.id, Draw::Bold) - 0.5) > s.bold_from
}

impl Settlement {
    pub(crate) fn tell(&mut self, quarter: i32, what: What) {
        self.chronicle.push(Event { quarter, what });
    }

    /// Some who held an office died or moved away this quarter. A ruler's child
    /// may take their place at once.
    pub(crate) fn lose(
        &mut self,
        left: &[LeftOffice],
        place: &Place,
        quarter: i32,
        luck: &Luck,
        s: &Governing,
    ) -> Option<Given> {
        let mut given = None;
        for LeftOffice { person, died } in left {
            self.council.seats.retain(|seat| seat.id != person.id);
            self.council.guards -= (person.office == GUARD && self.council.guards > 0) as u32;
            if person.id != self.council.captain {
                continue;
            }
            self.council.captain = NOBODY;
            self.council.hears_all = true;
            if !self.council.ruled {
                continue;
            }
            let theirs =
                |p: &Person| (p.mother == person.id || p.father == person.id) && p.years(quarter) >= s.rules_from;
            let heirs = place.people.iter().enumerate().filter(|(_, p)| theirs(p) && is_bold(p, luck, s));
            let (after, heir) = (Who::of(person, quarter), heirs.min_by_key(|(_, p)| (p.born, p.id)));
            let Some((number, heir)) = heir else {
                self.council.nobody_rules();
                self.tell(quarter, What::NobodyAfter { after, died: *died });
                continue;
            };
            self.council.captain = heir.id;
            self.tell(quarter, What::Heir { who: Who::of(heir, quarter), after, died: *died });
            given = Some((number as u32, RULER));
        }
        given
    }

    /// The spring meeting. Gives back the offices that change hands.
    pub(crate) fn hold_council(
        &mut self,
        country: &Country,
        number: usize,
        conditions: &Conditions,
        luck: &Luck,
        s: &Settings,
    ) -> Vec<Given> {
        let (place, quarter, g) = (&country.places[number], country.quarter, &s.governing);
        let grown_from = country.settings().grown * 4;
        if !g.councils || self.kind < Kind::Hamlet {
            // (neighbours see to it)
            self.settle_levy(s);
            self.services.nobody_decides();
            let before = std::mem::take(&mut self.council);
            self.council.weights = before.weights;
            self.order.hard = s.policing.hard.unwrap_or(0.0);
            if !before.sits() && before.captain == NOBODY {
                return Vec::new();
            }
            let held = place.people.iter().enumerate().filter(|(_, p)| p.office != NO_OFFICE);
            return held.map(|(number, _)| (number as u32, NO_OFFICE)).collect();
        }
        self.council.sat.iter_mut().for_each(|x| x.1 *= 1.0 - g.families_fade);
        self.council.sat.retain(|x| x.1 > 0.05);
        self.council.risen *= 1.0 - g.risen_fades;
        self.council.thrown_out.retain(|x| x.1 > quarter);

        // (what those who have sat till now would say)
        let wanted = self.agree_on_guards(place.workers.iter().sum::<u32>() as f32, s);
        let their_turn = (quarter / 4 + number as i32) % g.sits_for == 0;
        let c = &self.council;
        let hears_all = their_turn
            || !c.sits()
            || c.hears_all
            || wanted.0.abs_diff(c.guards) > (c.guards / 2).max(2)
            || self.may_rise(place, g)
            || !c.asked.holds(conditions);
        if !hears_all {
            self.council.seats.iter().for_each(|seat| has_sat(&mut self.council.sat, seat.id));
            self.call_it(self.council.lately.0, quarter, g);
            self.decide(place, self.council.guards, s);
            return Vec::new();
        }

        self.council.hears_all = false;
        let property = self.services.property(self.purse.wage, s);
        let mut say = Say::of(place, quarter, grown_from, &self.council.remembered(&property, g), g);
        if say.numbers.is_empty() {
            return Vec::new();
        }
        self.council.guards = say.guards;
        if self.may_rise(place, g) && self.rise(place, &say, quarter, luck, g) {
            say = Say::of(place, quarter, grown_from, &self.council.remembered(&property, g), g);
        }
        self.call_it(say.rule, quarter, g);
        self.stand_down(place, wanted.0, &say, quarter, luck, g);

        let seated = self.elect(place, &say, luck, g);
        if seated.is_empty() {
            self.settle_levy(s);
            self.services.nobody_decides();
            return say.officials.iter().map(|&number| (number, NO_OFFICE)).collect();
        }
        self.ask_around(country, number, conditions, &seated, luck);
        let (guards, against_crime) = self.agree_on_guards(say.numbers.len() as f32, s);
        self.council.against_crime = against_crime;
        self.decide(place, guards, s);
        self.appoint_captain(place, &seated, guards, quarter, g);
        self.give_offices(place, &say, &seated, guards, quarter, luck)
    }

    /// What it is called changes only once it has been so for some years.
    fn call_it(&mut self, rule: Rule, quarter: i32, s: &Governing) {
        // (where only force counts there is a captain from the first meeting on)
        let rule = if self.council.held_by_force(s) { Rule::Dictatorship } else { rule };
        let c = &mut self.council;
        c.lately = (rule, if rule == c.lately.0 { c.lately.1.saturating_add(1) } else { 1 });
        let first = !c.sits() && c.since == 0;
        if first {
            (c.rule, c.since) = (rule, quarter);
        } else if rule != c.rule && c.lately.1 >= s.called_after {
            (c.rule, c.since) = (rule, quarter);
            self.tell(quarter, What::Governed(rule));
        }
    }

    /// Once there is little left for the guards to do, whoever leads them sends
    /// them home, or doesn't, if they think that they have enough of them.
    fn stand_down(&mut self, place: &Place, wanted: u32, say: &Say, quarter: i32, luck: &Luck, s: &Governing) {
        let c = &self.council;
        if c.captain == NOBODY || c.ruled || 2 * wanted >= c.muster {
            return;
        }
        let here = |number: u32| place.people[number as usize].id == c.captain;
        let Some(at) = say.numbers.iter().position(|&number| here(number)) else { return };
        let captain = &place.people[say.numbers[at] as usize];
        let who = Who::of(captain, quarter);
        if say.say[at] >= s.enough_to_rule && is_bold(captain, luck, s) {
            self.council.ruled = true;
            self.tell(quarter, What::SeizedPower(who));
        } else {
            (self.council.captain, self.council.muster) = (NOBODY, 0);
            self.tell(quarter, What::WentHome(who));
        }
    }

    /// Those who would sit come forward: mostly the ambitious and the attached,
    /// who have long lived here. People back whom they think well of, each with
    /// the weight of their say. Gives back where they stand among its people.
    fn elect(&mut self, place: &Place, say: &Say, luck: &Luck, s: &Governing) -> Vec<usize> {
        let n = say.numbers.len() as f32;
        let seats = s.seats[self.kind as usize];
        let mut best: Vec<(f32, usize)> = Vec::with_capacity(seats + 1);
        for &(wants, at) in &say.may_sit {
            let at = at as usize;
            let (p, has) = (&place.people[say.numbers[at] as usize], say.say[at]);
            let may_not = || self.council.thrown_out.iter().any(|x| x.0 == p.id) || self.order.robbers.contains(&p.id);
            if wants + draw(luck, p.id, Draw::Stands) <= 1.0 || may_not() {
                continue;
            }
            let rules = self.council.ruled && p.id == self.council.captain;
            let backed = 0.5 * has * n + of_255(p.standing) + 1.5 * draw(luck, p.id, Draw::Backed);
            let backed = if rules { f32::INFINITY } else { backed };
            if best.len() == seats && backed <= best[seats - 1].0 {
                continue;
            }
            let after = best.partition_point(|x| x.0 >= backed);
            best.insert(after, (backed, at));
            best.truncate(seats);
        }
        let needs = Needs::of(place);
        self.council.need = needs.average;
        let theirs: f32 = best.iter().map(|x| say.say[x.1]).sum();
        let behind = (1.0 - theirs).max(0.0) / best.len().max(1) as f32;
        let seat = |&(_, at): &(f32, usize)| {
            let p = &place.people[say.numbers[at] as usize];
            let (traits, schooling) = (p.traits(), p.schooling);
            let need = needs.of_home(&place.homes[p.home as usize]);
            Seat { id: p.id, say: say.say[at], weight: say.say[at] + behind, traits, schooling, worth: [0.0; 6], need }
        };
        self.council.seats = best.iter().map(seat).collect();
        self.council.seats.iter().for_each(|seat| has_sat(&mut self.council.sat, seat.id));
        best.into_iter().map(|(_, at)| say.numbers[at] as usize).collect()
    }

    /// Guards are hired against robbers and thieves, and kept against one's own
    /// people. Gives back how many there are to be, and how many of them for the
    /// former.
    fn agree_on_guards(&self, grown: f32, s: &Settings) -> (u32, u32) {
        let (c, g) = (&self.council, &s.governing);
        if !c.sits() || self.kind < Kind::Village && !c.held_by_force(g) {
            return (0, 0);
        }
        if let Some(held) = s.policing.guards {
            let guards = (held * grown).round() as u32;
            return (guards, guards);
        }
        let asks = |keeps: bool| {
            let share = |x: &Seat| {
                let least = if keeps && c.ruled && x.id == c.captain { g.ruler_keeps } else { 0.0 };
                self.guards_worth_having(x, grown, s).max(least)
            };
            let wants = |x: &Seat| (share(x) * grown * (0.6 + 0.8 * x.caution()), x.weight);
            agreed(c.seats.iter().map(wants).collect()).round() as u32
        };
        let (guards, against_crime) = (asks(true), asks(false));
        // (even a hamlet held by force has a few)
        (if c.held_by_force(g) { guards.max(3) } else { guards }, against_crime)
    }

    /// What they settle for the year: which buildings are worth their cost, how
    /// much they take for themselves, and so the levy. Each asks for what is
    /// best for those behind them and for themselves, in proportion; more than
    /// half of the say behind them must agree.
    fn decide(&mut self, place: &Place, guards: u32, s: &Settings) {
        let g = &s.governing;
        let (seats, others) = (std::mem::take(&mut self.council.seats), self.council.asked.others);
        let all: f32 = seats.iter().map(|x| x.weight).sum();
        let (paid, wage) = (self.purse.paid.max(1.0), self.purse.wage);
        let opinions = Luck::new(0x0091_0105, 0);
        for what in Building::ALL {
            let (of, by, besides) = self.brings(what, s);
            let yearly = s.wear + self.lack(what, s) / s.catches_up;
            let cost = self.needed(what, s) * s.plan(what).cost * yearly * wage / paid;
            let (mut ayes, mut sum) = (0.0, 0.0);
            for x in &seats {
                let knows = (x.schooling as f32 / g.schooled).min(1.0);
                let out = 2.0 * luck_of_opinion(&opinions, x.id, what) - 1.0;
                let judges = 1.0 + g.misjudges * (1.0 - knows) * out;
                let looks_ahead = if what.lasts() { 0.5 + of_255(x.traits[PATIENCE]) } else { 1.0 };
                let good = (by * x.weighs(of, &others) + besides) * judges * looks_ahead;
                let good = good - cost * x.weighs(LEVY, &others) * (0.5 + of_255(x.traits[THRIFT]));
                ayes += if good > 0.0 { x.weight } else { 0.0 };
                sum += x.weight * (good / cost.max(1e-9)).max(0.0);
            }
            self.council.wants[what as usize] = if ayes > 0.5 * all { (sum / all).max(1e-6) } else { 0.0 };
        }
        // The more people grumble and the fewer guards there are, the more those
        // who sit dread what a levy does to them. So a farthing levied weighs
        // more than a farthing, and the more so the more is levied already.
        let grown = place.workers.iter().sum::<u32>().max(1) as f32;
        let grumbles = place.usual.grievance + 0.5 * self.council.risen;
        let dreads = g.dread * (1.0 + g.dread_grows * grumbles) / (1.0 + g.guards_calm * guards as f32 / grown);
        let weighs = |x: &Seat| 1.0 + 2.0 * dreads * x.caution() * self.purse.levy / x.weighs(LEVY, &others).max(1e-3);
        let weighs: Vec<f32> = seats.iter().map(weighs).collect();
        self.decide_services(&seats, &weighs, s);
        self.council.seats = seats;

        // For themselves, as much as is worth it to them, for what it costs
        // all, and as far as they dare.
        let c = &self.council;
        let for_works = (self.for_works(s) + self.for_services(s)) / paid;
        let for_guards = guards as f32 * g.guard_costs * wage / paid;
        let room = (g.levy_most - for_works - for_guards).clamp(0.0, c.court + g.court_grows);
        let theirs: f32 = c.seats.iter().map(|x| x.say).sum();
        let asks = |x: &Seat| {
            let greed = of_255(x.traits[AMBITION]) * (1.0 - of_255(x.traits[ATTACHMENT]));
            let gets = paid * x.say / theirs.max(1e-9) / wage.max(1.0);
            // What it is worth grows ever more slowly with the share (by the
            // logarithm), and what they dread ever faster (by the square):
            // somewhere it is best.
            let (good, fears) = (x.own() * greed * g.comfort, dreads * of_255(x.traits[CAUTION]));
            let bad = x.weighs(LEVY, &others) + 2.0 * fears * for_works;
            let (a, b) = (2.0 * fears * gets, gets * bad + 2.0 * fears);
            let c = bad - good * gets;
            let best = if a > 1e-9 { ((b * b - 4.0 * a * c).sqrt() - b) / (2.0 * a) } else { -c / b.max(1e-9) };
            (if c < 0.0 { best.clamp(0.0, room) } else { 0.0 }, x.weight)
        };
        let court = agreed(c.seats.iter().map(asks).collect());
        let levy = (for_works + for_guards + court).clamp(0.0, g.levy_most);
        // (Held to less, they have to do without.)
        let levy = self.purse.held.unwrap_or(levy);
        let court = court.min((levy - for_works - for_guards).max(0.0));
        let against_their_own = 1.0 - c.against_crime as f32 / guards.max(c.against_crime).max(1) as f32;
        let on_themselves = court + for_guards * against_their_own;

        // How hard a hand they would have. (Customs change slowly.)
        let wants = |x: &Seat| (self.hardness_wanted(x, grumbles, dreads, &s.policing), x.weight);
        let hard = agreed(c.seats.iter().map(wants).collect()) - self.order.hard;
        let by = s.policing.changes;
        self.order.hard = s.policing.hard.unwrap_or(self.order.hard + hard.clamp(-by, by));
        self.council.court = court;
        self.council.on_themselves = if levy > 0.0 { (on_themselves / levy).min(1.0) } else { 0.0 };
        self.purse.levy = levy;
    }

    /// What one building brings its people, if there is as much of it as they
    /// have use for: what it changes and by how much, and what it is worth
    /// besides.
    fn brings(&self, what: Building, s: &Settings) -> (usize, f32, f32) {
        let g = &s.governing;
        match what {
            Building::Well => (ILLNESS, s.wells_help, 0.0),
            Building::Drains => (ILLNESS, s.drains_help, 0.0),
            Building::Hospital => (ILLNESS, s.hospital_helps, 0.0),
            Building::Mill => (FOOD, s.mills_help, 0.0),
            Building::Road => {
                let dearer = s.goods_from_afar * self.to_market;
                (GOODS, dearer * s.road_helps / (1.0 + dearer), 0.0)
            }
            Building::MarketPlace => {
                let brings = self.market_people.max(s.market_opens) / s.market_custom;
                let without = (self.livings(0.0, s)[CRAFTS] - self.market_people / s.market_custom).max(1.0);
                let pay = (1.0 + brings / without).powf(s.shared_custom).min(s.custom_most);
                (CRAFT, pay - 1.0, 0.0)
            }
            Building::Street => (LEVY, 0.0, g.worth_of_homes),
            Building::HealersHouse => (LEVY, 0.0, g.worth_of_healer),
            Building::School => (LEVY, 0.0, g.worth_of_school),
        }
    }

    /// How angry a grievance makes people here: more where much of what is
    /// levied isn't given back, and where they are punished hard.
    fn angers(&self, s: &Governing) -> f32 {
        s.anger * (s.levy_alone + self.council.on_themselves + s.hard_rouses * self.order.hard)
    }

    /// Whether enough may have had enough for it to be worth going over
    /// everybody. (Hardly anybody has three times the usual grievance and
    /// little patience with it.)
    fn may_rise(&self, place: &Place, s: &Governing) -> bool {
        self.angers(s) * place.usual.grievance * 9.0 >= 1.0
    }

    /// Whether people have had enough: much is taken, little of it given back,
    /// and they have no say. Each joins sooner the more of their neighbours do,
    /// and later the more guards there are.
    fn rise(&mut self, place: &Place, say: &Say, quarter: i32, luck: &Luck, s: &Governing) -> bool {
        let n = say.numbers.len() as f32;
        let angers = self.angers(s);
        if n < s.can_meet {
            return false;
        }
        let guards = self.council.guards as f32 / n * self.council.force_counts(s);
        let fear_of_guards = s.fear_of_guards * (0.5 + self.order.hard);
        let ready = say.numbers.iter().zip(&say.say).filter_map(|(&number, say)| {
            let p = &place.people[number as usize];
            let no_say = 1.0 - 0.8 * (say * n).min(1.0);
            let bears = 2.4f32.powf(1.0 - 2.0 * of_255(p.decisiveness));
            let ready = angers * of_255(p.grievance) * no_say / bears;
            // (At most all the others join, which makes three times as ready.)
            let ready = if ready * 3.9 > 1.0 { ready * (0.7 + 0.6 * draw(luck, p.id, Draw::Rises)) } else { 0.0 };
            (ready * 3.0 > 1.0 && p.office == NO_OFFICE).then(|| (ready, 0.3 + of_255(p.caution)))
        });
        let ready: Vec<(f32, f32)> = ready.collect();
        let mut joined = 0.0;
        for _ in 0..8 {
            let risk = fear_of_guards * guards / (0.1 + joined);
            let joins = ready.iter().filter(|(ready, fears)| ready * (1.0 + 2.0 * joined) > 1.0 + risk * fears);
            joined = joins.count() as f32 / n;
        }
        if joined < s.rise_from {
            return false;
        }
        let ruler = place.people.iter().find(|p| self.council.ruled && p.id == self.council.captain);
        let won = joined > s.rise_from + s.worth_of_a_guard * guards;
        let against = ruler.map(|p| Who::of(p, quarter));
        self.tell(quarter, What::Rose { joined: (joined * 100.0).round() as u8, against, won });
        let c = &mut self.council;
        c.risings += 1;
        if won {
            // Those who sat are nobody now, and for a generation. Other
            // families keep a little of their standing.
            let sat = c.seats.iter().map(|seat| seat.id).chain((c.captain != NOBODY).then_some(c.captain));
            c.thrown_out.extend(sat.map(|id| (id, quarter + s.out_for * 4)));
            c.sat.retain(|x| !c.thrown_out.iter().any(|out| out.0 == x.0));
            c.sat.iter_mut().for_each(|x| x.1 *= s.keeps_after_rising);
            c.nobody_rules();
            c.seats.clear();
            c.risen = 1.0;
        }
        won
    }

    /// Who leads the guards, if there are any.
    fn appoint_captain(&mut self, place: &Place, seated: &[usize], guards: u32, quarter: i32, s: &Governing) {
        let held_by_force = self.council.held_by_force(s);
        if guards == 0 {
            if self.council.ruled {
                if let Some(ruler) = place.people.iter().find(|p| p.id == self.council.captain) {
                    self.tell(quarter, What::SteppedDown(Who::of(ruler, quarter)));
                }
            }
            self.council.nobody_rules();
        } else if self.council.captain == NOBODY && (guards >= s.led_from || held_by_force) {
            // One of their own leads the guards: whoever most are behind, of
            // those who are still up to it.
            let fit = |seat: usize| place.people[seated[seat]].years(quarter) < 55;
            let weight = |seat: usize| (fit(seat), self.council.seats[seat].weight);
            let more = |a: (bool, f32), b: (bool, f32)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1));
            let most = (0..seated.len()).max_by(|&a, &b| more(weight(a), weight(b)).then(b.cmp(&a)));
            let captain = &place.people[seated[most.expect("somebody sits")]];
            self.council.captain = captain.id;
            (self.council.ruled, self.council.muster) = (held_by_force, guards);
            self.tell(quarter, What::Captain(Who::of(captain, quarter)));
        }
    }

    /// Who holds which office from now on.
    fn give_offices(
        &mut self,
        place: &Place,
        say: &Say,
        seated: &[usize],
        guards: u32,
        quarter: i32,
        luck: &Luck,
    ) -> Vec<Given> {
        let sits = |number: usize| seated.contains(&number);
        let fit = |p: &Person| (18..45).contains(&p.years(quarter)) && p.busy == NOTHING;
        let leads = if self.council.ruled { RULER } else { CAPTAIN };
        // (those who held an office, and those who sit now)
        let mut may_change: Vec<usize> = say.officials.iter().map(|&number| number as usize).collect();
        may_change.extend(seated);
        may_change.sort_unstable();
        may_change.dedup();
        let (mut given, mut left) = (Vec::new(), guards);
        for number in may_change {
            let p = &place.people[number];
            let office = if p.id == self.council.captain {
                leads
            } else if sits(number) {
                COUNCIL
            } else if p.office == GUARD && left > 0 && fit(p) {
                left -= 1;
                GUARD
            } else {
                NO_OFFICE
            };
            if office != p.office {
                given.push((number as u32, office));
            }
        }
        // (So that it isn't always the same who are asked first.)
        let first = (draw(luck, place.people[0].id, Draw::Enlists) * place.people.len() as f32) as usize;
        let around = (first..place.people.len()).chain(0..first);
        for number in around.filter(|_| guards > 0) {
            if left == 0 {
                break;
            }
            let p = &place.people[number];
            let may = !sits(number) && !self.order.robbers.contains(&p.id);
            if p.office == NO_OFFICE && p.caution < 160 && fit(p) && may {
                given.push((number as u32, GUARD));
                left -= 1;
            }
        }
        self.council.guards = guards - left;
        self.council.muster = self.council.muster.max(self.council.guards);
        given
    }

    /// Farthings a quarter for the works they want and for keeping up what
    /// stands, with something in reserve.
    fn for_works(&self, s: &Settings) -> f32 {
        let (upkeep, lacking) = (self.upkeep(s), self.lacking(s));
        let short = s.reserve * upkeep * self.purse.wage - self.purse.coins as f32;
        ((upkeep + lacking / s.catches_up) * self.purse.wage + short / 4.0).max(0.0)
    }
}

// Of `Worth`.
const LEVY: usize = 0;
const ILLNESS: usize = 1;
const FOOD: usize = 2;
const GOODS: usize = 3;
const CRAFT: usize = 4;
const DANGER: usize = 5;

// Of `Person::traits`.
const CAUTION: usize = 1;
const PATIENCE: usize = 2;
const THRIFT: usize = 3;
const ATTACHMENT: usize = 4;
const AMBITION: usize = 5;

/// Somebody sat for another year.
fn has_sat(sat: &mut Vec<(u32, f32)>, id: u32) {
    match sat.binary_search_by_key(&id, |x| x.0) {
        Ok(at) => sat[at].1 += 1.0,
        Err(at) => sat.insert(at, (id, 1.0)),
    }
}

fn luck_of_opinion(luck: &Luck, id: u32, what: Building) -> f32 {
    luck.draw(id, Ask::Founding, Draw::Misjudges as u32 + what as u32)
}

impl Settlement {
    /// What a little less levy, illness, dear food, dear goods and danger, and
    /// better paid crafts, would be worth to each who sits, and to some others on
    /// average. (All that is built changes one of these, so each is asked about
    /// only once.)
    fn ask_around(&mut self, country: &Country, number: usize, conditions: &Conditions, seated: &[usize], luck: &Luck) {
        /// Others who are asked: some who live near each other.
        const OTHERS: usize = 16;
        /// Those who weigh less of their own good are taken to think like the
        /// others.
        const OWN: f32 = 0.2;
        let (now, prospects) = (conditions, country.prospects(number));
        let less = |price: u32, times: f32| (price as f32 * times).round() as u32;
        let by = |now: u32, then: u32| if now > 0 { (now - then) as f32 / now as f32 } else { 0.0 };
        let (food, goods) = (less(now.food_price, 0.9), less(now.goods_price, 0.75));
        let mut crafts = now.pay;
        crafts[CRAFTS] *= 1.1;
        let changed = [
            (Conditions { levy: (now.levy + 0.02).min(1.0), ..now.clone() }, -0.02),
            (Conditions { illness: now.illness * 0.9, ..now.clone() }, 0.1),
            (Conditions { food_price: food, ..now.clone() }, by(now.food_price, food)),
            (Conditions { goods_price: goods, ..now.clone() }, by(now.goods_price, goods)),
            (Conditions { pay: crafts, ..now.clone() }, 0.1),
            (Conditions { danger: now.danger + 0.002, ..now.clone() }, -0.002),
        ];
        let worth = |who: Range<usize>| -> Worth {
            let offers = |conditions: &Conditions| prospects.under(conditions, who.clone()).iter().sum::<f32>();
            let offers_now = offers(now);
            // (nobody is thought to want to be worse off)
            let better = |(then, by): &(Conditions, f32)| (offers(then) - offers_now) / (by * who.len() as f32);
            std::array::from_fn(|of| if changed[of].1 != 0.0 { better(&changed[of]).max(0.0) } else { 0.0 })
        };
        let people = country.places[number].people.len();
        let from = draw(luck, number as u32, Draw::Asked) * (people.saturating_sub(OTHERS) + 1) as f32;
        let others = worth(from as usize..(from as usize + OTHERS).min(people));
        self.council.asked = Asked { when: Asked::now(now), others };
        for (seat, &at) in self.council.seats.iter_mut().zip(seated) {
            seat.worth = if seat.own() > OWN { worth(at..at + 1) } else { others };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_agreed_takes_more_than_half_of_the_say_or_one_who_has_it() {
        assert_eq!(agreed(vec![(0.0, 0.2), (0.5, 0.2), (0.1, 0.2), (0.9, 0.2), (0.2, 0.2)]), 0.2);
        assert_eq!(agreed(vec![(0.0, 0.1), (0.1, 0.1), (0.9, 0.6), (0.2, 0.2)]), 0.9);
        assert_eq!(agreed(vec![(0.0, 0.3), (0.0, 0.3), (0.9, 0.4)]), 0.0);
        assert_eq!(agreed(vec![]), 0.0);
    }

    /// Somebody with a part of the say, who is neither careful nor thrifty.
    fn seat(id: u32, say: f32, weight: f32, ambition: u8) -> Seat {
        let worth = [0.03, 0.015, 0.02, 0.01, 0.05, 2.5];
        Seat { id, say, weight, traits: [128, 128, 128, 128, 100, ambition], schooling: 16, worth, need: 1.0 }
    }

    /// A village whose council has settled things for some years.
    fn settled(seats: Vec<Seat>, guards: u32) -> Settlement {
        let s = Settings::default();
        let mut x = Settlement { kind: Kind::Village, people: 500, homes: 160, lived_in: 160, ..Default::default() };
        x.stands = Building::ALL.map(|what| x.needed(what, &s));
        (x.purse.paid, x.purse.wage, x.purse.coins) = (65_000.0, 220.0, 10_000);
        x.council.asked.others = seats[0].worth;
        x.council.seats = seats;
        let mut place = Place::default();
        place.workers[..3].copy_from_slice(&[300, 10, 30]);
        (0..12).for_each(|_| x.decide(&place, guards, &s));
        x
    }

    #[test]
    fn who_earns_little_would_rather_pay_a_levy_than_a_price() {
        let s = Settings::default();
        // (Each speaks only for themselves.)
        let decided = |need: f32, by: [f32; BUILDINGS]| {
            let mut x = settled((1..=5).map(|id| Seat { need, ..seat(id, 0.2, 0.2, 100) }).collect(), 0);
            (x.services.private, x.services.left_to_owners) = (by, [false; BUILDINGS]);
            (x.services.food_costs, x.services.used.food) = (60.0, 470.0);
            (x.services.used.visits, x.services.used.pupils) = (40.0, 2.0);
            let seats = std::mem::take(&mut x.council.seats);
            (0..4).for_each(|_| x.decide_services(&seats, &[1.0; 5], &s));
            x.services
        };
        let (poor, rich) = (decided(2.0, [0.0; BUILDINGS]), decided(0.5, [0.0; BUILDINGS]));
        assert_eq!((poor.paid, rich.paid), ([1.0; 2], [0.0; 2]));
        let mill = Building::Mill as usize;
        assert!(!poor.left_to_owners[mill] && rich.left_to_owners[mill]);
        assert!(poor.for_hungry > 0.0 && poor.cap == s.services.cap);
    }

    #[test]
    fn the_more_say_somebody_has_the_more_they_take_for_themselves() {
        let many = settled((1..=5).map(|id| seat(id, 0.003, 0.2, 200)).collect(), 0);
        let few = settled((1..=5).map(|id| seat(id, 0.09, 0.2, 200)).collect(), 0);
        let one = settled(vec![seat(1, 0.7, 0.8, 200), seat(2, 0.01, 0.1, 200), seat(3, 0.01, 0.1, 200)], 12);
        let takes = |x: &Settlement| x.council.court;
        assert!(takes(&many) < 0.002, "{}", takes(&many));
        assert!(takes(&few) > 0.005 && takes(&one) > takes(&few), "{}, {}", takes(&few), takes(&one));
        // (A ruler like this takes all that can be levied.)
        assert!((one.purse.levy - Settings::default().governing.levy_most).abs() < 1e-5, "{}", one.purse.levy);
        assert!(one.purse.levy > few.purse.levy && few.purse.levy > many.purse.levy);
        // But who has no ambition asks for little.
        let modest = settled(vec![seat(1, 0.7, 0.8, 5), seat(2, 0.3, 0.2, 5)], 12);
        assert!(takes(&modest) < 0.3 * takes(&one), "{} against {}", takes(&modest), takes(&one));
        // All of them see to what the place needs.
        for x in [many, few, one, modest] {
            assert!(x.council.wants[Building::Well as usize] > 0.0 && x.council.wants[Building::Street as usize] > 0.0);
        }
    }
}
