# Order

*Bring order to your terminal, and therefore, your life*

You were adrift for so long, lost in a chaotic and uncaring world. You lay awake at night, wondering if it would ever make sense. "What's the point of it all?" You cried while mashing the left arrow key. "Is this all there is?", you screamed, "adding a flag to the start of a curl command?!"

Then you found `order`. With the power of `order` you defeated the chaos that consumed you. You set your ~~terminal~~ life right, your command line arguments each in their proper place. You found inner peace, and breathed in the light of a glorious new dawn!

## Install

```
cargo install order
```

## Usage
```
order [command] [arguments and placeholders] -- [replacements]

Order is a simple tool to reorder command line arguments for other programs.

USAGE

Substituted arguments use numbered placeholders surrounded by curly
braces, e.g. {1} and {2}.

Replacements are separated from the command by '--', counting from 1.

To use curly braces or double-dashes in your command, escape them with a
backslash (\). Note that most shells use backslash as escape, so you'll need to
escape the backslash as well (\\) to pass it to the program.

EXAMPLE

> order echo {2} {1} -- world hello
hello world

> order echo escape \\{curly} {1} {3} \\-- {2} -- braces dashes and
escape {curly} braces and -- dashes

> order echo replacements {1} reused, and extras {1} ignored -- are aren\'t
replacements are reused, and extras are ignored
```
