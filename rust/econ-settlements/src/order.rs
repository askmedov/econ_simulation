//! Keeping order: how many guards a place hires, how hard it punishes, and what
//! comes of both.
//!
//! Nobody here decides who robs. People do, each for themselves, as they decide
//! on everything else (`econ_agents`). A place only makes it pay more or less,
//! and more or less dangerous. It is told who robbed, and sees to what follows:
//! whose homes they took from, and who was caught.
//!
//! Nothing tells a ruler to be harsh. Each on the council asks for what is best
//! for them and those behind them. Who speaks for many is careful with the
//! gallows, for it could be one of theirs who ends there. Who speaks for nobody
//! but themselves has no such worry, much to lose when people rise, and guards
//! enough to dare it.

use crate::chronicle::What;
use crate::council::Seat;
use crate::payments::For;
use crate::settings::{Policing, Settings};
use crate::settlement::Settlement;
use econ_agents::luck::{Ask, Luck};
use econ_agents::{Answer, Conditions, Place};

/// What a draw is for. (The council's are numbered below these.)
#[derive(Clone, Copy)]
enum Draw {
    Caught = 64,
    Hanged,
    /// Whose home they take from: two draws.
    Home,
}

fn draw(luck: &Luck, id: u32, what: Draw, which: u32) -> f32 {
    luck.draw(id, Ask::Founding, what as u32 + which)
}

/// What is done to robbers who are caught: the share of them that is hanged, and
/// how many times what a robbery brings the others pay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Punishment {
    pub hanged: f32,
    pub pays: f32,
}

impl Punishment {
    /// Where punishment is this `hard`, from 0 to 1. A mild place has them pay
    /// and lets them go, a hard one hangs them.
    pub fn of(hard: f32) -> Punishment {
        Punishment { hanged: ((hard - 0.2) / 0.8).clamp(0.0, 1.0), pays: 1.0 + 2.0 * hard }
    }

    /// How bad that is, against certain death. (To be shamed before everybody
    /// counts for something too.)
    pub fn pain(&self) -> f32 {
        self.hanged + (1.0 - self.hanged) * (0.1 + 0.05 * self.pays)
    }
}

/// What has been done in a place since the start, and to whom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    /// How often one of its people robbed others for a quarter, was caught at
    /// it, and was hanged.
    pub robberies: u32,
    pub caught: u32,
    pub hanged: u32,
    /// Farthings that were taken, and that those who were caught paid.
    pub taken: i64,
    pub fined: i64,
}

/// How order is kept in a place, and what there is to keep it from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    /// How hard punishment is, from 0 to 1.
    pub hard: f32,
    /// The share of all pay that robbers took lately in a quarter, and the
    /// chance of being killed by one.
    pub lost: f32,
    pub danger: f32,
    /// That chance this coming quarter.
    pub coming: f32,
    /// Who of its people robbed others last quarter, by their number in the
    /// country, and who is to hang for it.
    pub robbers: Vec<u32>,
    pub to_hang: Vec<u32>,
    /// What a robber can take in a quarter, in farthings, from homes as they are.
    pub to_be_had: f32,
    pub tally: Tally,
    /// How it stood a year ago.
    a_year_ago: Tally,
}

impl Settlement {
    /// The chance that somebody who robs here is caught in a quarter, when its
    /// people bear this much of a grievance. In a small place all know each
    /// other, and tell, unless they resent those they would tell it to. Guards
    /// need nobody to tell them.
    pub fn catches(&self, grievance: f32, grown: f32, s: &Policing) -> f32 {
        let known = s.known / (1.0 + self.people as f32 / s.known_to);
        let tell = (1.0 - s.keep_quiet * grievance).max(0.1);
        let guards = self.council.guards as f32 / grown.max(1.0);
        let guards_catch = s.guards_catch * (1.0 - (-guards / s.guards_from).exp());
        1.0 - (1.0 - known * tell) * (1.0 - guards_catch)
    }

    /// What its people can expect of robbing others for a quarter: the farthings
    /// it brings, and the risk, as `Conditions` has them.
    pub fn robbing(&self, place: &Place, s: &Policing) -> (u32, f32) {
        if !s.crime || self.lived_in < 2 {
            return (0, 0.0);
        }
        let caught = self.catches(place.usual.grievance, place.workers.iter().sum::<u32>() as f32, s);
        // (Who is caught has nothing of it.)
        (((1.0 - caught) * self.order.to_be_had) as u32, caught * Punishment::of(self.order.hard).pain())
    }

    /// These of its people robbed others this quarter, by the agents' `answer`:
    /// some are caught, and the others take what they can.
    pub(crate) fn keep_order(
        &mut self,
        place: &Place,
        conditions: &Conditions,
        answer: &Answer,
        quarter: i32,
        luck: &Luck,
        s: &Policing,
    ) {
        self.order.to_hang.clear();
        if !s.crime {
            return;
        }
        self.order.to_be_had = s.takes * place.coins() as f32 / self.lived_in.max(1) as f32;
        self.order.robbers.clone_from(&answer.robbers);
        if !answer.robbers.is_empty() && !place.people.is_empty() {
            self.order.robbers.sort_unstable();
            let grown = place.workers.iter().sum::<u32>() as f32;
            let punished = Punishment::of(self.order.hard);
            let chance = self.catches(place.usual.grievance, grown, s);
            let (mut robbed, mut free) = (Vec::new(), 0);
            for id in self.order.robbers.clone() {
                self.order.tally.robberies += 1;
                if draw(luck, id, Draw::Caught, 0) >= chance {
                    free += 1;
                    self.is_robbed(place, id, &mut robbed, luck, s);
                    continue;
                }
                self.order.tally.caught += 1;
                if draw(luck, id, Draw::Hanged, 0) < punished.hanged {
                    self.order.tally.hanged += 1;
                    self.order.to_hang.push(id);
                } else {
                    self.dues.take(id, (punished.pays * self.order.to_be_had) as i64, For::Fine);
                }
            }
            self.order.coming = (free as f32 * s.each_kills / place.people.len() as f32).min(0.05);
        }
        if quarter % 4 == 0 {
            let (now, then) = (self.order.tally, std::mem::replace(&mut self.order.a_year_ago, self.order.tally));
            let (robberies, hanged) = (now.robberies - then.robberies, now.hanged - then.hanged);
            // (not every purse that was ever cut)
            if robberies >= 3 && robberies * 100 >= self.people {
                self.tell(quarter, What::Robbed { robberies: robberies as u16, hanged: hanged as u16 });
            }
        }
        debug_assert!(conditions.crime_brings > 0 || answer.robbers.is_empty());
    }

    /// One of its people takes from a home here, rather from one that has much,
    /// if it wasn't robbed this quarter already.
    fn is_robbed(&mut self, place: &Place, robber: u32, robbed: &mut Vec<u16>, luck: &Luck, s: &Policing) {
        let n = place.people.len();
        let one = |which: u32| {
            let who = (draw(luck, robber, Draw::Home, which) * n as f32) as usize;
            let p = &place.people[who.min(n - 1)];
            (place.homes[p.home as usize].coins, p.home, p.id)
        };
        let (coins, home, person) = one(0).max(one(1));
        let coins = (coins as f32 * s.takes) as i64;
        let may = person != robber && !robbed.contains(&home);
        if may && self.dues.take(person, coins, For::Taken { by: robber }) {
            robbed.push(home);
        }
    }

    /// What was taken this quarter, and what was paid for it.
    pub(crate) fn reckon_crime(&mut self, taken: i64, fined: i64, s: &Settings) {
        let order = &mut self.order;
        (order.tally.taken, order.tally.fined) = (order.tally.taken + taken, order.tally.fined + fined);
        let lately = |was: f32, now: f32| was + (now - was) * s.remembers;
        order.lost = lately(order.lost, taken as f32 / self.purse.paid.max(1.0));
        order.danger = lately(order.danger, std::mem::take(&mut order.coming));
    }

    /// What robbers cost somebody who sits, as if it were a levy: what is taken,
    /// and the danger to their life.
    fn suffers(&self, x: &Seat) -> f32 {
        self.order.lost + self.order.danger * self.council.danger_worth(x)
    }

    /// The share of the grown that somebody who sits would have as guards
    /// against robbers. Each guard more helps a little less than the one before;
    /// they want as many as are worth what they cost.
    pub(crate) fn guards_worth_having(&self, x: &Seat, grown: f32, s: &Settings) -> f32 {
        let (g, p) = (&s.governing, &s.policing);
        let now = self.council.guards as f32 / grown.max(1.0);
        let with_none = self.suffers(x) * (1.0 + now / p.guards_halve);
        let cost = g.guard_costs * self.purse.wage * grown / self.purse.paid.max(1.0);
        let best = p.guards_halve * ((with_none / (cost * p.guards_halve).max(1e-9)).sqrt() - 1.0);
        best.clamp(0.0, p.guards_most)
    }

    /// How hard each who sits would have punishment, from 0 to 1, where a hard
    /// hand is dreaded this much for what it does to people.
    pub(crate) fn hardness_wanted(&self, x: &Seat, grumbles: f32, dreads: f32, p: &Policing) -> f32 {
        let own = x.own();
        let saves = self.suffers(x) * p.hard_helps;
        let holds_on = own * grumbles * p.holds_on;
        let one_of_ours = p.one_of_ours * (1.0 - own + 0.5 * x.attachment());
        let good = saves + holds_on - one_of_ours;
        // (what they dread grows by the square, so somewhere it is best)
        (good / (2.0 * p.dread * dreads * x.caution()).max(1e-6)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_harder_the_hand_the_worse_it_is_to_be_caught() {
        let all: Vec<Punishment> = (0..=10).map(|k| Punishment::of(k as f32 / 10.0)).collect();
        assert!(all.windows(2).all(|two| two[1].pain() >= two[0].pain()));
        assert!(all.iter().all(|x| (0.0..=1.0).contains(&x.pain())));
        assert!(all[0].hanged == 0.0 && all[10].hanged == 1.0, "nobody is hanged where the hand is mild");
    }

    #[test]
    fn guards_catch_robbers_where_neighbours_do_not_tell() {
        let s = Policing::default();
        let caught = |people: u32, guards: u32, grievance: f32| {
            let mut x = Settlement { people, ..Settlement::default() };
            x.council.guards = guards;
            x.catches(grievance, people as f32 * 0.6, &s)
        };
        assert!(caught(100, 0, 0.0) > 2.0 * caught(2_000, 0, 0.0), "all know each other in a small place");
        assert!(caught(500, 0, 0.0) > 1.5 * caught(500, 0, 0.15), "those who resent their rulers don't tell them");
        assert!(caught(500, 12, 0.15) > caught(500, 0, 0.0), "but enough guards make up for it");
    }
}
