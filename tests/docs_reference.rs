//! `docs/reference/` is the command reference the usage docs link to: one page
//! per top-level command, rendered from the clap tree that prints `--help`, so
//! every flag is documented once, in its `///` comment. This test fails when
//! the pages and the tree drift. Regenerate with
//! `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`.

use clap::{Arg, ArgAction, Command};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/reference");
const HEADER: &str = "<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:\n     \
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->\n\n";
/// A synopsis line breaks before the token that would cross this column.
const WIDTH: usize = 80;

fn is_builtin(arg: &Arg) -> bool {
    matches!(
        arg.get_action(),
        ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version
    )
}

fn takes_value(arg: &Arg) -> bool {
    matches!(arg.get_action(), ArgAction::Set | ArgAction::Append)
}

fn repeats(arg: &Arg) -> bool {
    matches!(arg.get_action(), ArgAction::Append | ArgAction::Count)
}

/// A command's own arguments: clap propagates the globals onto every node, and
/// they are documented once, on the index page.
fn own_args(cmd: &Command) -> Vec<&Arg> {
    cmd.get_arguments()
        .filter(|a| !a.is_hide_set() && !is_builtin(a) && !a.is_global_set())
        .collect()
}

fn children(cmd: &Command) -> Vec<&Command> {
    cmd.get_subcommands()
        .filter(|sc| sc.get_name() != "help" && !sc.is_hide_set())
        .collect()
}

fn value_name(arg: &Arg) -> String {
    arg.get_value_names()
        .map(|names| {
            names
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_else(|| arg.get_id().as_str().to_uppercase())
}

/// `--query QUERY`, `-d`, or `TABLE`: the argument as it is typed.
fn spelled(arg: &Arg) -> String {
    if arg.is_positional() {
        return value_name(arg);
    }
    let name = match (arg.get_long(), arg.get_short()) {
        (Some(long), _) => format!("--{long}"),
        (None, Some(short)) => format!("-{short}"),
        (None, None) => arg.get_id().to_string(),
    };
    if !takes_value(arg) {
        return name;
    }
    let optional_value = arg.get_num_args().is_some_and(|n| n.min_values() == 0);
    if optional_value {
        format!("{name} [{}]", value_name(arg))
    } else {
        format!("{name} {}", value_name(arg))
    }
}

/// One synopsis token: brackets mark it optional, `...` marks it repeatable.
fn token(arg: &Arg, required: bool) -> String {
    let mut text = spelled(arg);
    if repeats(arg) {
        text.push_str(" ...");
    }
    if arg.is_positional() && arg.is_last_set() {
        text = format!("-- {text}");
    }
    if required { text } else { format!("[{text}]") }
}

/// Every pair of arguments that cannot be combined. clap records a conflict on
/// the argument that declared it, so the relation is made symmetric here.
fn conflicts(cmd: &Command, args: &[&Arg]) -> BTreeSet<(String, String)> {
    let mut pairs = BTreeSet::new();
    for arg in args {
        for other in cmd.get_arg_conflicts_with(arg) {
            let (a, b) = (arg.get_id().to_string(), other.get_id().to_string());
            pairs.insert((a.clone(), b.clone()));
            pairs.insert((b, a));
        }
    }
    pairs
}

fn synopsis(path: &str, cmd: &Command) -> String {
    let args = own_args(cmd);
    let pairs = conflicts(cmd, &args);
    let mut tokens = vec![path.to_string()];
    for arg in args
        .iter()
        .filter(|a| a.is_positional() && !a.is_last_set())
    {
        tokens.push(token(arg, arg.is_required_set()));
    }

    let working: Vec<&Arg> = args
        .iter()
        .copied()
        .filter(|a| !a.is_positional() && a.get_help_heading().is_none())
        .collect();
    let mut placed = BTreeSet::new();
    for arg in &working {
        let id = arg.get_id().to_string();
        if placed.contains(&id) {
            continue;
        }
        // Flags that all exclude one another are written as one choice.
        let rivals: Vec<&Arg> = working
            .iter()
            .copied()
            .filter(|b| pairs.contains(&(id.clone(), b.get_id().to_string())))
            .collect();
        let clique = !rivals.is_empty()
            && rivals.iter().all(|b| !placed.contains(b.get_id().as_str()))
            && rivals.iter().all(|b| {
                rivals.iter().all(|c| {
                    b.get_id() == c.get_id()
                        || pairs.contains(&(b.get_id().to_string(), c.get_id().to_string()))
                })
            });
        if clique {
            let mut choice = vec![token(arg, true)];
            choice.extend(rivals.iter().map(|b| token(b, true)));
            let required = arg.is_required_set();
            let (open, close) = if required { ("{", "}") } else { ("[", "]") };
            tokens.push(format!("{open}{}{close}", choice.join(" | ")));
            placed.insert(id);
            placed.extend(rivals.iter().map(|b| b.get_id().to_string()));
        } else {
            tokens.push(token(arg, arg.is_required_set()));
            placed.insert(id);
        }
    }
    if args
        .iter()
        .any(|a| !a.is_positional() && a.get_help_heading().is_some())
    {
        tokens.push("[ADVANCED_FLAG ...]".to_string());
    }
    tokens.push("[GLOBAL_FLAG ...]".to_string());
    // Whatever follows `--` is not parsed as flags, so it closes the line.
    for arg in args.iter().filter(|a| a.is_positional() && a.is_last_set()) {
        tokens.push(token(arg, arg.is_required_set()));
    }
    wrap(&tokens)
}

/// Break before the token that would cross `WIDTH`; every line but the last
/// ends in the continuation character and later lines indent four spaces.
fn wrap(tokens: &[String]) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for tok in tokens {
        let indent = if lines.is_empty() { 0 } else { 4 };
        // Two columns are held back for the ` \` a continued line ends in.
        if !line.is_empty() && indent + line.len() + 1 + tok.len() + 2 > WIDTH {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(tok);
    }
    lines.push(line);
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if i == 0 {
                l.clone()
            } else {
                format!("    {l}")
            }
        })
        .collect::<Vec<_>>()
        .join(" \\\n")
}

/// Help text is plain prose: escape what Markdown would read as markup, but
/// leave code spans alone.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    for ch in text.chars() {
        match ch {
            '`' => {
                in_code = !in_code;
                out.push(ch);
            }
            '<' | '*' if !in_code => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// A list of descriptions mixes sentences and noun phrases, so each one ends
/// in punctuation.
fn punctuate(text: &str) -> String {
    let text = text.trim_end();
    if text.is_empty() || text.ends_with(['.', '?', '!', ':']) {
        text.to_string()
    } else {
        format!("{text}.")
    }
}

/// The long help when there is one, as paragraphs.
fn paragraphs(short: Option<String>, long: Option<String>) -> Vec<String> {
    long.or(short)
        .unwrap_or_default()
        .split("\n\n")
        .map(|p| p.trim_matches('\n').trim_end())
        .filter(|p| !p.is_empty())
        .map(|p| {
            // Indented lines are laid out by hand (an EXAMPLES block): keep
            // them verbatim rather than reflowing them as prose.
            if p.lines().any(|l| l.starts_with(' ')) {
                format!("```text\n{p}\n```")
            } else {
                punctuate(&escape(p.trim()))
            }
        })
        .collect()
}

fn code_list(items: &[String]) -> String {
    items
        .iter()
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One list item: the argument, its help, then its aliases, values, default
/// and the flags it excludes.
fn describe(cmd: &Command, arg: &Arg, pairs: &BTreeSet<(String, String)>) -> String {
    let mut names = vec![format!("`{}`", spelled(arg))];
    if let (Some(_), Some(short)) = (arg.get_long(), arg.get_short()) {
        names.push(format!("`-{short}`"));
    }
    let mut paras = paragraphs(
        arg.get_help().map(ToString::to_string),
        arg.get_long_help().map(ToString::to_string),
    );
    if paras.is_empty() {
        paras.push(String::new());
    }

    let mut facts = Vec::new();
    let aliases: Vec<String> = arg
        .get_all_aliases()
        .unwrap_or_default()
        .iter()
        .map(|a| format!("--{a}"))
        .collect();
    if !aliases.is_empty() {
        facts.push(format!("Also spelled {}.", code_list(&aliases)));
    }
    let values = if takes_value(arg) && !arg.is_hide_possible_values_set() {
        arg.get_possible_values()
    } else {
        Vec::new()
    };
    let described = values.iter().any(|v| v.get_help().is_some());
    if !values.is_empty() && !described {
        let names: Vec<String> = values.iter().map(|v| v.get_name().to_string()).collect();
        facts.push(format!("Values: {}.", code_list(&names)));
    }
    let defaults: Vec<String> = arg
        .get_default_values()
        .iter()
        .map(|v| v.to_string_lossy().into_owned())
        .collect();
    if takes_value(arg) && !defaults.is_empty() && !arg.is_hide_default_value_set() {
        facts.push(format!("Default: {}.", code_list(&defaults)));
    }
    let id = arg.get_id().to_string();
    let excluded: Vec<String> = cmd
        .get_arguments()
        .filter(|b| pairs.contains(&(id.clone(), b.get_id().to_string())))
        .map(|b| spelled(b).split(' ').next().unwrap_or_default().to_string())
        .collect();
    if !excluded.is_empty() {
        facts.push(format!("Can't be combined with {}.", code_list(&excluded)));
    }
    if !facts.is_empty() {
        let first = &mut paras[0];
        if !first.is_empty() {
            first.push(' ');
        }
        first.push_str(&facts.join(" "));
    }

    let mut out = format!(
        "- {}: {}\n",
        names.join(", "),
        paras[0].replace('\n', "\n  ")
    );
    for para in &paras[1..] {
        out.push_str(&format!("\n  {}\n", para.replace('\n', "\n  ")));
    }
    if described {
        out.push('\n');
        for value in &values {
            let help = value
                .get_help()
                .map(|h| format!(": {}", punctuate(&escape(&h.to_string()))))
                .unwrap_or_default();
            out.push_str(&format!("  - `{}`{help}\n", value.get_name()));
        }
    }
    out
}

fn arg_list(
    title: &str,
    cmd: &Command,
    args: &[&Arg],
    pairs: &BTreeSet<(String, String)>,
) -> String {
    if args.is_empty() {
        return String::new();
    }
    let items: String = args.iter().map(|a| describe(cmd, a, pairs)).collect();
    format!("**{title}**\n\n{items}\n")
}

fn anchor(path: &str) -> String {
    path.replace(' ', "-")
}

/// One command: description, synopsis and arguments when it can be run, then
/// its subcommands, each under a heading that names the full path.
fn section(path: &str, cmd: &Command, level: usize, out: &mut String) {
    out.push_str(&format!("{} {path}\n\n", "#".repeat(level)));
    let about = paragraphs(
        cmd.get_about().map(ToString::to_string),
        cmd.get_long_about().map(ToString::to_string),
    );
    for para in &about {
        out.push_str(&format!("{para}\n\n"));
    }

    let args = own_args(cmd);
    let subs = children(cmd);
    if !args.is_empty() || subs.is_empty() {
        out.push_str(&format!("```text\n{}\n```\n\n", synopsis(path, cmd)));
        // A required group that admits several members cannot be drawn in the
        // synopsis as a single choice, so it is stated.
        for group in cmd.get_groups().filter(|g| g.is_required_set()) {
            let members: Vec<String> = group
                .get_args()
                .filter_map(|id| args.iter().find(|a| a.get_id() == id))
                .map(|a| spelled(a).split(' ').next().unwrap_or_default().to_string())
                .collect();
            if members.len() > 1 {
                out.push_str(&format!(
                    "At least one of {} is required.\n\n",
                    code_list(&members)
                ));
            }
        }
        let pairs = conflicts(cmd, &args);
        let pick = |want: fn(&Arg) -> bool| -> Vec<&Arg> {
            args.iter().copied().filter(|a| want(a)).collect()
        };
        out.push_str(&arg_list(
            "Arguments",
            cmd,
            &pick(|a| a.is_positional()),
            &pairs,
        ));
        out.push_str(&arg_list(
            "Flags",
            cmd,
            &pick(|a| !a.is_positional() && a.get_help_heading().is_none()),
            &pairs,
        ));
        out.push_str(&arg_list(
            "Advanced flags",
            cmd,
            &pick(|a| !a.is_positional() && a.get_help_heading().is_some()),
            &pairs,
        ));
        if let Some(extra) = cmd.get_after_long_help().or(cmd.get_after_help()) {
            out.push_str(&format!("```text\n{extra}\n```\n\n"));
        }
    }
    if !subs.is_empty() {
        out.push_str("**Commands**\n\n");
        for sub in &subs {
            let child = format!("{path} {}", sub.get_name());
            let about = sub.get_about().map(ToString::to_string).unwrap_or_default();
            out.push_str(&format!(
                "- [`{child}`](#{}): {}\n",
                anchor(&child),
                punctuate(&escape(&about))
            ));
        }
        out.push('\n');
        for sub in &subs {
            section(&format!("{path} {}", sub.get_name()), sub, 2, out);
        }
    }
}

fn page(cmd: &Command) -> String {
    let mut out = String::from(HEADER);
    section(&format!("sn {}", cmd.get_name()), cmd, 1, &mut out);
    out.push_str(
        "Every command also takes the [global flags](README.md#global-flags). \
         The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).\n",
    );
    out
}

fn index(root: &Command) -> String {
    let mut out = String::from(HEADER);
    out.push_str(
        "# Command reference\n\n\
         Every `sn` command, argument and flag, as `--help` prints them. For task-oriented\n\
         examples, see the [usage guide](../usage.md).\n\n\
         ## Commands\n\n\
         | Command | Description |\n|---|---|\n",
    );
    for sub in children(root) {
        let about = sub.get_about().map(ToString::to_string).unwrap_or_default();
        out.push_str(&format!(
            "| [`sn {name}`]({name}.md) | {} |\n",
            escape(&about).replace('|', "\\|"),
            name = sub.get_name(),
        ));
    }
    out.push_str("\n## Global flags\n\nEvery command takes these flags, before or after the command name.\n\n");
    let globals: Vec<&Arg> = root
        .get_arguments()
        .filter(|a| !a.is_hide_set() && !is_builtin(a) && a.is_global_set())
        .collect();
    let pairs = conflicts(root, &globals);
    for arg in &globals {
        out.push_str(&describe(root, arg, &pairs));
    }
    out.push_str(
        "\n## Syntax notation\n\n\
         A synopsis shows how a command is typed. It isn't meant to be copied as is.\n\n\
         - `UPPERCASE`: a placeholder for a value that you supply\n\
         - `[ ]`: an optional argument\n\
         - `{ }` and `|`: mutually exclusive arguments, of which you choose one\n\
         - `...`: an argument that can repeat\n\
         - `ADVANCED_FLAG`: any flag listed under the command's advanced flags\n\
         - `GLOBAL_FLAG`: any of the [global flags](#global-flags)\n",
    );
    out
}

fn render() -> BTreeMap<String, String> {
    // `build()` fills in value names, actions and defaults, as it does for
    // `--help` and `sn introspect`.
    let mut root = sn::cli::command();
    root.build();
    let mut pages = BTreeMap::new();
    pages.insert("README.md".to_string(), index(&root));
    for sub in children(&root) {
        pages.insert(format!("{}.md", sub.get_name()), page(sub));
    }
    pages
}

fn on_disk() -> BTreeMap<String, String> {
    let mut pages = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(DIR) else {
        return pages;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            // A Windows checkout may hold the file with CRLF line endings
            // (core.autocrlf); the content is what has to match.
            let text = std::fs::read_to_string(entry.path())
                .unwrap_or_default()
                .replace("\r\n", "\n");
            pages.insert(name, text);
        }
    }
    pages
}

#[test]
fn docs_reference_matches_the_command_tree() {
    let expected = render();

    if std::env::var_os("UPDATE_DOCS_REFERENCE").is_some() {
        std::fs::create_dir_all(DIR).unwrap();
        // A page whose command was removed or renamed goes with it.
        for name in on_disk().keys().filter(|n| !expected.contains_key(*n)) {
            std::fs::remove_file(Path::new(DIR).join(name)).unwrap();
        }
        for (name, text) in &expected {
            std::fs::write(Path::new(DIR).join(name), text).unwrap();
        }
        return;
    }
    let actual = on_disk();
    let stale: Vec<&String> = expected
        .iter()
        .filter(|(name, text)| actual.get(*name) != Some(*text))
        .map(|(name, _)| name)
        .chain(actual.keys().filter(|n| !expected.contains_key(*n)))
        .collect();
    assert!(
        stale.is_empty(),
        "docs/reference is out of date with the command tree ({stale:?}); regenerate it with \
         `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`"
    );
}
