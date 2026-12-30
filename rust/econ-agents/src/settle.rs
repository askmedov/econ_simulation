//! What people asked for is granted as far as there is room.

use crate::conditions::{Answer, Conditions};
use crate::life::{Moment, Notes};
use crate::luck::Ask;
use crate::person::{FINE, HEALING, TEACHING, TRADES};
use crate::place::Place;
use crate::settings::{Settings, OLDEST};

/// News of what each trade pays this quarter. It isn't believed all at once.
pub(crate) fn hear_of_pay(place: &mut Place, conditions: &Conditions, s: &Settings) {
    for (told, pay) in place.told_pay.iter_mut().zip(conditions.pay) {
        *told += s.hears * (pay - *told);
    }
}

/// A place in a queue: those with the higher `claim` first, and luck among
/// equals.
fn turn(claim: u16, id: u32, moment: &Moment) -> u64 {
    let luck = (moment.luck.draw(id, Ask::Turn, 0) * (1 << 24) as f32) as u64;
    ((u16::MAX - claim) as u64) << 24 | luck
}

/// The healer sees the most ill first, for as long as there is time and they
/// can pay.
pub(crate) fn healer(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    let queue = &mut notes.queue;
    queue.clear();
    queue.extend(notes.asking_healer.iter().map(|&number| {
        let p = &place.people[number as usize];
        (turn(u16::MAX - p.health, p.id, moment), number)
    }));
    queue.sort_unstable();
    answer.asked_healer = queue.len() as u32;
    let fee = conditions.healer_fee as i64;
    for &(_, number) in queue.iter() {
        if answer.saw_healer == conditions.healer_room {
            break;
        }
        let p = &mut place.people[number as usize];
        let home = &mut place.homes[p.home as usize];
        // (somebody else at home may have gone first)
        if home.coins < fee {
            continue;
        }
        home.coins -= fee;
        answer.fees += fee;
        answer.saw_healer += 1;
        let years = (p.years(moment.quarter).max(0) as usize).min(OLDEST);
        let health = p.health as f32 / FINE;
        let mended = health + moment.settings.healer_mends * (moment.tables.sound_health[years] - health).max(0.0);
        p.health = (mended * FINE + 0.5) as u16;
    }
}

/// Openings go to those they suit: in healing and teaching the most taught,
/// and otherwise to whoever luck puts first. The rest stay as they are, and
/// may ask again.
pub(crate) fn trades(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    for t in 0..TRADES {
        if conditions.openings[t] == 0 {
            continue;
        }
        let learned = t == HEALING || t == TEACHING;
        let queue = &mut notes.queue;
        queue.clear();
        for &number in &notes.asking_trade {
            let p = &place.people[number as usize];
            if p.mind as usize == t + 1 {
                queue.push((turn(if learned { p.schooling as u16 } else { 0 }, p.id, moment), number));
            }
        }
        queue.sort_unstable();
        answer.wanted_in[t] = queue.len() as u32;
        for &(_, number) in queue.iter().take(conditions.openings[t] as usize) {
            let p = &mut place.people[number as usize];
            place.workers[p.trade as usize] -= 1;
            place.workers[t] += 1;
            p.trade = t as u8;
            // (from next quarter on, as a beginner)
            p.since = (moment.quarter + 1) as i16;
            (p.mind, p.urge) = (0, 0);
            answer.got_in[t] += 1;
        }
        // (they no longer ask for anything)
        let people = &place.people;
        notes.asking_trade.retain(|&number| people[number as usize].mind != 0);
    }
}
