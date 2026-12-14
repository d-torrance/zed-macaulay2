# Macaulay2 for Zed

[Macaulay2](https://macaulay2.com/) language support for the [Zed](https://zed.dev/) editor.

## Features

- Syntax highlighting (via [tree-sitter-macaulay2](https://github.com/AlexanderGolys/tree-sitter-macaulay2))
- Code outline / symbol navigation
- Bracket matching and auto-indent
- Language server integration (completions, hover docs, go-to-definition, diagnostics)
- Interactive REPL via Zed's built-in Jupyter support

## Requirements

### Editing and LSP

Install [Macaulay2](https://macaulay2.com/). The `M2-language-server` script is distributed
alongside the `M2` executable and will be picked up automatically when it is on your `PATH`.

The extension also supports [m2-ls](https://github.com/AlexanderGolys/m2-ls), an alternative
language server. Install it with `cargo install m2-ls` and enable it in your Zed settings,
either instead of `M2-language-server`:

```json
{
  "languages": {
    "Macaulay2": {
      "language_servers": ["m2-ls", "!m2-language-server"]
    }
  }
}
```

or alongside it, with `"language_servers": ["m2-ls", "..."]`.


### Interactive REPL

Install the [Macaulay2 Jupyter kernel](https://github.com/Macaulay2/Macaulay2-Jupyter-Kernel):

```sh
pip install macaulay2-jupyter-kernel
python3 -m m2_kernel install
```

Currently, Zed does not render LaTeX in the REPL output, so for best results, use `standard` mode, e.g.:

```m2
%mode standard
R = QQ[x,y,z,w]
I = monomialCurveIdeal(R, {1,2,3})
C = res I
