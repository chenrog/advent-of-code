# Initial Thoughts

- Hashmap to represent?
- Corners will only have 2, sides will only have 3, center pieces will have 4
- We don't know which corners are opposite so start with an arbitrary one and build out?
- We should store in both slots in hashmap? ie. in `1` and `2` if they're connected
- Since it's a square, we can get height and width based on number of keys (sqrt) -- then grab center? and since we have a center it MUST be odd such as 3x3 instead of 2x2
- Search algo from a random corner without building out the actual grid

# Search Algo Thoughts

Example Grid:

```
4--9--2
|  |  |
1--6--5
|  |  |
3--8--7
```

- corner will only have 2 connections (let's start with `4`)
- we grab both (`1`, `9`) and they will only have 2 shared neighbors: the corner and a new one
  - so we'll always have a "new one" to grab
- we can walk towards the center by only visiting new nodes?

5 x 5 grid for thinking through number of steps:

```
01 02 03 04 05
06 07 08 09 10
11 12 13 14 15
16 17 18 19 20
21 22 23 24 25
```

isn't it always `n` steps to get to center with this algo, where `n` is `n x n` to rep the square?
