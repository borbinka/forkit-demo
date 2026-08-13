# demo-ranges

Two functions that exist so an agent has something real to fix. This repository
is forkit's scratch repo: nothing depends on it, and everything in it is
disposable.

## What it promises

Both helpers are **inclusive of both ends**:

| Call | Result |
|---|---|
| `inclusive_range(1, 5)` | `[1, 2, 3, 4, 5]` |
| `inclusive_range(7, 7)` | `[7]` |
| `inclusive_range(3, 2)` | `[]` |
| `range_len(1, 5)` | `5` |
| `range_len(0, 0)` | `1` |

An empty range is only ever the result of `high < low`.

## Running the tests

```
cargo test
```

Three of the four tests fail today. The tests state the contract above and this
README states it in prose; where they and the code disagree, the code is wrong.
