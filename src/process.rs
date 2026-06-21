#[derive(Clone, Debug)]
pub struct ProcessRow {
    pub pid: String,
    pub pid_u32: u32,
    pub name: String,
    pub cpu: f32,
    pub memory_bytes: u64,
    pub exe_path: String,
}
