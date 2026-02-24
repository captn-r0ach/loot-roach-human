I wanted to alleviate some imposter syndrome (or make it worse).
Who wins, man (me) or machine (Claude Code)?

**The challenge:** Build a basic infostealer/file scanner.
Traverse the entire filesystem and seek out sensitive files.

Find the human repo here: #todo
Find the AI repo here: #todo

## The Setup

The AI was told to use Rust (already an expert direction lol) and given the following prompt:

> Build a credential scanner in Rust similar to:
>
> Release the roach. It sniffs through filesystems, collecting loot.
> The tastiest loot floats to the top.
>
> Use it on compromised systems or audit your own.
>
> Inspiration:
>
> - [LaZagne](https://github.com/AlessandroZ/LaZagne)
> - [KeeThief](https://github.com/GhostPack/KeeThief)
> - [noseyparker](https://github.com/praetorian-inc/noseyparker)
> - [Snaffler](https://github.com/SnaffCon/Snaffler)

The AI took ~10 minutes to build something functional.
I (totally new to Rust) had 3 random laptop evenings.

Me the human is new and thus suck at rust.

## The Results

| Metric        | Man    | Machine |
| ------------- | ------ | ------- |
| Speed (/)     | 2.05s  | 5.27s   |
| Peak Memory   | 133 MB | ???     |
| Binary Size   | 3.0 MB | 3.8 MB  |
| Lines of Code | ~200   | ~400+   |
| Dev Time      | 3 eves | 10 min  |

**Man is 2.5x faster while ALSO doing entropy detection** (which Machine skipped entirely).

## Why Was the AI's Program Slower?

Asked another AI to review the AI's code. It found:

- **Double filesystem traversal** - literally walks the entire tree twice when max_depth is set
- **O(n) extension lookups** - using arrays instead of HashSet for O(1)
- **Repeated string lowercasing** - same string lowercased multiple times per file
- **N+1 substring searches** - 26 `.contains()` calls per finding in the scorer
- **1MB buffer pre-allocation** - allocates 1MB per file regardless of actual size
- **Collect-then-parallel** - loads all paths into memory, then parallelizes (defeats the point of streaming)

## The Deeper Issues

The AI didn't understand its own code.
It mimicked patterns from training data:

- "I saw WalkDir used this way" → created a second walker instead of configuring the first
- "Arrays are fine for small lists" → didn't consider it runs 255k times
- Strongly over-engineered a type system nobody asked for
- Didn't come up with the 2-phase filter approach (path sniff first, content sniff only on hits)
- Didn't understand streaming/iterators properly

The program _looked_ correct but had subtle performance issues everywhere.
Hard to catch those if you don't know the codebase.
And to know the codebase... would take you three evenings.

## The Takeaway(s)

So we're back at where we started, but shittier:

- Code you don't understand
- Subtle bugs you can't find
- No learning happened
- No joy of building

The 10 minutes saved becomes 10 hours debugging why it's slow.

One may wonder how much more broken this all becomes with a larger, more complex codebase that exceeds the relatively small context windows...

We're gonna have soooo maaaaaany juicy vibe coded CVE's lel.

All in all... AI is only as "smart" as the operator.
It enhances the right person but is sure as shit no replacement.
