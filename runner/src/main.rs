use tokio::process::Command;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let backend = Command::new("cargo")
        .args(["run", "-p", "backend"])
        .spawn()?;

    let frontend = Command::new("cargo")
        .args(["run", "-p", "frontend"])
        .spawn()?;

    let _=tokio::try_join!(backend.wait_with_output(), frontend.wait_with_output())?;
    Ok(())
}


