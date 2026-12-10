// Shared by the English and the German start page: commands, screenshots and figures, so both
// languages read the same source.
// Shared with the README: docs/assets/ is the single source of the screenshots.
import notesShot from '../../docs/assets/screenshot-notes.webp';
import writingShot from '../../docs/assets/screenshot-writing.webp';

export const screenshots = { notes: notesShot, writing: writingShot };

export const install = [
  { label: 'macOS', command: "gh release download -R casoon/devmark -p 'DevMark-*-macos-universal.zip'" },
  { label: 'Linux', command: "gh release download -R casoon/devmark -p 'devmark-*-linux-x86_64.tar.gz'" },
  { label: 'cargo', command: 'cargo run -p devmark -- <folder>' },
];

export const build = {
  en: `git clone https://github.com/casoon/devmark.git
cd devmark
cargo run -p devmark -- ~/projects/my-text`,
  de: `git clone https://github.com/casoon/devmark.git
cd devmark
cargo run -p devmark -- ~/projekte/mein-text`,
};

/** Figures shown on both pages; each one is documented in docs/. */
export const figures = { templates: 6, trashDays: 30, systems: 3 };
