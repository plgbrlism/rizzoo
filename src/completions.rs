use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clap::CommandFactory;
use clap_complete::generate;

use crate::cli::{Cli, CompletionShell};
use crate::error::LRatio;

pub fn generate_script(shell: CompletionShell) -> Result<Vec<u8>, LRatio> {
    let mut cmd = Cli::command();
    let mut buf = Vec::new();
    match shell {
        CompletionShell::Bash => generate(
            clap_complete::aot::Shell::Bash,
            &mut cmd,
            "rizzoo",
            &mut buf,
        ),
        CompletionShell::Zsh => {
            generate(clap_complete::aot::Shell::Zsh, &mut cmd, "rizzoo", &mut buf)
        }
        CompletionShell::Fish => generate(
            clap_complete::aot::Shell::Fish,
            &mut cmd,
            "rizzoo",
            &mut buf,
        ),
        CompletionShell::PowerShell => generate(
            clap_complete::aot::Shell::PowerShell,
            &mut cmd,
            "rizzoo",
            &mut buf,
        ),
        CompletionShell::Elvish => generate(
            clap_complete::aot::Shell::Elvish,
            &mut cmd,
            "rizzoo",
            &mut buf,
        ),
        CompletionShell::Nushell => {
            generate(clap_complete_nushell::Nushell, &mut cmd, "rizzoo", &mut buf)
        }
    }
    Ok(buf)
}

pub fn run(shell: CompletionShell, out: Option<&Path>) -> Result<(), LRatio> {
    let script = generate_script(shell)?;
    if let Some(path) = out {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, &script)?;
    } else {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&script)?;
        stdout.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHELLS: [CompletionShell; 6] = [
        CompletionShell::Bash,
        CompletionShell::Zsh,
        CompletionShell::Fish,
        CompletionShell::PowerShell,
        CompletionShell::Elvish,
        CompletionShell::Nushell,
    ];

    #[test]
    fn generates_non_empty_script_for_every_shell() {
        for shell in SHELLS {
            let script = generate_script(shell).unwrap();
            let text = String::from_utf8(script).unwrap();
            assert!(text.contains("rizzoo"), "{shell:?} missing command name");
            assert!(text.contains("output-only"), "{shell:?} missing long flag");
            assert!(
                text.contains("completions"),
                "{shell:?} missing completions subcommand"
            );
        }
    }

    #[test]
    fn shell_specific_markers() {
        let bash = String::from_utf8(generate_script(CompletionShell::Bash).unwrap()).unwrap();
        assert!(bash.contains("_rizzoo"));
        let zsh = String::from_utf8(generate_script(CompletionShell::Zsh).unwrap()).unwrap();
        assert!(zsh.contains("#compdef rizzoo"));
        let fish = String::from_utf8(generate_script(CompletionShell::Fish).unwrap()).unwrap();
        assert!(fish.contains("complete -c rizzoo"));
        let ps = String::from_utf8(generate_script(CompletionShell::PowerShell).unwrap()).unwrap();
        assert!(ps.contains("Register-ArgumentCompleter"));
        let nushell =
            String::from_utf8(generate_script(CompletionShell::Nushell).unwrap()).unwrap();
        assert!(nushell.contains("extern rizzoo"));
    }

    #[test]
    fn out_writes_utf8_and_creates_parent_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let fish = tmp.path().join("nested").join("rizzoo.fish");
        run(CompletionShell::Fish, Some(&fish)).unwrap();
        let text = fs::read_to_string(fish).unwrap();
        assert!(text.contains("complete -c rizzoo"));

        let zsh = tmp.path().join("nested").join("_rizzoo");
        run(CompletionShell::Zsh, Some(&zsh)).unwrap();
        let text = fs::read_to_string(zsh).unwrap();
        assert!(text.contains("#compdef rizzoo"));
    }
}
