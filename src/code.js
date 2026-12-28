// The code editor: CodeMirror with the problems the compiler finds and the help of rust-analyzer.

import {
  Annotation, autocompletion, bracketMatching, closeBrackets, closeBracketsKeymap, Compartment, completionKeymap,
  defaultKeymap, drawSelection, EditorState, EditorView, foldGutter, foldKeymap, formatKeymap, highlightActiveLine,
  highlightActiveLineGutter, highlightCode, highlightSelectionMatches, HighlightStyle, history, historyKeymap,
  hoverTooltips, indentOnInput, indentUnit, indentWithTab, keymap, lineNumbers, lintGutter, lintKeymap, LSPClient,
  renameKeymap, rust, rustLanguage, searchKeymap, serverCompletion, setDiagnostics, signatureHelp, signatureKeymap,
  syntaxHighlighting, tags, undo, undoDepth,
} from "./codemirror.js";

const RECONNECT_MS = 3000;
const REQUEST_TIMEOUT_MS = 20_000; // The first answer has to wait until the project is loaded.

const colors = HighlightStyle.define([
  { tag: tags.comment, class: "code-comment" },
  { tag: [tags.keyword, tags.operatorKeyword, tags.controlKeyword, tags.definitionKeyword, tags.modifier], class: "code-keyword" },
  { tag: [tags.function(tags.variableName), tags.function(tags.propertyName), tags.macroName], class: "code-function" },
  { tag: [tags.typeName, tags.namespace], class: "code-type" },
  { tag: [tags.string, tags.character], class: "code-string" },
  { tag: [tags.number, tags.bool], class: "code-number" },
]);

/// Lists elements and texts that show the code in colour.
export function highlight(code) {
  const parts = [];
  const put = (text, className) => {
    if (!className) return parts.push(text);
    const span = document.createElement("span");
    span.className = className;
    span.textContent = text;
    parts.push(span);
  };
  highlightCode(code, rustLanguage.parser.parse(code), colors, put, () => parts.push("\n"));
  return parts;
}

const isFromOutside = Annotation.define();

/// `onChange` hears about every edit of the person, also undo.
export function createCode({ parent, onChange }) {
  const language = new Compartment();
  let languageHelp = [];

  const extensions = () => [
    lineNumbers(),
    lintGutter(),
    foldGutter(),
    highlightActiveLineGutter(),
    highlightActiveLine(),
    history(),
    drawSelection(),
    indentUnit.of("    "),
    EditorState.tabSize.of(4),
    indentOnInput(),
    bracketMatching(),
    closeBrackets(),
    autocompletion(),
    highlightSelectionMatches(),
    rust(),
    syntaxHighlighting(colors),
    language.of(languageHelp),
    EditorView.contentAttributes.of({ "aria-label": "Code" }),
    EditorView.updateListener.of((update) => {
      const isOwn = !update.transactions.some((transaction) => transaction.annotation(isFromOutside));
      if (update.docChanged && isOwn) onChange();
    }),
    keymap.of([
      ...closeBracketsKeymap, ...completionKeymap, ...signatureKeymap, ...renameKeymap, ...formatKeymap,
      ...lintKeymap, ...searchKeymap, ...foldKeymap, ...historyKeymap, ...defaultKeymap, indentWithTab,
    ]),
  ];
  const view = new EditorView({ parent, state: EditorState.create({ extensions: extensions() }) });

  return {
    get text() {
      return view.state.doc.toString();
    },

    get canUndo() {
      return undoDepth(view.state) > 0;
    },

    undo: () => undo(view),

    /// Another animation, with a history of its own.
    open(text) {
      view.setState(EditorState.create({ doc: text, extensions: extensions() }));
    },

    /// A change by somebody else, which undo reverts. Only touches what is different, so the cursor stays.
    replace(text) {
      const before = view.state.doc.toString();
      const shorter = Math.min(before.length, text.length);
      let start = 0;
      while (start < shorter && before[start] === text[start]) start += 1;
      let end = 0;
      while (end < shorter - start && before.at(-1 - end) === text.at(-1 - end)) end += 1;
      view.dispatch({
        changes: { from: start, to: before.length - end, insert: text.slice(start, text.length - end) },
        annotations: isFromOutside.of(true),
      });
    },

    showProblems(problems) {
      const { length } = view.state.doc;
      view.dispatch(setDiagnostics(view.state, problems.map(({ is_error, message, from, to }) => ({
        from: Math.min(from, length),
        to: Math.min(to, length),
        severity: is_error ? "error" : "warning",
        message,
      }))));
    },

    showLine(number) {
      const line = view.state.doc.line(Math.min(number, view.state.doc.lines));
      view.dispatch({ selection: { anchor: line.from }, effects: EditorView.scrollIntoView(line.from, { y: "center" }) });
      view.focus();
    },

    /// Completion, documentation and signatures. Calls `onState` with whether they are there.
    async connectLanguage(onState) {
      const { root, file } = await (await fetch("/api/language")).json();
      const connect = () => {
        const socket = new WebSocket(`ws://${location.host}/api/language/server`);
        const handlers = new Set();
        let isReady = false;
        socket.onmessage = ({ data }) => handlers.forEach((handler) => handler(data));
        socket.onopen = async () => {
          const client = new LSPClient({
            rootUri: root,
            timeout: REQUEST_TIMEOUT_MS,
            extensions: [serverCompletion(), hoverTooltips(), signatureHelp()],
            initializationOptions: {
              cargo: { target: "wasm32-unknown-unknown", buildScripts: { enable: false } },
              procMacro: { enable: false },
              // The compiler already reports all problems.
              checkOnSave: false,
              diagnostics: { enable: false },
              completion: { autoimport: { enable: false }, postfix: { enable: false } },
              hover: { actions: { enable: false }, memoryLayout: { enable: false } },
            },
          }).connect({
            send: (message) => { if (socket.readyState === WebSocket.OPEN) socket.send(message); },
            subscribe: (handler) => handlers.add(handler),
            unsubscribe: (handler) => handlers.delete(handler),
          });
          await client.initializing;
          isReady = true;
          languageHelp = client.plugin(file, "rust");
          view.dispatch({ effects: language.reconfigure(languageHelp) });
          onState(true);
        };
        socket.onclose = () => {
          languageHelp = [];
          view.dispatch({ effects: language.reconfigure([]) });
          onState(false);
          if (isReady) setTimeout(connect, RECONNECT_MS);
        };
      };
      connect();
    },
  };
}
