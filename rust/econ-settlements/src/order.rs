//! Keeping order: who is caught, what is done to them, and how many guards and
//! how hard a hand those who have a say want.
//!
//! Nothing tells a ruler to be harsh. Each on the council asks for what is best
//! for them and those behind them. Who speaks for many is careful with the
//! gallows, for it could be one of theirs who ends there. Who speaks for nobody
//! but themselves has no such worry, much to lose when people rise, and guards
//! enough to dare it.

use crate::council::Seat;
use crate::raids::Said;
use crate::settings::{Policing, Settings};
use crate::settlement::Settlement;
use econ_agents::{Answer, Payment, Place};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crime {
    Stealing,
    Robbery,
}

/// What is done to those who are caught at a crime: the shares of them that are
/// killed, banished and flogged, and how many times what they took they pay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Punishment {
    pub killed: f32,
    pub banished: f32,
    pub flogged: f32,
    pub pays: f32,
}

impl Punishment {
    /// Where punishment is this `hard`, from 0 to 1. No place keeps a robber it
    /// knows of: a mild one sends them away, a hard one hangs them.
    pub fn of(crime: Crime, hard: f32) -> Punishment {
        let above = |from: f32| ((hard - from) / (1.0 - from)).clamp(0.0, 1.0);
        match crime {
            Crime::Robbery => Punishment { killed: above(0.2), banished: 1.0 - above(0.2), flogged: 0.0, pays: 0.0 },
            Crime::Stealing => {
                let killed = 0.5 * above(0.7);
                Punishment { killed, banished: 0.0, flogged: (1.0 - killed) * above(0.1), pays: 1.0 + 2.0 * hard }
            }
        }
    }

    /// What somebody has to expect who may be caught at one place or another,
    /// with these chances.
    fn either(this: (f32, Punishment), that: (f32, Punishment)) -> Risk {
        let chance = this.0 + that.0;
        let share = if chance > 0.0 { this.0 / chance } else { 0.5 };
        let mixed = |of: fn(&Punishment) -> f32| of(&this.1) * share + of(&that.1) * (1.0 - share);
        let punished = Punishment {
            killed: mixed(|x| x.killed),
            banished: mixed(|x| x.banished),
            flogged: mixed(|x| x.flogged),
            pays: mixed(|x| x.pays),
        };
        Risk { chance: chance.min(1.0), punished }
    }

    /// How bad that is, against certain death.
    pub fn pain(&self) -> f32 {
        (self.killed + 0.4 * self.banished + 0.2 * self.flogged + 0.05 * self.pays).min(1.0)
    }
}

/// The chance of being caught in a quarter, and what is done then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Risk {
    pub chance: f32,
    pub punished: Punishment,
}

impl Risk {
    /// How much there is to fear, against certain death.
    pub fn fear(&self) -> f32 {
        self.chance * self.punished.pain()
    }
}

/// What its people know of crime in a place: all that is to be handed in to the
/// agents, once they decide on it themselves (step 10 of their design).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temptation {
    /// Farthings that one theft brings, and living by robbery in a quarter.
    pub stealing: f32,
    pub robbing: f32,
    pub thief: Risk,
    pub robber: Risk,
    /// The share of what a home holds that it may expect to lose in a quarter.
    pub thieves_take: f32,
}

/// What is done to somebody who was caught.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sentence {
    Killed,
    Banished,
    Flogged,
    /// They pay, and go home.
    LetGo,
}

/// What a payment is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum For {
    /// It is taken from a home by somebody of this place and number.
    Taken { place: u32, by: u32 },
    /// What they get of it, the quarter after.
    Loot,
    /// What a thief pays to the purse.
    Fine,
}

/// What has been done in a place since the start, and to whom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub thefts: u32,
    /// Raids on it, and those its guards drove off.
    pub raids: u32,
    pub driven_off: u32,
    /// Farthings that thieves and robbers took, and that thieves paid.
    pub taken: i64,
    pub fined: i64,
    /// Of its people: thieves and robbers caught, and what was done to them.
    pub thieves: u32,
    pub robbers: u32,
    pub hanged: u32,
    pub banished: u32,
    pub flogged: u32,
    pub let_go: u32,
}

/// How order is kept in a place, and what there is to keep it from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Order {
    /// How hard punishment is, from 0 to 1.
    pub hard: f32,
    /// The share of all pay that thieves and robbers took lately in a quarter,
    /// and the chance of being killed by robbers.
    pub lost: f32,
    pub danger: f32,
    /// That chance this coming quarter.
    pub raided: f32,
    /// Who of its people lives by robbery, by their number in the country.
    pub robbers: Vec<u32>,
    /// What is paid to homes and taken from them in the coming quarter.
    pub due: Vec<(Payment, For)>,
    /// What was taken here last quarter: by whom, from which place, and how much.
    pub(crate) takings: Vec<(u32, u32, i64)>,
    /// What is to be done to whom of its people, for what they were caught at
    /// here or elsewhere last quarter.
    pub sentences: Vec<(u32, Sentence)>,
    /// Who can't turn to crime, and until which quarter.
    pub(crate) out: Vec<(u32, i32)>,
    pub tally: Tally,
}

impl Order {
    /// In the coming quarter these coins are taken from somebody's home. (Only
    /// once from anybody, so that one can tell which of it couldn't be made.)
    pub(crate) fn take(&mut self, person: u32, coins: i64, what_for: For) -> bool {
        let may = coins > 0 && !self.due.iter().any(|(x, _)| x.person == person && x.coins < 0);
        if may {
            self.due.push((Payment { person, coins: -coins, lasting: false }, what_for));
        }
        may
    }
}

impl Settlement {
    /// The chance that a thief here is caught in a quarter, when its people bear
    /// this much of a grievance. In a small place all know each other, and tell,
    /// unless they resent those they would tell it to. Guards need nobody to
    /// tell them.
    pub fn catches_thieves(&self, grievance: f32, grown: f32, s: &Policing) -> f32 {
        let known = s.known / (1.0 + self.people as f32 / s.known_to);
        let tell = (1.0 - s.keep_quiet * grievance).max(0.1);
        1.0 - (1.0 - known * tell) * (1.0 - self.guards_catch(grown, s))
    }

    /// The chance that its guards catch somebody who lives here and robs
    /// elsewhere. (Neighbours let that be, as long as it isn't them.)
    pub fn guards_catch(&self, grown: f32, s: &Policing) -> f32 {
        s.guards_catch * (1.0 - (-(self.council.guards as f32) / (grown.max(1.0) * s.guards_from)).exp())
    }

    /// What crime offers its people this quarter, and what they have to fear,
    /// where food costs so much and this is `said` of robbery around.
    pub fn temptation(&self, place: &Place, food_price: u32, said: Said, s: &Policing) -> Temptation {
        let grown = place.workers.iter().sum::<u32>() as f32;
        let is = |crime, hard| Punishment::of(crime, hard);
        // (Elsewhere they hang a robber as likely as not.)
        let at_home = (self.guards_catch(grown, s), is(Crime::Robbery, self.order.hard));
        let elsewhere = (said.caught, is(Crime::Robbery, 0.5));
        let thief_caught = self.catches_thieves(place.usual.grievance, grown, s);
        let lost = self.order.lost * self.purse.paid;
        Temptation {
            stealing: s.steals * food_price as f32,
            robbing: said.brings,
            thief: Risk { chance: thief_caught, punished: is(Crime::Stealing, self.order.hard) },
            robber: Punishment::either(at_home, elsewhere),
            thieves_take: if lost >= 1.0 { (lost / place.coins().max(1) as f32).min(1.0) } else { 0.0 },
        }
    }

    /// The quarter's payments have been made: what was taken is on its way to
    /// those who took it, and fines are in the purse.
    pub(crate) fn settle_payments(&mut self, answer: &Answer, s: &Settings) {
        let (mut taken, mut fined) = (0, 0);
        if !self.order.due.is_empty() {
            // (those that couldn't be made in full come back in the same order)
            let mut unpaid = answer.unpaid.iter().peekable();
            for (payment, what_for) in std::mem::take(&mut self.order.due) {
                let left = unpaid.next_if(|x| x.person == payment.person && x.coins.signum() == payment.coins.signum());
                let made = payment.coins - left.map_or(0, |x| x.coins);
                match what_for {
                    For::Taken { place, by } if made < 0 => {
                        self.order.takings.push((place, by, -made));
                        taken -= made;
                    }
                    For::Fine => fined -= made,
                    _ => (),
                }
            }
            self.purse.raise(fined);
        }
        let order = &mut self.order;
        (order.tally.taken, order.tally.fined) = (order.tally.taken + taken, order.tally.fined + fined);
        let lately = |was: f32, now: f32| was + (now - was) * s.remembers;
        order.lost = lately(order.lost, taken as f32 / self.purse.paid.max(1.0));
        order.danger = lately(order.danger, std::mem::take(&mut order.raided));
    }

    /// One of its people was caught, here or elsewhere, where punishment is this
    /// `hard`: what is done to them, by a draw from 0 to 1.
    pub(crate) fn punish(&mut self, person: u32, crime: Crime, hard: f32, draw: f32) {
        let (is, tally) = (Punishment::of(crime, hard), &mut self.order.tally);
        let (killed, banished) = (is.killed, is.killed + is.banished);
        let (sentence, count) = match draw {
            x if x < killed => (Sentence::Killed, &mut tally.hanged),
            x if x < banished => (Sentence::Banished, &mut tally.banished),
            x if x < banished + is.flogged => (Sentence::Flogged, &mut tally.flogged),
            _ => (Sentence::LetGo, &mut tally.let_go),
        };
        *count += 1;
        *(if crime == Crime::Robbery { &mut tally.robbers } else { &mut tally.thieves }) += 1;
        self.order.sentences.push((person, sentence));
    }

    /// What thieves and robbers cost somebody who sits, as if it were a levy:
    /// what is taken, and the danger to their life.
    fn suffers(&self, x: &Seat) -> f32 {
        self.order.lost + self.order.danger * self.council.danger_worth(x)
    }

    /// How many guards they agree on, and how many of them against robbers and
    /// thieves. Each guard more helps a little less than the one before; each
    /// on the council wants as many as are worth what they cost. (A ruler keeps
    /// some in any case.)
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
        for crime in [Crime::Stealing, Crime::Robbery] {
            let all: Vec<Punishment> = (0..=10).map(|k| Punishment::of(crime, k as f32 / 10.0)).collect();
            assert!(all.windows(2).all(|two| two[1].pain() >= two[0].pain()));
            assert!(all.iter().all(|x| x.killed + x.banished + x.flogged <= 1.0 && x.pain() <= 1.0));
            assert_eq!(all[0].killed, 0.0, "nobody is hanged where the hand is mild");
        }
        assert_eq!(Punishment::of(Crime::Robbery, 1.0).killed, 1.0);
        let pain = |crime| Punishment::of(crime, 0.5).pain();
        assert!(pain(Crime::Robbery) > pain(Crime::Stealing));
    }

    #[test]
    fn guards_catch_thieves_where_neighbours_do_not_tell() {
        let s = Policing::default();
        let place = |people: u32, guards: u32| {
            let mut x = Settlement { people, ..Settlement::default() };
            x.council.guards = guards;
            x
        };
        let caught = |people: u32, guards: u32, grievance: f32| {
            place(people, guards).catches_thieves(grievance, people as f32 * 0.6, &s)
        };
        assert!(caught(100, 0, 0.0) > 2.0 * caught(2_000, 0, 0.0), "all know each other in a small place");
        assert!(caught(500, 0, 0.0) > 1.5 * caught(500, 0, 0.15), "those who resent their rulers don't tell them");
        assert!(caught(500, 12, 0.15) > caught(500, 0, 0.0), "but enough guards make up for it");
        assert_eq!(place(500, 0).guards_catch(300.0, &s), 0.0);
    }
}
