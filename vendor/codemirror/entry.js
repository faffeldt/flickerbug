// What the editor uses of CodeMirror. `mise vendor` bundles it, and `mise dev` does so on its own when needed.

export { autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap } from "@codemirror/autocomplete";
export { defaultKeymap, history, historyKeymap, indentWithTab, undo, undoDepth } from "@codemirror/commands";
export { rust, rustLanguage } from "@codemirror/lang-rust";
export {
  bracketMatching, foldGutter, foldKeymap, HighlightStyle, indentOnInput, indentUnit, syntaxHighlighting,
} from "@codemirror/language";
export { lintGutter, lintKeymap, setDiagnostics } from "@codemirror/lint";
export {
  formatKeymap, hoverTooltips, LSPClient, renameKeymap, serverCompletion, signatureHelp, signatureKeymap,
} from "@codemirror/lsp-client";
export { highlightSelectionMatches, searchKeymap } from "@codemirror/search";
export { Annotation, Compartment, EditorState } from "@codemirror/state";
export {
  drawSelection, EditorView, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers,
} from "@codemirror/view";
export { highlightCode, tags } from "@lezer/highlight";
export { marked } from "marked";
