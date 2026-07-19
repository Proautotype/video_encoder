use std::process::Command;

pub struct CommandExecutor;

impl CommandExecutor {
    pub fn run(cmd: &str, args: &[&str]) {
        let output = Command::new(cmd)
            .args(args)
            .output()
            .expect("failed to execute command");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        println!("STDOUT:\n{}", stdout);
        println!("STDERR:\n{}", stderr);
    }

    pub fn runi(cmd: &str, args: &[&str]) -> String {
        let output = Command::new(cmd)
            .args(args)
            .output()
            .expect("failed to execute command");

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        println!("STDOUT:\n{}", stdout);
        println!("STDERR:\n{}", stderr);
        stdout.to_string()
    }
    pub fn runw(command: &str, args: &[&str]) -> std::io::Result<std::process::Output> {
        let output = std::process::Command::new(command).args(args).output()?;

        println!("COMMAND: {}", command);
        println!("ARGS: {:?}", args);

        println!("STDOUT:\n{}", String::from_utf8_lossy(&output.stdout));

        println!("STDERR:\n{}", String::from_utf8_lossy(&output.stderr));

        println!("STATUS: {:?}", output.status);

        Ok(output)
    }
}
