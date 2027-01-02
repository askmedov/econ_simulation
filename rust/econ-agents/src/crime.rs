//! Who robs others. Whom they rob, and what becomes of both, is for whoever
//! hands the conditions in.

use crate::conditions::{Answer, Conditions};
use crate::decide::Weighing;
use crate::finding::Named;
use crate::life::{homes_of, Moment, Notes};
use crate::person::{Words, NOTHING, NO_OFFICE};
use crate::place::Place;

/// Notes those who rob others this quarter. Each weighs it like any small step,
/// but only if they have had enough: for the others it is no choice at all,
/// however well it would pay. They keep their work and their home.
pub(crate) fn rob(place: &Place, conditions: &Conditions, moment: &Moment, notes: &Notes, answer: &mut Answer) {
    if conditions.crime_brings == 0 {
        return;
    }
    let s = moment.settings;
    let weighed = notes.weighed.as_ref().expect("the place has been looked at");
    for p in &place.people {
        let enough = p.had_enough();
        if enough < s.robs_above
            || !(s.robs_from.0..=s.robs_from.1).contains(&p.years(moment.quarter))
            || p.busy != NOTHING
            || p.office != NO_OFFICE
        {
            continue;
        }
        let one = std::slice::from_ref(p);
        let words = Words::<f32>::of(one);
        let home = homes_of::<f32>(one, &notes.homes);
        let weighing = Weighing::of(&words, &home, weighed, &place.usual, moment);
        // (To have had enough quiets their conscience, but not their fear.)
        let conscience = s.conscience * (1.0 - enough) * (0.5 + words.attachment()) * (1.0 + words.children());
        let gain = weighing.gain_of_robbing(conditions.crime_brings as f32, conditions.crime_risk) - conscience;
        if gain > weighing.threshold * s.step_robbing {
            answer.robbers.push(p.id);
        }
    }
}

/// Adds those who are killed (`Conditions::killed`) to those who die.
pub(crate) fn kill(place: &Place, killed: &[u32], named: &mut Named, dying: &mut Vec<u32>) {
    if killed.is_empty() {
        return;
    }
    named.fill(killed.iter().map(|&id| (id, 0)));
    let here = place.people.iter().enumerate().filter(|(_, p)| named.noted(p.id).next().is_some());
    dying.extend(here.map(|(number, _)| number as u32));
    dying.sort_unstable();
    dying.dedup();
}
