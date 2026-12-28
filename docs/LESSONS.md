# Adding a lesson

All lessons are in `core/assets/lessons.txt`. One lesson looks like this:

```text
# Magnets | Physics | magnetism, magnet, magnetic field
h: Magnets can push and pull without touching. | Magic? No, magnets!
- Two poles | Every magnet has a north and a south pole. | One end is N, one end is S. | magnet "N and S"
j: Magnets: you either find them attractive, or you don't.
r: Opposites attract.
q: Two north poles will… | Repel | Attract | Do nothing | Same poles push apart.
```

| Line | Meaning |
| --- | --- |
| `#` | Title, subject, other names people may type |
| `h:` | Opening line: normal, then for a first grader |
| `-` | Key words, normal sentence, first-grade sentence, drawing. Use three to five |
| `j:` | A clean joke. Leave it out for sad topics |
| `r:` | The one thing to remember |
| `q:` | Question, right answer, two wrong ones, why. Exactly two questions |

Caveman speech is made from the first-grade sentence.

The Hinglish version of a lesson is in `core/assets/hinglish.txt`. Its reasons, examples and exam tip are in `core/assets/deep.txt`: one `- key words for the board | what is said` line for each point, in order, then one `x key words | exam tip` line. New English words get a line in `say.txt` (how they sound) and Hindi words that are read wrongly one in `say-hi.txt`. `cargo run -p wren-core --example list` shows words the voice doesn't know yet.

## Drawings

- `sun "sunlight" > leaf ^ "leaf"`: pictures with labels. `>` draws an arrow, `+` puts them side by side
- `^` happy, `!` scared, `~` sad
- `blob:#f6c177 ^ "nucleus"`: a round character in a colour
- `=E = mc²`: a line of maths
- `pie:3/4`, `count:3+2:apple`, `plot:x^2-4`, `shape:triangle:3,4,5`, `*BOOM!*` (a stamp)

Picture names are [Tabler icon](https://tabler.io/icons) names. Run `cargo test -p wren-core lesson` to check your lesson.
