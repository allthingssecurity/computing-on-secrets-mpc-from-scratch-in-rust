# Chapter 11: what went wrong while writing it

## 216 bytes or 276?

The first version of the test `the_stamped_sum_is_right` (huddle/src/mac_cmd.rs)
expected each friend to send 3 × (13 + 13 + 37 + 29) = 276 bytes, the number
the TCP run prints. With the friends as threads it counted 216. The cause:
chapter 7's in-process mesh (`LocalMesh`) counts message bodies only, while
`TcpMesh` counts what goes on the wire, which adds 5 bytes of length and tag to
every message: 12 messages × 5 = 60, and 216 + 60 = 276. The test now asserts
3 × (8 + 8 + 32 + 24) = 216 and says why; the chapter quotes the TCP number,
276, from results/raw/ch11-average.txt.

## The stamped command was "faster" than chapter 3's

`huddle mac-speed` first compared chapter 3's `pieces` command with the stamped
`mac average`, each timed as a whole command: medians 0.0554 s and 0.0158 s, the
stamped sum apparently three times faster. Nothing in the stamps can make a sum
faster; the two commands start and connect their processes differently. Two
rows were added to separate the effects: chapter 3's recipe run over the new
command's own connections (`--plain`), and both sums inside one process with
the friends as threads, which times the sums alone (75.9 µs and 83.3 µs
medians, overlapping spreads: results/raw/ch11-speed.txt). The chapter says the
whole-command times measure starting processes, not sums.
