# Chapter 15, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch15_answers.rs`
checks every answer here, and `python3 ch15-hospitals/byhand.py --answers`
prints the by-hand ones (its §15.10 lines).

## 1. The count, from the two totals (and the average, as a model)

For the diabetes task Dr Seema opened 3587489620358752541 (the Leader's) and
14859254449055832021 (the Helper's). Added: 18446744069414584562. That is
more than p = 18446744069414584321, so take p away once:
18446744069414584562 - 18446744069414584321 = 241. Neither number alone
says anything: each is a random-looking hour on Field64, and only their
sum on the clock means something; with other random coins (the run
without `--seed`) both numbers change and the sum does not.

The same for the sugar task, which the chapter works. Dr Seema opened two
numbers on Field64:

    the Leader's   15552936609616248885
    the Helper's    2893807459798485150

Added: 18446744069414734035. That is more than p = 18446744069414584321,
so take p away once: 18446744069414734035 - 18446744069414584321 =
149714. The batch held 1272 reports, so the average is 149714 / 1272 =
117.70..., 117.7 mg/dL.

## 2. Why a batch of two can leak

Suppose the minimum were 2, and a quiet ward sends two reports on a day:
Lalit's own reading and one patient's. The batch's average is 150 mg/dL,
so the two add up to 2 × 150 = 300. Lalit knows his own, 110, so the
patient's is 300 - 110 = 190. Anyone who knows one of the two numbers
learns the other: chapter 1's two friends again. With a count, the same:
two reports, one yes, and Lalit's was a no, so the patient's was the yes.

## 3. Age bands, in Rust

`bands.rs`: band 0 for 18 to 39, 1 for 40 to 59, 2 for 60 to 74, 3 for
75 and over, and the Prio3 is a histogram of 4 boxes
(`Kind::Histogram { length: 4, chunk: 2 }`): each patient's report is one
box out of four, and its proof shows exactly one box holds a 1. The
answer is [385, 344, 265, 278], which adds up to 1272.

## 4. One company runs both servers

Then one company holds both shares of every report, and adding them gives
each patient's measurement: the Leader's piece plus the Helper's is the
reading, as in every chapter since the first. Nothing in the maths stops
it; DAP's privacy rests on the two servers belonging to people who will
not put their pieces together (the draft's section 8: privacy holds only
while at least one of the two servers follows the protocol). The draft
also warns
about a quieter way to end up there (8.7): both servers keeping their
shares with the same cloud provider. Better: two organisations with
different interests (in Firefox's case, Mozilla and ISRG's Divvi Up), on
different infrastructure, each with its own keys.
