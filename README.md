<p align="center"><img src="docs/images/banner.png" alt="Wren, the Hinglish tutor that lives on your phone and works without internet"></p>

<p align="center">
  <a href="https://github.com/mahinmazhar8-lang/wren/raw/main/download/Wren.apk"><b>Download for Android</b></a> &nbsp;·&nbsp;
  <a href="#watch-a-lesson">Watch a lesson</a> &nbsp;·&nbsp;
  <a href="#what-you-can-type">What it can do</a> &nbsp;·&nbsp;
  <a href="docs/BUILDING.md">Build it yourself</a>
</p>

<p align="center">
  <a href="CHANGELOG.md"><img alt="Version 1.5.1" src="https://img.shields.io/badge/version-1.5.1-0f6157"></a>
  <img alt="Android 9 or newer" src="https://img.shields.io/badge/Android-9%2B-0f6157">
  <img alt="Works offline" src="https://img.shields.io/badge/works-offline-0f6157">
  <a href="../../actions/workflows/test.yml"><img alt="Tests" src="https://github.com/mahinmazhar8-lang/wren/actions/workflows/test.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT licence" src="https://img.shields.io/badge/licence-MIT-0f6157"></a>
</p>

Wren is a private tutor for school students in India. It solves maths and science step by step, explains lessons in Hinglish, and draws whiteboard videos with a teacher's voice. Chats stay on the phone.

## Watch a lesson

Wren draws each of these on the phone, live, while she talks. Tap one to play it with sound.

| Class 12: area under a curve | Class 12: matrices | Pythagoras | Photosynthesis |
| :---: | :---: | :---: | :---: |
| [![Definite integrals lesson](docs/images/definite-integrals.gif)](docs/videos/definite-integrals.mp4) | [![Matrices and determinants lesson](docs/images/matrices-and-determinants.gif)](docs/videos/matrices-and-determinants.mp4) | [![Pythagoras lesson](docs/images/pythagoras.gif)](docs/videos/pythagoras.mp4) | [![Photosynthesis lesson](docs/images/photosynthesis.gif)](docs/videos/photosynthesis.mp4) |

The voice is an AI voice, and the app says so. The previews above run at triple speed.

## Inside the app

| Class 12 maths, step by step | Lessons with a little teasing | Handwritten notes | Quizzes |
| :---: | :---: | :---: | :---: |
| ![A definite integral solved in Hinglish](docs/images/class12.png) | ![Gravity explained in Hinglish](docs/images/chat.png) | ![Handmade notes on digestion and electricity, with coloured boxes and pencil drawings](docs/images/notes.png) | ![A fractions quiz with the answer explained](docs/images/quiz.png) |

## What you can type

| Type this | You get |
| --- | --- |
| `x² − 5x + 6 = 0 solve karo`, `integrate x^2 from 0 to 3` | The answer, every step, and a check |
| `Photosynthesis par video banao` | A whiteboard video that explains each idea, with a voice |
| `Gravity caveman ki tarah samjhao` | The same idea in very simple words |
| `Solar system par notes banao` | Handwritten notebook pages, as pictures and PDF |
| A YouTube link, then the video's transcript pasted in | An explanation with times, answers about the video, and notes, slides, a quiz or a new video made from it |
| `Climate change par presentation banao` | A PowerPoint file, with photos when you are online |
| `Fractions par quiz lo` | Five questions, marked at once |
| `draw a lighthouse at sunset` | A picture in the style you choose (one more download, 0.7 GB) |

Plain English works too. You can also talk to it, or photograph a page and say `question 3 solve karo` or `isme galti kahan hai?`

- **No waiting for videos.** You can start watching when 40% is ready, keep chatting, or leave the app. A notification tells you when the video is finished.
- **Temporary chat.** Tap the ghost at the top of a new chat to ask something private. The chat is erased when you leave it.
- **Your size.** One slider changes the text everywhere, with the same seven sizes as an iPhone.

## Install

1. On your Android phone, download **[Wren.apk](https://github.com/mahinmazhar8-lang/wren/raw/main/download/Wren.apk)** (56 MB, Android 9 or newer, 64-bit).
2. Open it and allow installing from your browser when Android asks.
3. When it opens, Wren offers **Starter**: chat and its voice in one 251 MB download, which then works offline. Maths, lessons, notes and quizzes work without it.

Wren is an Android app. The file downloads on any device, but iPhones, Windows and Macs can't install it.

| | In the app | Starter (251 MB) | Advanced (1.6 GB) |
| --- | --- | --- | --- |
| School maths, physics, chemistry | Exact solver | Exact solver | Exact solver |
| Lessons | 122 in English, 134 in Hinglish | The same | Any topic |
| Encyclopedia | 10,000 short articles | The same | The same |
| Wren's voice, any sentence, Hinglish and English | No | Yes | With Starter |
| Solve from a photo, printed or handwritten | Words only | Words only | Sees the page |
| Free chat | No | English | Hinglish and English |
| Your own files | No | No | Yes |

**Limits.** Answers marked "Worked out exactly" come from a solver, not from AI. Anything else can be wrong, so check what matters. Photos work best when they are sharp, flat and close. Handwriting can be misread, so Wren always shows what it read. Picture making (0.7 GB) is offered when you first use it.

## How it is put together

| Folder | What it holds |
| --- | --- |
| `core/` | Everything the app does, in Rust: chats, downloads, library search, research, choosing engines |
| `core/assets/lessons.txt` | The lessons. Plain text: see [adding a lesson](docs/LESSONS.md) |
| `download/` | The app, ready to install |
| `voice/` | The voice the app downloads (`live/`), and the recordings older versions use |
| `core/catalog.json` | The models Wren can download |
| `starter/` | The small chat model, for builds that pack it in (fetched by `scripts/fetch-engines.sh`, not kept in the source) |
| `src-tauri/gen/android/admob.properties` | The AdMob IDs. Use your own if you build your own version |
| `ui/ads/` | Your own ads, if you ever sell them yourself (empty now) |
| `native/` | Small C++ bridges to [llama.cpp](https://github.com/ggml-org/llama.cpp) and [stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) |
| `ui/` | The interface: plain HTML, CSS and JavaScript |
| `src-tauri/` | The app shell ([Tauri](https://tauri.app)) and the Android project |
| `devserver/` | Runs the real app in a desktop browser |

Guides: [building](docs/BUILDING.md) · [adding a lesson](docs/LESSONS.md) · [ads](docs/ADS.md) · [releasing](docs/RELEASING.md) · [contributing](CONTRIBUTING.md) · [privacy](PRIVACY.md) · [terms](TERMS.md)

## Licences

Wren's code is under the [MIT licence](LICENSE). The models have their own: LFM2.5 (LFM Open License 1.0, free for companies under 10 million US dollars in yearly revenue) and the picture model (OpenRAIL++). The voice is Supertonic 3 (OpenRAIL-M), and photos are read by Qwen3.5-2B (Apache 2.0). The recordings for older versions were made with Chatterbox (MIT) from a VCTK recording (CC BY 4.0). Every other part is listed in [licences.txt](ui/licences.txt).
