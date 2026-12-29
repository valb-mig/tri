use std::env;
use std::fs::{self, DirEntry, Metadata};
use std::io;
use std::os::windows::fs::MetadataExt as _;
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

use sysinfo::{Disks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tri_core::port::Program;
use tri_core::tree;
use winapi_util::{Handle, console::Console, file};

use super::{APART, Facts, Link};

const HIDDEN: u32 = 0x0800_0000;
const GROUP: u32 = 0x0000_0200;
const CLUSTER: u64 = 4096;
const HEAVY: u64 = 64 << 10;
const SYSTEM: [&str; 9] = [
    "Windows",
    "Program Files",
    "Program Files (x86)",
    "ProgramData",
    "Users",
    "Recovery",
    "PerfLogs",
    "$Recycle.Bin",
    "System Volume Information",
];

pub fn native(path: &str) -> PathBuf {
    path.replace('/', "\\").into()
}

pub fn real(path: &Path) -> io::Result<PathBuf> {
    dunce::canonicalize(path)
}

pub fn data() -> PathBuf {
    let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    local.unwrap_or_else(|| {
        let home = env::home_dir().unwrap_or_default();
        home.join("AppData").join("Local")
    })
}

pub fn device(_: &Metadata) -> u64 {
    0
}

pub fn facts(entry: &DirEntry, data: &Metadata) -> Facts {
    let bytes = data.file_size();
    let link = (data.is_file() && bytes >= HEAVY)
        .then(|| link(&entry.path()))
        .flatten();
    Facts {
        bytes: bytes.next_multiple_of(CLUSTER),
        link,
    }
}

fn link(path: &Path) -> Option<Link> {
    let data = file::information(Handle::from_path(path).ok()?).ok()?;
    (data.number_of_links() > 1).then(|| Link {
        id: (data.volume_serial_number(), data.file_index()),
        count: data.number_of_links(),
    })
}

pub fn beyond() -> Vec<PathBuf> {
    let disks = Disks::new_with_refreshed_list();
    let folders = disks
        .iter()
        .filter(|disk| !disk.is_removable())
        .filter_map(|disk| fs::read_dir(disk.mount_point()).ok())
        .flat_map(|entries| entries.flatten());
    folders
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| {
            let name = entry.file_name();
            !SYSTEM.iter().any(|known| name.eq_ignore_ascii_case(known))
        })
        .map(|entry| entry.path())
        .collect()
}

pub fn clear(tree: &Path) -> io::Result<()> {
    if tree.exists() { erase(tree) } else { Ok(()) }
}

pub fn erase(folder: &Path) -> io::Result<()> {
    let name = format!(".tri-{}-{}", process::id(), tree::name(folder));
    let aside = folder.with_file_name(name);
    fs::rename(folder, &aside).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("algum programa está usando a pasta ({error})"),
        )
    })?;
    fs::remove_dir_all(&aside).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("sobrou uma parte em {}: {error}", aside.display()),
        )
    })
}

pub fn quiet(command: &mut Command) -> &mut Command {
    command.creation_flags(HIDDEN)
}

pub fn colors() -> bool {
    Console::stdout().is_ok_and(|mut console| console.set_virtual_terminal_processing(true).is_ok())
}

pub fn apart() -> io::Result<()> {
    let own = env::current_exe()?;
    let window = own
        .parent()
        .filter(|folder| folder.ends_with("bin"))
        .and_then(Path::parent)
        .map(|folder| folder.join("tri.exe"))
        .filter(|window| window.is_file());
    Command::new(window.unwrap_or(own))
        .env(APART, "1")
        .current_dir(env::home_dir().unwrap_or_else(env::temp_dir))
        .creation_flags(HIDDEN | GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

pub fn programs() -> Vec<Program> {
    let mut system = System::new();
    let wanted = ProcessRefreshKind::new().with_cwd(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::All, wanted);
    system
        .processes()
        .values()
        .filter(|program| program.pid().as_u32() != process::id())
        .filter_map(|program| {
            Some(Program {
                folder: real(program.cwd()?).ok()?,
                name: Path::new(program.name())
                    .file_stem()?
                    .to_string_lossy()
                    .to_lowercase(),
            })
        })
        .collect()
}
