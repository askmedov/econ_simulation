//! What people asked for is granted as far as there is room.

use crate::conditions::{Answer, Conditions};
use crate::decide::{learns, weigh, Weighing};
use crate::life::{Moment, Notes};
use crate::luck::Ask;
use crate::person::{Person, Words, APPRENTICED, FARMING, FINE, HEALING, NOTHING, STUDYING, TEACHING, TRADES};
use crate::place::Place;
use crate::settings::{Settings, OLDEST};

/// News of what each trade pays this quarter after the levy. It isn't believed
/// all at once.
pub(crate) fn hear_of_pay(place: &mut Place, conditions: &Conditions, s: &Settings) {
    place.pay = conditions.take_home();
    for (told, pay) in place.told_pay.iter_mut().zip(place.pay) {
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
/// then children whose mother or father is in the trade, and otherwise whoever
/// luck puts first. The rest stay as they are, and may ask again.
pub(crate) fn trades(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    let from = moment.settings.grown * 4;
    let mut queue = std::mem::take(&mut notes.queue);
    for t in 0..TRADES {
        if conditions.openings[t] == 0 {
            continue;
        }
        let learned = t == HEALING || t == TEACHING;
        queue.clear();
        for &number in &notes.asking_trade {
            let p = &place.people[number as usize];
            if p.mind as usize == t + 1 {
                let born_to_it = p.trade as usize == t;
                let taught = if learned { p.schooling as u16 * 2 } else { 0 };
                queue.push((turn(taught + born_to_it as u16, p.id, moment), number));
            }
        }
        queue.sort_unstable();
        answer.wanted_in[t] = queue.len() as u32;
        let mut openings = conditions.openings[t];
        for &(_, number) in queue.iter() {
            if openings == 0 {
                break;
            }
            let p = place.people[number as usize];
            if p.age(moment.quarter) < from {
                // (Nobody is paid to teach their own child.)
                let premium = if p.trade as usize == t { 0 } else { conditions.apprentice_fee };
                let agreed = parents_agree(place, number, conditions, moment, notes, |weighing| {
                    weighing.cost_of_a_master(premium as f32)
                });
                if !agreed {
                    answer.parents_refused += 1;
                    continue;
                }
                let home = &mut place.homes[p.home as usize];
                if home.coins < premium as i64 {
                    answer.parents_refused += 1;
                    continue;
                }
                home.coins -= premium as i64;
                answer.premiums += premium as i64;
                answer.apprenticed[t] += 1;
                place.apprentices[t] += 1;
            } else {
                answer.got_in[t] += 1;
                place.workers[p.trade as usize] -= 1;
                place.workers[t] += 1;
            }
            openings -= 1;
            let child = p.age(moment.quarter) < from;
            let p = &mut place.people[number as usize];
            p.trade = t as u8;
            // (from next quarter on, as a beginner)
            p.since = (moment.quarter + 1) as i16;
            p.busy = if child { APPRENTICED } else { NOTHING };
            (p.mind, p.urge) = (0, 0);
        }
        // (they no longer ask for anything)
        let people = &place.people;
        notes.asking_trade.retain(|&number| people[number as usize].mind != 0);
    }
    notes.queue = queue;
}

/// Whether the mother and father of a child agree to something for it, at a
/// cost. They do unless it would leave either of them clearly worse off.
fn parents_agree(
    place: &mut Place,
    number: u32,
    conditions: &Conditions,
    moment: &Moment,
    notes: &Notes,
    cost: impl Fn(&Weighing<f32>) -> f32,
) -> bool {
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    let child = place.people[number as usize];
    let home = weigh(&place.homes[child.home as usize], conditions);
    let weighing =
        |p: &Person| Weighing::of(&Words::<f32>::of(std::slice::from_ref(p)), &home, weighed, &place.usual, moment);
    let cost = cost(&weighing(&child));
    // (a parent in another home doesn't pay, and so isn't asked)
    let at_home = notes.at_home.of(child.home).map(|number| &place.people[number]);
    let objects = at_home.filter(|p| p.id == child.mother || p.id == child.father).any(|p| {
        let weighing = weighing(p);
        weighing.gain_of_paying(cost) < -weighing.threshold * moment.settings.objects
    });
    if objects {
        let urge = &mut place.people[number as usize].urge;
        *urge = (*urge as f32 * moment.settings.urge_carried) as u16;
    }
    !objects
}

/// The school: those who are there pay for the quarter and are taught, for as
/// long as there are seats, and the seats left go to those who ask, as luck
/// has it. (They begin next quarter.)
pub(crate) fn school(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &mut Answer,
) {
    let s = moment.settings;
    for &number in &notes.leaving_school {
        let p = &mut place.people[number as usize];
        // (unless they have just left it for a master)
        if p.busy == STUDYING {
            p.busy = NOTHING;
        }
    }
    let mut queue = std::mem::take(&mut notes.queue);
    let by_luck = |queue: &mut Vec<(u64, u32)>, numbers: &[u32], place: &Place| {
        queue.clear();
        queue.extend(numbers.iter().map(|&number| (turn(0, place.people[number as usize].id, moment), number)));
        queue.sort_unstable();
    };
    let fee = conditions.school_fee as i64;
    let mut seats = conditions.school_room;
    by_luck(&mut queue, &notes.staying_at_school, place);
    for &(_, number) in &queue {
        let p = &mut place.people[number as usize];
        if p.busy != STUDYING {
            continue;
        }
        let home = &mut place.homes[p.home as usize];
        if seats == 0 || home.coins < fee {
            p.busy = NOTHING;
            continue;
        }
        seats -= 1;
        home.coins -= fee;
        answer.school_fees += fee;
        answer.pupils += 1;
        // (kept in whole quarters: who learns less learns now and then)
        let learned = moment.luck.draw(p.id, Ask::Learns, 0) < learns(p.age(moment.quarter) as f32, s);
        p.schooling = p.schooling.saturating_add(learned as u8);
        p.reads |= p.schooling >= s.reads_after;
    }
    by_luck(&mut queue, &notes.asking_school, place);
    answer.wanted_to_study = queue.len() as u32;
    for &(_, number) in &queue {
        if seats == 0 {
            break;
        }
        if place.people[number as usize].age(moment.quarter) < s.grown * 4 {
            let cost = |weighing: &Weighing<f32>| weighing.cost_of_a_course(fee as f32);
            if !parents_agree(place, number, conditions, moment, notes, cost) {
                answer.parents_refused += 1;
                continue;
            }
        }
        seats -= 1;
        answer.began_to_study += 1;
        let p = &mut place.people[number as usize];
        (p.busy, p.mind, p.urge) = (STUDYING, 0, 0);
    }
    notes.queue = queue;
}

/// Children who will be grown as the next quarter begins go on in the trade
/// they were apprenticed in. The others take up their mother's or father's if
/// it still has room, as luck has it. If not they go on the land, where there
/// is always work, and may look for something else from there.
pub(crate) fn come_of_age(
    place: &mut Place,
    conditions: &Conditions,
    moment: &Moment,
    notes: &mut Notes,
    answer: &Answer,
) {
    place.openings_left =
        std::array::from_fn(|t| conditions.openings[t].saturating_sub(answer.got_in[t] + answer.apprenticed[t]));
    let openings = &mut place.openings_left;
    let queue = &mut notes.queue;
    queue.clear();
    queue.extend(notes.coming_of_age.iter().map(|&number| (turn(0, place.people[number as usize].id, moment), number)));
    queue.sort_unstable();
    for &(_, number) in queue.iter() {
        let p = &mut place.people[number as usize];
        if p.busy == APPRENTICED {
            p.busy = NOTHING;
            continue;
        }
        p.since = (moment.quarter + 1) as i16;
        let t = p.trade as usize;
        if t == FARMING {
            continue;
        }
        if openings[t] > 0 && (p.reads || t != TEACHING) {
            openings[t] -= 1;
            // (its place is taken from now on)
            place.apprentices[t] += 1;
        } else {
            p.trade = FARMING as u8;
        }
    }
}
