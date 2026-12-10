//! Chapter 8, your turn, exercise 3: the book's answer. "Is Bhuvan's
//! salary above the line?" as a circuit: Ananya's input is the line (90,
//! in thousands of rupees a month), Bhuvan's his salary.

use huddle::bristol::Builder;

/// The wire that is 1 exactly when the salary is above the line:
/// chapter 7's comparator with the two inputs the other way round. One
/// AND per bit, so 64 AND gates and 190 XOR: 254 trays.
pub fn above(
    c: &mut Builder,
    line: &[usize],
    salary: &[usize],
) -> Option<usize> {
    Some(c.greater_than(salary, line))
}
