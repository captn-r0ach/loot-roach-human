# loot-roach

![./docs/loot-roach.jpg]

A [cockroach.systems](https://cockroach.systems) tool.

Release the roach. It sniffs through filesystems, collecting loot.
The tastiest loot floats to the top.

Use it on compromised systems or audit your own.

## Design

- Extensible sniffer architecture
- No config files (just recompile dude)
- Two types of sniffers
  - Path sniffers - smell filenames/paths
  - Content sniffers - smell file contents
- Smell strength is currently guestimated/handrolled
- No fancy output - tool dumps json - do with that what u may
  - (use jq '.[0:10]')
- Suckless philosophy
- Decided NOT to parallize (though trivial w. Rayon):
  - Sequential is simpler and fast enough
  - Opening more files faster is not exactly a stealth feature lol

## Terminology

| Term    | Meaning                        |
| ------- | ------------------------------ |
| Loot    | A file with detected smells    |
| Smell   | Something interesting detected |
| Sniffer | A detection function           |

## Examples

- sniff out data files, csv files, spreadsheets
- find docs, emails, pdfs
- code and config files containing secrets
- ssh keys, password stores

## todo

- more sniffers

- decouple scoring from sniffing

- blacklist certain files for content sniffing (eg. kdbx)

  - for example binary file formats such as kdbx and pdf files
  - sort of already the case; only opens UTF-8 files

- scan binary files?

- cli

  - max recursion depth?

- .ignore file/config?
  - ./node_modules
  - .cache
  - .git
  - anything else usually found in .gitignore templates

## taking it further

- make it all parallel/multi threaded (rip)
- image ocr? find images with sensitive info
- light ML model for smell weight estimation
- sniff non-file items
  - cookies
  - browser passwords
  - browser history
- stealth features
  - jitter/slow file opening

## Inspiration and credz

- [LaZagne](https://github.com/AlessandroZ/LaZagne)
- [KeeThief](https://github.com/GhostPack/KeeThief)
- [noseyparker](https://github.com/praetorian-inc/noseyparker)
- [Snaffler](https://github.com/SnaffCon/Snaffler)
