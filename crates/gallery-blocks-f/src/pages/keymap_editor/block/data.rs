//! The commands of a code editor and the keybindings it ships with, and the few the person has
//! already changed.

use super::model::Category::{self, Debug, Edit, File, Go, Selection, Terminal, View};
use super::model::Command;

const fn c(
    id: &'static str,
    title: &'static str,
    category: Category,
    keys: &'static [(&'static str, &'static str)],
) -> Command {
    Command {
        id,
        title,
        category,
        keys,
    }
}

const EDITOR: &str = "editorTextFocus";
const WRITABLE: &str = "editorTextFocus && !editorReadonly";
const TERMINAL: &str = "terminalFocus";
const DEBUGGING: &str = "inDebugMode";

#[rustfmt::skip]
pub const COMMANDS: &[Command] = &[
    c("workbench.action.files.newUntitledFile", "New Text File", File, &[("ctrl+n", "")]),
    c("workbench.action.newWindow", "New Window", File, &[("ctrl+shift+n", "")]),
    c("workbench.action.files.openFile", "Open File…", File, &[("ctrl+o", "")]),
    c("workbench.action.files.openFolder", "Open Folder…", File, &[("ctrl+k ctrl+o", "")]),
    c("workbench.action.openRecent", "Open Recent…", File, &[("ctrl+r", "")]),
    c("workbench.action.files.save", "Save", File, &[("ctrl+s", "")]),
    c("workbench.action.files.saveAs", "Save As…", File, &[("ctrl+shift+s", "")]),
    c("workbench.action.files.saveAll", "Save All", File, &[("ctrl+k s", "")]),
    c("workbench.action.files.saveWithoutFormatting", "Save without Formatting", File, &[("ctrl+k ctrl+shift+s", "")]),
    c("workbench.action.files.revert", "Revert File", File, &[]),
    c("workbench.action.closeActiveEditor", "Close Editor", File, &[("ctrl+w", ""), ("ctrl+f4", "")]),
    c("workbench.action.closeAllEditors", "Close All Editors", File, &[("ctrl+k ctrl+w", "")]),
    c("workbench.action.reopenClosedEditor", "Reopen Closed Editor", File, &[("ctrl+shift+t", "")]),
    c("workbench.action.closeFolder", "Close Folder", File, &[("ctrl+k f", "")]),
    c("workbench.action.closeWindow", "Close Window", File, &[("ctrl+shift+w", ""), ("alt+f4", "")]),
    c("workbench.action.files.copyPathOfActiveFile", "Copy Path of Active File", File, &[("ctrl+k ctrl+alt+c", "")]),
    c("workbench.action.files.revealActiveFileInWindows", "Reveal in File Manager", File, &[("ctrl+k r", "")]),
    c("workbench.action.openSettings", "Open Settings", File, &[("ctrl+,", "")]),
    c("workbench.action.openGlobalKeybindings", "Open Keyboard Shortcuts", File, &[("ctrl+k ctrl+s", "")]),
    c("workbench.action.quit", "Quit", File, &[("ctrl+q", "")]),

    c("undo", "Undo", Edit, &[("ctrl+z", "")]),
    c("redo", "Redo", Edit, &[("ctrl+y", ""), ("ctrl+shift+z", "")]),
    c("editor.action.clipboardCutAction", "Cut", Edit, &[("ctrl+x", "")]),
    c("editor.action.clipboardCopyAction", "Copy", Edit, &[("ctrl+c", "")]),
    c("editor.action.clipboardPasteAction", "Paste", Edit, &[("ctrl+v", "")]),
    c("actions.find", "Find", Edit, &[("ctrl+f", "")]),
    c("editor.action.startFindReplaceAction", "Replace", Edit, &[("ctrl+h", "")]),
    c("workbench.action.findInFiles", "Find in Files", Edit, &[("ctrl+shift+f", "")]),
    c("workbench.action.replaceInFiles", "Replace in Files", Edit, &[("ctrl+shift+h", "")]),
    c("editor.action.commentLine", "Toggle Line Comment", Edit, &[("ctrl+/", WRITABLE)]),
    c("editor.action.blockComment", "Toggle Block Comment", Edit, &[("ctrl+shift+a", WRITABLE)]),
    c("editor.action.formatDocument", "Format Document", Edit, &[("ctrl+shift+i", "editorHasDocumentFormattingProvider && editorTextFocus")]),
    c("editor.action.formatSelection", "Format Selection", Edit, &[("ctrl+k ctrl+f", "editorHasDocumentSelectionFormattingProvider")]),
    c("editor.action.deleteLines", "Delete Line", Edit, &[("ctrl+shift+k", WRITABLE)]),
    c("editor.action.moveLinesUpAction", "Move Line Up", Edit, &[("alt+up", WRITABLE)]),
    c("editor.action.moveLinesDownAction", "Move Line Down", Edit, &[("alt+down", WRITABLE)]),
    c("editor.action.copyLinesUpAction", "Copy Line Up", Edit, &[("ctrl+shift+alt+up", WRITABLE)]),
    c("editor.action.copyLinesDownAction", "Copy Line Down", Edit, &[("ctrl+shift+alt+down", WRITABLE)]),
    c("editor.action.insertLineAfter", "Insert Line Below", Edit, &[("ctrl+enter", WRITABLE)]),
    c("editor.action.insertLineBefore", "Insert Line Above", Edit, &[("ctrl+shift+enter", WRITABLE)]),
    c("editor.action.indentLines", "Indent Line", Edit, &[("ctrl+]", WRITABLE)]),
    c("editor.action.outdentLines", "Outdent Line", Edit, &[("ctrl+[", WRITABLE)]),
    c("editor.action.rename", "Rename Symbol", Edit, &[("f2", "editorHasRenameProvider && editorTextFocus")]),
    c("editor.action.quickFix", "Quick Fix…", Edit, &[("ctrl+.", "editorHasCodeActionsProvider && editorTextFocus")]),
    c("editor.action.triggerSuggest", "Trigger Suggest", Edit, &[("ctrl+space", "editorHasCompletionItemProvider && textInputFocus")]),
    c("editor.action.triggerParameterHints", "Trigger Parameter Hints", Edit, &[("ctrl+shift+space", "editorHasSignatureHelpProvider && editorTextFocus")]),
    c("editor.action.transformToUppercase", "Transform to Uppercase", Edit, &[]),
    c("editor.action.transformToLowercase", "Transform to Lowercase", Edit, &[]),
    c("editor.action.sortLinesAscending", "Sort Lines Ascending", Edit, &[]),

    c("editor.action.selectAll", "Select All", Selection, &[("ctrl+a", "")]),
    c("editor.action.smartSelect.expand", "Expand Selection", Selection, &[("shift+alt+right", EDITOR)]),
    c("editor.action.smartSelect.shrink", "Shrink Selection", Selection, &[("shift+alt+left", EDITOR)]),
    c("editor.action.insertCursorAbove", "Add Cursor Above", Selection, &[("ctrl+shift+up", EDITOR)]),
    c("editor.action.insertCursorBelow", "Add Cursor Below", Selection, &[("ctrl+shift+down", EDITOR)]),
    c("editor.action.addSelectionToNextFindMatch", "Add Selection to Next Find Match", Selection, &[("ctrl+d", "editorFocus")]),
    c("editor.action.moveSelectionToNextFindMatch", "Move Last Selection to Next Find Match", Selection, &[("ctrl+k ctrl+d", "editorFocus")]),
    c("editor.action.selectHighlights", "Select All Occurrences of Find Match", Selection, &[("ctrl+shift+l", "editorFocus")]),
    c("editor.action.insertCursorAtEndOfEachLineSelected", "Add Cursors to Line Ends", Selection, &[("shift+alt+i", EDITOR)]),
    c("expandLineSelection", "Expand Line Selection", Selection, &[("ctrl+l", EDITOR)]),
    c("cursorUndo", "Cursor Undo", Selection, &[("ctrl+u", EDITOR)]),
    c("cursorWordStartLeftSelect", "Select Word Left", Selection, &[("ctrl+shift+left", "textInputFocus")]),
    c("cursorWordEndRightSelect", "Select Word Right", Selection, &[("ctrl+shift+right", "textInputFocus")]),
    c("cursorHomeSelect", "Select to Line Start", Selection, &[("shift+home", "textInputFocus")]),
    c("cursorEndSelect", "Select to Line End", Selection, &[("shift+end", "textInputFocus")]),
    c("cursorTopSelect", "Select to File Start", Selection, &[("ctrl+shift+home", "textInputFocus")]),
    c("cursorBottomSelect", "Select to File End", Selection, &[("ctrl+shift+end", "textInputFocus")]),
    c("removeSecondaryCursors", "Remove Secondary Cursors", Selection, &[("escape", "editorHasMultipleSelections && textInputFocus")]),
    c("editor.action.toggleColumnSelection", "Toggle Column Selection Mode", Selection, &[]),
    c("editor.action.selectToBracket", "Select to Bracket", Selection, &[]),

    c("workbench.action.showCommands", "Show All Commands", View, &[("ctrl+shift+p", ""), ("f1", "")]),
    c("workbench.action.toggleSidebarVisibility", "Toggle Primary Side Bar", View, &[("ctrl+b", "")]),
    c("workbench.view.explorer", "Show Explorer", View, &[("ctrl+shift+e", "")]),
    c("workbench.view.search", "Show Search", View, &[("ctrl+shift+f", "workbench.view.search.active")]),
    c("workbench.view.scm", "Show Source Control", View, &[("ctrl+shift+g", "")]),
    c("workbench.view.debug", "Show Run and Debug", View, &[("ctrl+shift+d", "")]),
    c("workbench.view.extensions", "Show Extensions", View, &[("ctrl+shift+x", "")]),
    c("workbench.actions.view.problems", "Show Problems", View, &[("ctrl+shift+m", "")]),
    c("workbench.action.output.toggleOutput", "Toggle Output", View, &[("ctrl+k ctrl+h", "")]),
    c("workbench.action.togglePanel", "Toggle Panel", View, &[("ctrl+j", "")]),
    c("workbench.action.toggleZenMode", "Toggle Zen Mode", View, &[("ctrl+k z", "")]),
    c("workbench.action.toggleFullScreen", "Toggle Full Screen", View, &[("f11", "!isIOS")]),
    c("workbench.action.zoomIn", "Zoom In", View, &[("ctrl+=", "")]),
    c("workbench.action.zoomOut", "Zoom Out", View, &[("ctrl+-", "")]),
    c("workbench.action.zoomReset", "Reset Zoom", View, &[]),
    c("editor.action.toggleWordWrap", "Toggle Word Wrap", View, &[("alt+z", "")]),
    c("editor.action.toggleMinimap", "Toggle Minimap", View, &[]),
    c("workbench.action.splitEditor", "Split Editor", View, &[("ctrl+\\", "")]),
    c("markdown.showPreview", "Open Markdown Preview", View, &[("ctrl+shift+v", "editorLangId == markdown")]),
    c("workbench.action.selectTheme", "Color Theme", View, &[("ctrl+k ctrl+t", "")]),
    c("editor.toggleFold", "Toggle Fold", View, &[("ctrl+k ctrl+l", EDITOR)]),
    c("editor.fold", "Fold", View, &[("ctrl+shift+[", EDITOR)]),
    c("editor.unfold", "Unfold", View, &[("ctrl+shift+]", EDITOR)]),
    c("editor.foldAll", "Fold All", View, &[("ctrl+k ctrl+0", EDITOR)]),
    c("editor.unfoldAll", "Unfold All", View, &[("ctrl+k ctrl+j", EDITOR)]),

    c("workbench.action.quickOpen", "Go to File…", Go, &[("ctrl+p", ""), ("ctrl+e", "")]),
    c("workbench.action.gotoLine", "Go to Line/Column…", Go, &[("ctrl+g", "")]),
    c("workbench.action.gotoSymbol", "Go to Symbol in Editor…", Go, &[("ctrl+shift+o", "")]),
    c("workbench.action.showAllSymbols", "Go to Symbol in Workspace…", Go, &[("ctrl+t", "")]),
    c("editor.action.revealDefinition", "Go to Definition", Go, &[("f12", "editorHasDefinitionProvider && editorTextFocus")]),
    c("editor.action.peekDefinition", "Peek Definition", Go, &[("ctrl+shift+f10", "editorHasDefinitionProvider && editorTextFocus")]),
    c("editor.action.revealDefinitionAside", "Open Definition to the Side", Go, &[("ctrl+k f12", "editorHasDefinitionProvider && editorTextFocus")]),
    c("editor.action.goToImplementation", "Go to Implementations", Go, &[("ctrl+f12", "editorHasImplementationProvider && editorTextFocus")]),
    c("editor.action.goToReferences", "Go to References", Go, &[("shift+f12", "editorHasReferenceProvider && editorTextFocus")]),
    c("workbench.action.navigateBack", "Go Back", Go, &[("ctrl+alt+-", "")]),
    c("workbench.action.navigateForward", "Go Forward", Go, &[("ctrl+shift+-", "")]),
    c("editor.action.jumpToBracket", "Go to Bracket", Go, &[("ctrl+shift+\\", EDITOR)]),
    c("editor.action.marker.nextInFiles", "Go to Next Problem in Files", Go, &[("f8", "editorFocus")]),
    c("editor.action.marker.prevInFiles", "Go to Previous Problem in Files", Go, &[("shift+f8", "editorFocus")]),
    c("workbench.action.editor.nextChange", "Go to Next Change", Go, &[("alt+f5", EDITOR)]),
    c("workbench.action.editor.previousChange", "Go to Previous Change", Go, &[("shift+alt+f5", EDITOR)]),
    c("workbench.action.nextEditor", "Open Next Editor", Go, &[("ctrl+pagedown", "")]),
    c("workbench.action.previousEditor", "Open Previous Editor", Go, &[("ctrl+pageup", "")]),
    c("workbench.action.focusFirstEditorGroup", "Focus First Editor Group", Go, &[("ctrl+1", "")]),
    c("workbench.action.focusSecondEditorGroup", "Focus Second Editor Group", Go, &[("ctrl+2", "")]),
    c("workbench.action.focusThirdEditorGroup", "Focus Third Editor Group", Go, &[("ctrl+3", "")]),
    c("breadcrumbs.focusAndSelect", "Focus and Select Breadcrumbs", Go, &[("ctrl+shift+.", "breadcrumbsPossible && breadcrumbsVisible")]),

    c("workbench.action.debug.start", "Start Debugging", Debug, &[("f5", "debuggersAvailable && !inDebugMode")]),
    c("workbench.action.debug.continue", "Continue", Debug, &[("f5", "debugState == 'stopped'")]),
    c("workbench.action.debug.run", "Run Without Debugging", Debug, &[("ctrl+f5", "debuggersAvailable && !inDebugMode")]),
    c("workbench.action.debug.stop", "Stop", Debug, &[("shift+f5", DEBUGGING)]),
    c("workbench.action.debug.restart", "Restart", Debug, &[("ctrl+shift+f5", DEBUGGING)]),
    c("workbench.action.debug.pause", "Pause", Debug, &[("f6", "debugState == 'running'")]),
    c("workbench.action.debug.stepOver", "Step Over", Debug, &[("f10", "debugState == 'stopped'")]),
    c("workbench.action.debug.stepInto", "Step Into", Debug, &[("f11", "debugState == 'stopped'")]),
    c("workbench.action.debug.stepOut", "Step Out", Debug, &[("shift+f11", "debugState == 'stopped'")]),
    c("editor.debug.action.toggleBreakpoint", "Toggle Breakpoint", Debug, &[("f9", "debuggersAvailable && editorTextFocus")]),
    c("editor.debug.action.toggleInlineBreakpoint", "Inline Breakpoint", Debug, &[("shift+f9", EDITOR)]),
    c("editor.debug.action.conditionalBreakpoint", "Add Conditional Breakpoint…", Debug, &[]),
    c("editor.debug.action.runToCursor", "Run to Cursor", Debug, &[]),
    c("workbench.debug.action.toggleRepl", "Focus Debug Console", Debug, &[("ctrl+shift+y", "")]),
    c("editor.debug.action.showDebugHover", "Show Debug Hover", Debug, &[("ctrl+k ctrl+i", "editorTextFocus && inDebugMode")]),
    c("workbench.debug.viewlet.action.removeAllBreakpoints", "Remove All Breakpoints", Debug, &[]),
    c("workbench.action.debug.selectandstart", "Select and Start Debugging", Debug, &[]),

    c("workbench.action.terminal.toggleTerminal", "Toggle Terminal", Terminal, &[("ctrl+`", "")]),
    c("workbench.action.terminal.new", "Create New Terminal", Terminal, &[("ctrl+shift+`", "")]),
    c("workbench.action.terminal.split", "Split Terminal", Terminal, &[("ctrl+shift+5", TERMINAL)]),
    c("workbench.action.terminal.kill", "Kill the Active Terminal", Terminal, &[]),
    c("workbench.action.terminal.clear", "Clear Terminal", Terminal, &[]),
    c("workbench.action.terminal.copySelection", "Copy Selection", Terminal, &[("ctrl+shift+c", "terminalFocus && terminalTextSelected")]),
    c("workbench.action.terminal.paste", "Paste into Terminal", Terminal, &[("ctrl+shift+v", TERMINAL)]),
    c("workbench.action.terminal.selectAll", "Select All", Terminal, &[("ctrl+shift+a", TERMINAL)]),
    c("workbench.action.terminal.scrollUp", "Scroll Up (Line)", Terminal, &[("ctrl+shift+up", TERMINAL)]),
    c("workbench.action.terminal.scrollDown", "Scroll Down (Line)", Terminal, &[("ctrl+shift+down", TERMINAL)]),
    c("workbench.action.terminal.scrollToTop", "Scroll to Top", Terminal, &[("ctrl+home", TERMINAL)]),
    c("workbench.action.terminal.scrollToBottom", "Scroll to Bottom", Terminal, &[("ctrl+end", TERMINAL)]),
    c("workbench.action.terminal.focusNext", "Focus Next Terminal", Terminal, &[("ctrl+pagedown", TERMINAL)]),
    c("workbench.action.terminal.focusPrevious", "Focus Previous Terminal", Terminal, &[("ctrl+pageup", TERMINAL)]),
    c("workbench.action.terminal.focusFind", "Find in Terminal", Terminal, &[("ctrl+f", TERMINAL)]),
    c("workbench.action.terminal.runSelectedText", "Run Selected Text", Terminal, &[]),
    c("workbench.action.tasks.build", "Run Build Task", Terminal, &[("ctrl+shift+b", "")]),
    c("workbench.action.tasks.runTask", "Run Task…", Terminal, &[]),
];

/// What the person has changed already, as a keybindings file would: a command, the
/// keybinding they gave it (`None` removes the default), and its context.
pub const USER: &[(&str, Option<&str>, &str)] = &[
    ("editor.action.formatDocument", Some("ctrl+alt+l"), WRITABLE),
    ("workbench.action.terminal.clear", Some("ctrl+k"), TERMINAL),
    ("workbench.action.files.saveAll", Some("ctrl+alt+s"), ""),
    ("workbench.action.quit", None, ""),
];

#[cfg(test)]
mod tests {
    use super::super::chord::Chord;
    use super::*;

    #[test]
    fn every_keybinding_parses() {
        for command in COMMANDS {
            for (keys, _) in command.keys {
                assert!(Chord::parse(keys).is_some(), "{keys}");
            }
        }
        for (_, keys, _) in USER {
            assert!(keys.is_none_or(|k| Chord::parse(k).is_some()));
        }
    }

    #[test]
    fn about_a_hundred_and_twenty_commands() {
        assert!(COMMANDS.len() >= 120, "{}", COMMANDS.len());
    }
}
