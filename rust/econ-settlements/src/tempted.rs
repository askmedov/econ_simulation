//! A stand-in for who turns to crime, until the agents decide it themselves
//! (the step after their ninth). It goes by section 19 of the design, and is
//! kept apart so that it can be thrown away.
//!
//! Only people who have had enough think of it. They weigh it as they would any
//! other living (`Country::prospects`), against their conscience and against
//! what happens to those who are caught. Conscience weighs less the more they
//! have had enough. Fear doesn't: that is what makes guards and the gallows
//! work where people are angriest.
//!
//! What it can't do from outside: those who live by robbery keep their trade
//! beside it, and those who are hanged or banished only rob no more.

use crate::order::{Crime, Sentence, Temptation};
use crate::payments::For;
use crate::raids::{draw, Draw, Said};
use crate::settings::Policing;
use crate::settlement::Settlement;
use econ_agents::luck::Luck;
use econ_agents::person::{Person, NOTHING, NO_OFFICE};
use econ_agents::{Conditions, Country, Place};

/// How much somebody has had: a grievance, hunger, and having fallen below the
/// life they were used to.
pub fn had_enough(p: &Person) -> f32 {
    let fell = |used: u16, now: u8| (used as f32 / 65535.0 - now as f32 / 255.0).max(0.0);
    let hunger = 1.0 - p.provided as f32 / 255.0;
    let fallen = fell(p.used_security, p.security) + fell(p.used_standing, p.standing);
    (p.grievance as f32 / 255.0 + hunger + 0.5 * fallen).min(1.0)
}

/// Somebody who has had enough, and what holds them back.
struct Tempted {
    /// How much a change has to bring to be made.
    threshold: f32,
    conscience: f32,
    /// How much they fear what may happen to them.
    fears: f32,
}

impl Tempted {
    fn by(person: &Person, had_enough: f32, s: &Policing) -> Tempted {
        let of = |x: u8| x as f32 / 255.0;
        Tempted {
            threshold: s.threshold * 2.4f32.powf(1.0 - 2.0 * of(person.decisiveness)),
            conscience: s.conscience
                * (1.0 - had_enough)
                * (0.5 + of(person.attachment))
                * (1.0 + person.children as f32),
            // (Nobody is without fear.)
            fears: s.fears * (0.4 + 1.2 * of(person.caution)),
        }
    }
}

impl Settlement {
    /// Who of its people steals this quarter, who takes to robbery and who
    /// gives it up, and who of them is caught at home.
    pub(crate) fn tempt(
        &mut self,
        country: &Country,
        number: usize,
        conditions: &Conditions,
        said: Said,
        luck: &Luck,
        s: &Policing,
    ) {
        let (place, quarter) = (&country.places[number], country.quarter);
        let offer = self.temptation(place, conditions.food_price, said, s);
        let at_home = self.guards_catch(place.workers.iter().sum::<u32>() as f32, s);
        self.order.out.retain(|x| x.1 > quarter);
        for (person, sentence) in std::mem::take(&mut self.order.sentences) {
            match sentence {
                Sentence::Killed => self.order.out.push((person, i32::MAX)),
                Sentence::Banished => self.order.out.push((person, quarter + 4 * s.banished_for)),
                Sentence::Flogged | Sentence::LetGo => (),
            }
        }
        let mut robbers = std::mem::take(&mut self.order.robbers);
        robbers.sort_unstable();

        let keeps = 1.0 - conditions.levy.min(0.9);
        let plain = Conditions { payments: Vec::new(), ..conditions.clone() };
        let mut prospects = None;
        for (at, p) in place.people.iter().enumerate() {
            let had_enough = had_enough(p);
            let robs = !robbers.is_empty() && robbers.binary_search(&p.id).is_ok();
            if had_enough <= s.had_enough && !robs {
                continue;
            }
            let able = (16..50).contains(&p.years(quarter)) && p.health >= 1 << 15;
            let free = p.office == NO_OFFICE && p.busy == NOTHING;
            if !(able && free) || self.order.out.iter().any(|x| x.0 == p.id) {
                continue;
            }
            let prospects = prospects.get_or_insert_with(|| country.prospects(number));
            let offers = |pay: f32| {
                let mut then = plain.clone();
                then.pay[p.trade as usize] = pay / keeps;
                prospects.under(&then, at..at + 1)[0]
            };
            let earns = plain.pay[p.trade as usize] * keeps;
            let (now, x) = (offers(earns), Tempted::by(p, had_enough, s));
            let stealing = offers(earns + offer.stealing) - now;
            let stealing = stealing - s.small_step * x.conscience - offer.thief.fear() * x.fears;
            // Who lives by it already needs no push, and minds it less. (Who
            // would be helped by stealing has less need of robbery.)
            let (minds, push) = if robs { (0.5, 0.0) } else { (1.0, 1.5 * x.threshold) };
            let robbing = offers(offer.robbing) - now - minds * x.conscience - offer.robber.fear() * x.fears;
            if robbing > push + stealing.max(0.0) {
                if draw(luck, p.id, Draw::CaughtAtHome) < at_home {
                    self.punish(p.id, Crime::Robbery, self.order.hard, draw(luck, p.id, Draw::Sentence));
                } else {
                    self.order.robbers.push(p.id);
                }
            } else if stealing > s.small_step * x.threshold {
                self.is_stolen_from(place, number as u32, p, &offer, luck);
            }
        }
    }

    /// Somebody takes what they need from a neighbour, and is caught or not.
    fn is_stolen_from(&mut self, place: &Place, number: u32, thief: &Person, offer: &Temptation, luck: &Luck) {
        let who = (draw(luck, thief.id, Draw::FromWhom) * place.people.len() as f32) as usize;
        let from = &place.people[who.min(place.people.len() - 1)];
        let coins = (offer.stealing as i64).min(place.homes[from.home as usize].coins / 2);
        let taken = For::Taken { place: number, by: thief.id };
        if from.home == thief.home || !self.dues.take(from.id, coins, taken) {
            return;
        }
        self.order.tally.thefts += 1;
        if draw(luck, thief.id, Draw::CaughtStealing) < offer.thief.chance {
            let pays = (coins as f32 * offer.thief.punished.pays) as i64;
            self.dues.take(thief.id, pays, For::Fine);
            self.punish(thief.id, Crime::Stealing, self.order.hard, draw(luck, thief.id, Draw::Sentence));
        }
    }
}
