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

## School chapters

`core/assets/chapters.txt` has the chapters for Indian schools, English and Hinglish together. The app also fetches this file from the repository when it looks for updates, so a changed syllabus needs no new app. A chapter with a wrong line is left out, so run `cargo test -p wren-core` first.

```text
# Life processes | Biology | life processes, nutrition in human beings | 10
h: opening line in Hinglish
- Key | what the page says, in English | the same in Hinglish, for the voice | a short note | an example or reason in Hinglish | drawing
r: the chapter in one line
t: exam tip, short | exam tip, in full
q: question | right answer | wrong | wrong | why | question in Hinglish | why in Hinglish
```

The number at the end of the first line is the class. Up to class 5 the pages are colourful, after that they look like an exam notebook.

Pictures are in `core/assets/pics.bin`, listed in `pics.txt`: lesson, point, size in bytes, credit, parts to point at with their place in percent, and `*` for the picture on the front page. Only use pictures in the public domain, CC0 or CC BY.

The walk through a diagram is in `core/assets/tours.txt`: `x,y | what is said` draws a circle, `x,y>x,y>x,y | what is said` an arrow, with places in percent of the picture.

The same walk in English is in `tours-en.txt`: only the sentences, in the same order. English reasons, notes and exam tips are in `deep-en.txt`.

## Drawings

- `sun "sunlight" > leaf ^ "leaf"`: pictures with labels. `>` draws an arrow, `+` puts them side by side
- `^` happy, `!` scared, `~` sad
- `blob:#f6c177 ^ "nucleus"`: a round character in a colour
- `=E = mc²`: a line of maths
- `pie:3/4`, `count:3+2:apple`, `plot:x^2-4`, `shape:triangle:3,4,5`, `*BOOM!*` (a stamp)

Picture names are [Tabler icon](https://tabler.io/icons) names. Run `cargo test -p wren-core lesson` to check your lesson.
