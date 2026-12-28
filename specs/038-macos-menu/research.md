# Research for 038

## Application menu and Quit

**Decision** — Keep the default menu off in apps/sketchanova/src/main.rs. Install a custom menu on the main thread. Use a normal command for Quit.

**Reason** — [Decision D15](../004-datamodel-and-file-operations/research.md#d15-close-and-quit-with-changes) records a loss of changes. The default Quit command bypassed the window close request. SketchApp::apply already sends that request for MenuAction::Quit. The existing check_quit and ConfirmQuit paths handle all changed projects.

**Alternative** — Reject the default menu and the predefined native Quit item. Neither gives the application command control of the save decision.

## Native menu library

**Decision** — Use muda 0.22.0 on macOS only. Its local manifest specifies MIT or Apache-2.0 and Rust 1.92. The workspace uses Rust 1.95. Use safe objc2-foundation and objc2-app-kit 0.3.2 methods for process identity and menu inspection. Select only the required features.

**Reason** — The local sources in muda/src/items/menu.rs and platform_impl/macos/mod.rs show that init_for_nsapp installs the menu and returns no result. Keep the menu alive. Construct a candidate before replacement. Inspect [NSApplication.mainMenu](https://developer.apple.com/documentation/appkit/nsapplication/mainmenu) after installation. Compare the expected menu titles and order. Allow system additions. Restore the previous menu on failure.

Set the process name to SketchaNova before application startup on macOS. Give the first submenu the same title. A title in memory cannot prove what macOS displays. Test a renamed executable and the normal executable before work on the full menu. If either shows the file name, stop and investigate before acceptance.

**Result of the launch test (2026-12-28)** — The process name did not change the title. The menu bar showed the file name. The build now links `apps/sketchanova/Info.plist` with `CFBundleName` into the executable. The title is then SketchaNova, also for a renamed file. The application does not set the process name.

**Alternative** — Direct target and action code would require unsafe bindings. The constitution forbids unsafe code in this workspace.

## Input and availability

**Decision** — Use the existing MENUS and MenuAction definitions. Give native items unique IDs for each menu installation. Use MenuEvent::set_event_handler to send IDs to the UI and request a repaint. Restore the previous handler on shutdown.

**Reason** — A menu click can occur while the window has no repaint request. The handler must leave project state to SketchApp. The local muda/src/menu_event.rs describes the single process handler.

**Alternative** — A second command list could diverge from the integrated menu. A timer would wake an idle app.

**Evidence limit** — These decisions use source inspection. The macOS focus, title and keyboard tests require the executable.
