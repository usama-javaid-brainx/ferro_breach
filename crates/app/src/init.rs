//! `ferrobreach init`: make the permission file.

use std::error::Error;
use std::fs::OpenOptions;
use std::io::{self, BufRead, Write};
use std::path::Path;

use ferrobreach_core::scope::Scope;
use jiff::civil::Date;
use jiff::{ToSpan, ZonedDateTime};

struct Answers {
    owner: String,
    name: String,
    hosts: Vec<String>,
    /// A folder with code, or nothing.
    code: String,
    accounts: Vec<String>,
    /// Empty means every port.
    ports: Vec<u16>,
    expires: Date,
}

pub fn run(path: &Path, lab: bool) -> Result<(), Box<dyn Error>> {
    if path.exists() {
        return Err(already_there(path).into());
    }
    let today = ZonedDateTime::now().date();
    let answers = if lab {
        lab_answers(today)
    } else {
        ask(&mut io::stdin().lock(), &mut io::stdout(), today)?
    };
    let text = write_scope(&answers);
    // Never save a file that the gate itself would refuse.
    Scope::parse(&text)?;
    let text = if lab { text + &lab_code(path) } else { text };

    // create_new fails if the file appeared in the meantime, so it is never replaced.
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => already_there(path),
            _ => format!("I can't write {}: {e}", path.display()),
        })?;
    file.write_all(text.as_bytes())?;
    println!("Created {}", path.display());
    println!("Next: ferrobreach check {}", answers.name);
    Ok(())
}

fn already_there(path: &Path) -> String {
    format!(
        "{} already exists. Change it by hand, so no permission is lost",
        path.display()
    )
}

/// The practice code lies in the folder of this project. Without it, a line
/// about it would stop the gate.
fn lab_code(scope_file: &Path) -> String {
    let here = scope_file.parent().unwrap_or(Path::new("."));
    if !here.join("lab/weak-code").is_dir() || !here.join("lab/safe-code").is_dir() {
        return String::new();
    }
    "\n[[target]]\nname = \"weak-code\"\ncode = [\"lab/weak-code\"]\n\
     \n[[target]]\nname = \"safe-code\"\ncode = [\"lab/safe-code\"]\n"
        .to_string()
}

fn lab_answers(today: Date) -> Answers {
    Answers {
        owner: "Me, for my own practice lab".to_string(),
        name: "my-lab".to_string(),
        hosts: vec!["127.0.0.1".to_string()],
        code: String::new(),
        // The pretend AWS account of moto always has this number.
        accounts: vec!["123456789012".to_string()],
        // The weak app, the safe app and the open Redis of the lab. Nothing else on
        // your computer.
        ports: vec![8081, 8082, 8444, 16379],
        expires: in_days(today, 90),
    }
}

fn ask(
    input: &mut impl BufRead,
    output: &mut impl Write,
    today: Date,
) -> Result<Answers, Box<dyn Error>> {
    let mut question = |text: &str| -> Result<String, Box<dyn Error>> {
        write!(output, "{text} ")?;
        output.flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Err("no answer, so nothing was saved".into());
        }
        Ok(line.trim().to_string())
    };

    let owner = question("Who owns this app and gave you permission?")?;
    if owner.is_empty() {
        return Err("without an owner there is no permission, so nothing was saved".into());
    }
    let name = question("A short name for it, such as my-shop:")?;
    let hosts = question("Hosts, with commas between them, or press Enter for none:")?;
    let code = question("The folder with its code, or press Enter for none:")?;
    let accounts = question("AWS account numbers, or press Enter for none:")?;
    let suggestion = in_days(today, 30);
    let expires = question(&format!(
        "Last day of the permission (press Enter for {suggestion}):"
    ))?;
    let expires = if expires.is_empty() {
        suggestion
    } else {
        expires
            .parse()
            .map_err(|_| "write the date like 2027-03-31")?
    };
    Ok(Answers {
        owner,
        name,
        hosts: split(&hosts),
        code,
        accounts: split(&accounts),
        ports: Vec::new(),
        expires,
    })
}

fn in_days(today: Date, days: i32) -> Date {
    today.checked_add(days.days()).unwrap_or(today)
}

fn split(text: &str) -> Vec<String> {
    text.split(',')
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

fn write_scope(a: &Answers) -> String {
    let ports = if a.ports.is_empty() {
        "# ports = [443]   # without this line, every port may be looked at".to_string()
    } else {
        format!("ports = {:?}", a.ports)
    };
    let code = if a.code.is_empty() {
        "# code = [\"/path/to/my-shop\"]   # the folder with your code\n\
         # images = [\"my-shop:latest\"]   # Docker images on this computer"
            .to_string()
    } else {
        format!("code = [{:?}]", a.code)
    };
    format!(
        "# Your written permission. Ferrobreach tests only what is in this file.\n\
         owner = {owner:?}\n\
         expires = \"{expires}\"\n\
         \n\
         [[target]]\n\
         name = {name:?}\n\
         # look = only look, active = also test attacks, fix = also change settings\n\
         level = \"look\"\n\
         hosts = {hosts:?}\n\
         {ports}\n\
         {code}\n\
         aws_accounts = {accounts:?}\n",
        owner = a.owner,
        expires = a.expires,
        name = a.name,
        hosts = a.hosts,
        accounts = a.accounts,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(text: &str) -> Result<Answers, Box<dyn Error>> {
        let today = "2027-01-01".parse().unwrap();
        ask(&mut text.as_bytes(), &mut Vec::new(), today)
    }

    #[test]
    fn answers_become_a_valid_scope() {
        let a = answer("Ana \"Boss\" Doe\nmy-shop\nshop.example, api.example\n\n\n\n").unwrap();
        assert_eq!(a.expires.to_string(), "2027-01-31");
        let scope = Scope::parse(&write_scope(&a)).unwrap();
        assert_eq!(scope.owner(), "Ana \"Boss\" Doe");
    }

    #[test]
    fn missing_or_wrong_answers_stop() {
        assert!(answer("").is_err());
        assert!(answer("\nx\ny\n\n\n\n").is_err());
        assert!(answer("Ana\nx\na.example\n\n\nsoon\n").is_err());
    }

    #[test]
    fn lab_scope_is_valid() {
        let a = lab_answers("2027-01-01".parse().unwrap());
        assert!(Scope::parse(&write_scope(&a)).is_ok());
    }
}
