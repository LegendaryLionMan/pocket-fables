# Ideas and experiments

| Idea | First experiment | Evidence required before adopting |
| :--- | :--- | :--- |
| **MiniMax-VLM illustration QA** | Run `mmx vision describe` on every page image and compare the character description with the story's character sheet. | Catches at least one real inconsistency on an existing story without false alarms on Estrela. |
| **Per-story music themes** | Generate a short `music-3.0` loop per story mood (bedtime, adventure). | Music stays under the single-file size budget and loops cleanly on iOS Safari. |
| **Story authoring wizard** | A CLI `new-story` command that scaffolds `stories/<date>_<slug>/` with `meta.json` and empty narratives. | Used for two new stories without hand-editing the scaffold. |
| **Offline download button** | A "Save for offline" button on the shelf that pre-caches every book through the service worker. | Works on Android Chrome and iOS Safari within storage quotas for all stories. |
| **Size budget check** | Fail `build` when a `book.html` exceeds a configurable size, so email sharing keeps working. | Budget agreed and enforced in CI without blocking the flagship story. |
| **Automated visual diff baseline** | Compare `qa_screenshots/*.png` perceptually in CI. | Stable cross-OS rendering with a low false-positive rate. |
