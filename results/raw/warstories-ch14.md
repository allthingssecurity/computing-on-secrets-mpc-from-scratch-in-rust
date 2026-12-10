# Chapter 14: what went wrong while writing it

## A product that read past its triples

The first network run of the full auction panicked with an index out of bounds inside `products`. The
comparison passes `products` the tail of the dealt triples (`&m.triples[i - 1..]`), which holds more triples
than there are pairs to multiply; the loop zipped the pairs with the triples for d and e but then walked every
triple in the tail when it combined them, and the opened d's and e's ran out first. The fix is to take only
as many triples as pairs (`ts[..pairs.len()]`). The unit tests had not caught it because they passed exactly
one triple per call; the bug showed only once a comparison passed the tail. A stale release binary then gave
the same panic once more after the fix, until it was rebuilt.

## "A and B and C"

The servers' last line first read "finished with A and B and C", from joining the names with " and ". It now
lists them as "A, B and C", and "A and B" after a server dies.
