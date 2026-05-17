% exa(1) v0.10.1

<!-- This is the exa(1) man page, written in Markdown. -->
<!-- This file is auto-generated from src/options/metadata.rs. -->
<!-- Do not edit manually. Run `cargo run --bin generate-docs` to regenerate. -->


NAME
====

exa — a modern replacement for ls


SYNOPSIS
========

`exa [options] [files...]`

**exa** is a modern replacement for `ls`.
It uses colours for information by default, helping you distinguish between many types of files, such as whether you are the owner, or in the owning group.

It also has extra features not present in the original `ls`, such as viewing the Git status for a directory, or recursing into directories with a tree view.


EXAMPLES
========

`exa`
: Lists the contents of the current directory in a grid.

`exa --oneline --reverse --sort=size`
: Displays a list of files with the largest at the top.

`exa --long --header --inode --git`
: Displays a table of files with a header, showing each file's metadata, inode, and Git status.

`exa --long --tree --level=3`
: Displays a tree of files, three levels deep, as well as each file's metadata.


DISPLAY OPTIONS
===============

`-1`, `--oneline`
: display one entry per line.

`-l`, `--long`
: display extended file metadata as a table.

`-G`, `--grid`
: display entries as a grid (default).

`-x`, `--across`
: sort the grid across, rather than downwards.

`-R`, `--recurse`
: recurse into directories.

`-T`, `--tree`
: recurse into directories as a tree.

`-F`, `--classify`
: display type indicator by file names.

`--color=WHEN`
: when to use terminal colours.
Valid settings are 'always', 'auto', 'automatic', and 'never'.

`--color-scale`
: highlight levels of file sizes distinctly.

`--icons`
: display icons.

`--no-icons`
: don't display icons (always overrides --icons).


FILTERING AND SORTING OPTIONS
=============================

`-a`, `--all`
: show hidden and 'dot' files.
Use this twice to also show the '.' and '..' directories.

`-d`, `--list-dirs`
: list directories as files; don't list their contents.

`-L`, `--level=DEPTH`
: limit the depth of recursion.

`-r`, `--reverse`
: reverse the sort order.

`-s`, `--sort=SORT_FIELD`
: which field to sort by.
Valid sort fields are 'name', 'Name', 'extension', 'Extension', 'size', 'modified', 'changed', 'accessed', 'created', 'inode', 'type', and 'none'. The 'modified' sort field has the aliases 'date', 'time', and 'newest', and its reverse order has the aliases 'age' and 'oldest'.

`--group-directories-first`
: list directories before other files.

`-D`, `--only-dirs`
: list only directories.

`-I`, `--ignore-glob=GLOBS`
: glob patterns (pipe-separated) of files to ignore.


LONG VIEW OPTIONS
=================

These options are available when running with `--long` (`-l`):

`-b`, `--binary`
: list file sizes with binary prefixes.

`-B`, `--bytes`
: list file sizes in bytes, without any prefixes.

`-g`, `--group`
: list each file's group.

`-n`, `--numeric`
: list numeric user and group IDs.

`-h`, `--header`
: add a header row to each column.

`-i`, `--inode`
: list each file's inode number.

`-H`, `--links`
: list each file's number of hard links.

`-m`, `--modified`
: use the modified timestamp field.

`--changed`
: use the changed timestamp field.

`-S`, `--blocks`
: show number of file system blocks.

`-t`, `--time=WORD`
: which timestamp field to list.
Valid timestamp fields are 'modified', 'changed', 'accessed', and 'created'.

`-u`, `--accessed`
: use the accessed timestamp field.

`-U`, `--created`
: use the created timestamp field.

`--time-style=STYLE`
: how to format timestamps.
Valid timestamp styles are 'default', 'iso', 'long-iso', and 'full-iso'.

`--no-permissions`
: suppress the permissions field.

`--no-filesize`
: suppress the filesize field.

`--no-user`
: suppress the user field.

`--no-time`
: suppress the time field.

`--octal-permissions`
: list each file's permission in octal format.

`--git`  [if exa was built with git support]
: List each file's Git status, if tracked.

This adds a two-character column indicating the staged and unstaged statuses respectively. The status character can be '`-`' for not modified, '`M`' for a modified file, '`N`' for a new file, '`D`' for deleted, '`R`' for renamed, '`T`' for type-change, '`I`' for ignored, and '`U`' for conflicted.

Directories will be shown to have the status of their contents, which is how 'deleted' is possible: if a directory contains a file that has a certain status, it will be shown to have that status.

`-@`, `--extended`
: List each file's extended attributes and sizes.


ENVIRONMENT VARIABLES
=====================

exa responds to the following environment variables:

## `COLUMNS`

Overrides the width of the terminal, in characters.

For example, '`COLUMNS=80 exa`' will show a grid view with a maximum width of 80 characters.

This option won't do anything when exa's output doesn't wrap, such as when using the `--long` view.

## `EXA_STRICT`

Enables _strict mode_, which will make exa error when two command-line options are incompatible.

Usually, options can override each other going right-to-left on the command line, so that exa can be given aliases: creating an alias '`exa=exa --sort=ext`' then running '`exa --sort=size`' with that alias will run '`exa --sort=ext --sort=size`', and the sorting specified by the user will override the sorting specified by the alias.

In strict mode, the two options will not co-operate, and exa will error.

This option is intended for use with automated scripts and other situations where you want to be certain you're typing in the right command.

## `EXA_GRID_ROWS`

Limits the grid-details view ('`exa --grid --long`') so it's only activated when at least the given number of rows of output would be generated.

With widescreen displays, it's possible for the grid to look very wide and sparse, on just one or two lines with none of the columns lining up.
By specifying a minimum number of rows, you can only use the view if it's going to be worth using.

## `EXA_ICON_SPACING`

Specifies the number of spaces to print between an icon (see the '`--icons`' option) and its file name.

Different terminals display icons differently, as they usually take up more than one character width on screen, so there's no "standard" number of spaces that exa can use to separate an icon from text. One space may place the icon too close to the text, and two spaces may place it too far away. So the choice is left up to the user to configure depending on their terminal emulator.

## `NO_COLOR`

Disables colours in the output (regardless of its value). Can be overridden by `--color` option.

See `https://no-color.org/` for details.

## `LS_COLORS`, `EXA_COLORS`

Specifies the colour scheme used to highlight files based on their name and kind, as well as highlighting metadata and parts of the UI.

For more information on the format of these environment variables, see the `exa_colors(5)` manual page.


EXIT STATUSES
=============

0
: If everything goes OK.

1
: If there was an I/O error during operation.

3
: If there was a problem with the command-line arguments.


AUTHOR
======

exa is maintained by Benjamin 'ogham' Sago and many other contributors.

**Website:** `https://the.exa.website/` \\
**Source code:** `https://github.com/ogham/exa` \\
**Contributors:** `https://github.com/ogham/exa/graphs/contributors`


SEE ALSO
========

- `exa_colors(5)`
