//# clap_builder = "4"
use clap_builder::{Arg, ArgAction, Command};
fn main() {
    let cmd = Command::new("prog").version("1.2").about("Does things")
        .arg(Arg::new("name").short('n').long("name").required(true).help("who"))
        .arg(Arg::new("v").short('v').action(ArgAction::Count))
        .subcommand(Command::new("sub").about("other"));
    let m = cmd.clone().try_get_matches_from(["prog", "-vv", "--name", "x", "sub"]).unwrap();
    println!("{:?} {} {:?}", m.get_one::<String>("name"), m.get_count("v"), m.subcommand_name());
    println!("{}", cmd.clone().try_get_matches_from(["prog"]).unwrap_err());
    println!("{}", cmd.clone().try_get_matches_from(["prog", "--nam", "x"]).unwrap_err());
    println!("{}", cmd.clone().render_help());
}
