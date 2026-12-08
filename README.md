# Git status utility
## Parse git repo status for shell prompts

Outputs a compact status string showing branch, remote tracking, and file changes. Supports bash, zsh, ANSI (raw escape codes), and empty (plain text) output modes.

## Output format

`<branch>[ahead/behind][|staged][|unstaged][|untracked][|unmerged]`

Sections are omitted when empty.

### Ahead / Behind commits

- **ahead** of remote (`{>N}` in *cyan*)
- **behind** remote (`{<N}` in *red*)

### Staged files (*teal* color)

- modified (`%#`)
- deleted (`-#`)
- renamed (`^#`)
- new (`+#`)
- type changed (`~#`)
- copied (`=#`)

### Unstaged files (*yellow* color)

- modified (`%#`)
- deleted (`-#`)
- type changed (`~#`)

### Untracked files (*red* color)

- untracked (`*#`)

### Unmerged / Conflicted files (*magenta* color)

- conflicted (`!#`)

## Output modes

| Mode    | Description                                      |
|---------|--------------------------------------------------|
| `empty` | Plain text, no terminal color codes (default)    |
| `ansi`  | Raw ANSI escape codes for status bars            |
| `bash`  | Bash `\[...\]` wrapped escape codes for PS1      |
| `zsh`   | Zsh `%F{...}%f` color codes                      |

## Installation

```
cargo build --release

target/release/git_status [empty|ansi|bash|zsh]
```