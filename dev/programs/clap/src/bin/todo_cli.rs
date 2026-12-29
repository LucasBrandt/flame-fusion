//! A to-do manager with derived subcommands, driven by scripted invocations.
use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

/// Keep track of things to do
#[derive(Debug, Parser)]
#[command(name = "todo", version = "1.4.0", about, long_about = None, propagate_version = true)]
struct Cli {
    /// Increase logging verbosity (repeatable)
    #[arg(short, long, action = ArgAction::Count, global = true)]
    verbose: u8,
    /// Name of the list to operate on
    #[arg(short, long, default_value = "inbox", value_name = "NAME")]
    list: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Add a task
    #[command(visible_alias = "a")]
    Add(AddArgs),
    /// Mark tasks as finished
    Done {
        /// Task numbers
        #[arg(required = true, value_parser = clap::value_parser!(u32).range(1..))]
        ids: Vec<u32>,
    },
    /// Show tasks
    Show {
        #[arg(long, value_enum, default_value_t = Order::Priority)]
        order: Order,
        /// Include finished tasks
        #[arg(long)]
        all: bool,
    },
}

#[derive(Debug, Args)]
struct AddArgs {
    /// What needs doing
    title: String,
    /// Priority level
    #[arg(short, long, value_enum)]
    priority: Option<Priority>,
    /// Labels, separated by commas
    #[arg(short, long = "tag", value_delimiter = ',')]
    tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Priority {
    Low,
    /// The usual
    Normal,
    #[value(alias = "urgent")]
    High,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Order {
    Priority,
    Title,
    AddedFirst,
}

#[derive(Debug)]
struct Task { title: String, priority: Priority, tags: Vec<String>, done: bool }

fn run(cli: Cli, tasks: &mut Vec<Task>) -> Result<(), String> {
    if cli.verbose > 0 {
        println!("  [v{}] list={} {:?}", cli.verbose, cli.list, cli.command);
    }
    match cli.command {
        Command::Add(AddArgs { title, priority, tags }) => {
            tasks.push(Task { title, priority: priority.unwrap_or(Priority::Normal), tags, done: false });
            println!("  added #{}", tasks.len());
        }
        Command::Done { ids } => {
            for id in ids {
                let task = tasks.get_mut(id as usize - 1).ok_or(format!("no task #{id}"))?;
                task.done = true;
                println!("  finished {:?}", task.title);
            }
        }
        Command::Show { order, all } => {
            let mut rows: Vec<_> = tasks.iter().enumerate().filter(|(_, t)| all || !t.done).collect();
            match order {
                Order::Priority => rows.sort_by(|a, b| b.1.priority.cmp(&a.1.priority)),
                Order::Title => rows.sort_by_key(|(_, t)| &t.title),
                Order::AddedFirst => {}
            }
            for (i, t) in rows {
                println!("  {}{} {:<14}{:?} {}", if t.done { "x" } else { " " }, i + 1, t.title, t.priority, t.tags.join("/"));
            }
        }
    }
    Ok(())
}

fn main() {
    let mut tasks = Vec::new();
    for line in [
        "add milk -t shop,food", "a -vv taxes --priority urgent", "--list work add report --tag=q3 --tag q4 -p low", "show", "done 1 3",
        "show --all --order title -v", "done 9", "done 0", "done", "add", "add x -p medium", "shwo", "show --order", "add a b", "--help", "help add", "done --version", "",
    ] {
        println!("$ todo {line}");
        match Cli::try_parse_from(std::iter::once("todo").chain(line.split_whitespace())) {
            Ok(cli) => run(cli, &mut tasks).unwrap_or_else(|e| println!("  failed: {e}")),
            Err(e) => println!("({:?}, exit {}, stderr {})\n{e}", e.kind(), e.exit_code(), e.use_stderr()),
        }
    }
}
