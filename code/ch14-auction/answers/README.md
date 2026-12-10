# Chapter 14, your turn: answers

Try each exercise before you read its answer. `huddle/tests/ch14_answers.rs`
checks every answer here, and `python3 ch14-auction/byhand.py --answers`
prints the by-hand ones (its §14.11 lines).

## 1. Three bidders, four levels

    level            1   2   3   4
    X buys           5   4   2   1
    Y sells          1   2   4   5
    Z buys           2   1   0   0
    Z sells          0   0   1   2
    demand           7   5   2   1
    supply           1   2   5   7

Demand is at least supply at levels 1 and 2 (5 >= 2) and not at level 3
(2 < 5), so the auction clears at level 2. There X buys 4, Z buys 1 and Y
sells 2: demand 5 against supply 2. They do not meet exactly; the 2008
system had rules, agreed in advance, for sharing out the difference, and
this book leaves them out.

The search over 4 levels: yes below level 1, no above level 4; the middle
of 0 and 5 is 2.5, so level 2: yes. The middle of 2 and 5 is 3.5, so
level 3: no. Yes at 2 and no at 3 sit side by side: stop. Two comparisons.

## 2. What the search reveals

16 levels, clearing at level 11. The questions, in order:

    level 8   yes   (middle of 0 and 17)
    level 12  no    (middle of 8 and 17)
    level 10  yes   (middle of 8 and 12)
    level 11  yes   (middle of 10 and 12)

Four opened bits. Someone told only "it clears at level 11" could have
written all four down: every level up to 11 is a yes and every level after
is a no, because demand falls and supply grows. So the bits tell nobody
anything the answer does not. That is the argument the 2008 paper makes
for opening them.

## 3. Lalit's guess

See `lalit.rs`. Any rule gives the same guess for both books, because
Chitra's points are the same numbers in both: for every amount, the line
through it and her point exists. Book 1 clears at level 3 and book 2 at
level 5, so one guess is wrong for at least one of them. To place his
offer at the clearing price Lalit would need a second server's points, and
then he would have every bid.

## 4. Why not open demand and supply at every price?

The servers would then know the whole market: how much would be bought
and sold at all 4,000 prices, not only at the one that clears. That is
exactly what the 2008 paper says a monopolist such as Danisco could use,
for example in setting the terms of the next contracts. And each step in
the curves is some bidder changing her mind: with few bidders, or one big
one, a step gives a farm's limit price and amount away. The search opens
12 bits that the answer already implies, and nothing else.
