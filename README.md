# zgui gallery

A reference for [zgui](https://github.com/zortax/zgui), the zgui-ui component library and the
zgui ecosystem, written in zgui.

- **Components**: one page per zgui-ui component with live examples, their code, props tables
  and keyboard references.
- **Blocks**: complete screens built from components.
  - Native desktop applications:
    - **Creative:** a photo developer, a vector canvas, a pixel studio, a colour lab, a font book
      and a shader-rendered 3D scene viewport.
    - **Media:** a video timeline, a mixing console and a synthesizer.
    - **Developer:** a git client, an SQL workbench, an API client, a profiler, a log console,
      a debugger, a hex editor and a docking workspace.
    - **System:** a system monitor, disk usage, quick settings, a launcher, a password vault,
      transfers, a keymap editor and a disk partitioner.
    - **Desktop:** a desktop environment and system dialogs.
    - **Productivity:** a week calendar, a spreadsheet, a document reader and a knowledge base.
  - Application patterns: a shopping cart, an app shell with a mega menu, a dashboard, a mail
    client, a task table, authentication, settings, pricing, chat, a kanban board, a file
    explorer, booking, a music player, an onboarding wizard, an activity feed and profile cards.
- **Ecosystem**: [zgui-editor](https://github.com/zortax/zgui-editor),
  [zgui-terminal](https://github.com/zortax/zgui-terminal) (with a real shell) and
  [zgui-flow](https://github.com/zortax/zgui-flow), embedded and themed, plus an IDE block that
  combines all three.
- **Themes**: hand-made themes that change radius, density, fonts, borders, shadows and motion as
  well as colour, a theme gallery, a theme builder that exports CSS, and a kitchen-sink page.
- **Tools**: a searchable browser for all 1,666 vendored Lucide icons.

Each code panel shows the files the example is built from. Code blocks are read-only
zgui-editor instances.


## Running

```sh
cargo run --release
```

## Licenses

The gallery is Apache-2.0. Vendored assets keep their own licenses: Lucide icons (ISC,
`assets/icons/lucide/LICENSE`) and the fonts (SIL Open Font License, `assets/fonts/licenses`).
