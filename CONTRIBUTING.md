# Contributing

Thank you for helping. The easiest and most useful contribution is a lesson: see [docs/LESSONS.md](docs/LESSONS.md). No programming needed.

For code:

1. Run the app on your computer with the dev server (see the building guide).
2. Run the tests before you send a pull request:

   ```bash
   cargo test -p wren-core
   ```

3. When you fix a wrong answer from the solver, add the question to the list in `core/src/solve.rs` or `core/src/science.rs`. If the solver should have stayed silent, add it to `leaves_other_messages_alone`.

A confident wrong answer is worse than no answer. When the solver can't be sure, it must return `None`.
