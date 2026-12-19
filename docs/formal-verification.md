# Formal verification

The gates compare this server with the engine on inputs somebody thought
of. A proof covers EVERY input within a stated bound, and when it fails it
hands back the input that breaks it. The two do different work: a proof
says the code keeps a property, a gate says the property is the engine's.

The proofs are run by [Kani](https://model-checking.github.io/kani/), a
bounded model checker for Rust. They sit beside the code they are about, in
a `#[cfg(kani)] mod proofs`, so an ordinary build never sees them.

```sh
cargo install --locked kani-verifier@0.68.0 && cargo kani setup   # once
qa/verify.sh                   # all of them
qa/verify.sh read_node         # those whose name contains this
```

`.github/workflows/verify.yml` runs them when one of these crates changes,
and weekly.

## What is proved

| crate | proof | for |
|---|---|---|
| lck | the compatibility matrix is symmetric | every pair of modes |
| lck | the highest granted mode answers for all that are granted (what `LockBlock::state` rests on) | every compatible pair and every request; larger sets by induction |
| lck | two protected or exclusive writers are never granted together | every pair |
| ods `data` | a new record overwrites nothing: it lies between the directory and every record there, in a slot that is empty or new | every 48-byte page, damaged or not, every record length |
| ods `data` | no directory entry and none of the three record headers is read past the page | every page of up to 60 bytes, every slot |
| ods `pointer`, `pip`, `tip`, `btr` | the pointer page, inventory page, transaction page, index root and index page header are read inside the page, whatever count they claim | every page of up to 32 to 76 bytes, every index |
| ods `tip` | ending a transaction sets its state and leaves the three beside it alone | every byte, slot and state |
| ods `tip` | a page holds a state for exactly `transactions_per_page` transactions | a 32-byte page, every index |
| ods `btr` | an index node header is read back as written | all 2^41 record numbers, all page numbers, every prefix and length below 2^14 |
| ods `btr` | an END_LEVEL node is one byte | every argument |
| ods `btr` | a jump node header is read back as written, in the size reserved for it | every prefix and length below 2^14, every offset |
| ods `btr` | `read_node` and `read_jump_node` never panic, loop or run off the page | every page of up to 16 (8) bytes, every offset |
| ods `btw` | the keys of doubles, dates, times and timestamps sort as their values do; equal values share a key | every pair |
| ods `btw` | a descending index holds the same keys the other way round, NULL after all of them | every pair of keys of up to four bytes |
| ods `sqz` | a repeat run is read back with its length, whichever form it takes | every length from 3 to 2^32-1 |
| ods `sqz` | `unpack_into` never panics or overruns, and agrees with `unpacked_length` | every stream of up to 6 bytes |
| ods `sqz` | what `truncate` keeps fits the room given | every pair of runs |
| ods `delta` | a difference file never makes the reader panic or loop, and no entry names an allocation page | every file of up to six 8-byte or five 16-byte pages |

One claim is settled by enumeration instead, in an ordinary unit test,
because the solver does not get through the list it builds
(`every_short_record_packs_and_unpacks`): what is packed unpacks to itself,
for every record of up to 16 bytes. The compressor asks only whether
neighbouring bytes are equal, so records of two byte values stand for all.

Nor can the solver divide doubles, which the key of a BIGINT or NUMERIC does. Its
order is tested at every limit of the scale table and 300 values either side,
and over 200,000 values of all magnitudes
(`int64_keys_keep_the_order_of_their_values`).

A bound is part of the claim. "Every stream of up to 6 bytes" says nothing
about the seventh; it is chosen so that each form of the encoding fits.

## Writing one

- State the bound in the comment, and choose it so that every form of the
  encoding fits inside it.
- Prove the arithmetic apart from the allocation. A `Vec` or a `String` that
  grows by a symbolic length is what exhausts the solver: the difference file
  took over a minute and ended undecided while its entries went into a `Vec`,
  and takes three seconds through a callback.
- Kani prints `VERIFICATION:- FAILED` with `0 of N failed` when the solver gave
  up. That is no counterexample, and no proof either.
- Break the code once and see the proof fail, as with any gate.

## What is not proved

- That the property is the ENGINE'S. That is the differential gates' work.
- Anything between threads: Kani checks sequential code.
- The C++ side of the hybrid build, the operating system, the disk.

## What comes next

Kept in [TODO.md](../TODO.md), "Formal verification".
