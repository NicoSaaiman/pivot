use std::{fs, io};
use std::path::{Path, PathBuf};

fn current_cgroup_path() -> io::Result<String> {
    let contents = fs::read_to_string("/proc/self/cgroup")?;

    let entry = contents
        .lines()
        .find(|line| line.starts_with("0::"))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Unified cgroup v2 entry not found",
            )
        })?;

    Ok(entry[3..].to_string())
}

fn cgroup2_mount_point() -> io::Result<String> {
    let contents = fs::read_to_string("/proc/self/mountinfo")?;

    for line in contents.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();

        let separator = match fields.iter().position(|field| *field == "-") {
            Some(index) => index,
            None => continue,
        };

        if fields.get(separator + 1) == Some(&"cgroup2") {
            let mount_point = fields.get(4).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid cgroup2 mount entry",
                )
            })?;

            return Ok(mount_point.to_string());
        }
    }

    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "cgroup2 mount point not found",
    ))
}

fn current_cgroup_directory() -> io::Result<PathBuf> {
    let mount_point = PathBuf::from(cgroup2_mount_point()?);
    let cgroup_path = current_cgroup_path()?;

    let relative_path = cgroup_path
        .strip_prefix('/')
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Cgroup path is not absolute",
            )
        })?;

    Ok(mount_point.join(relative_path))
}

fn validate_cgroup_directory(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Cgroup directory must be an absolute path",
        ));
    }

    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Cgroup directory does not exist",
        ));
    }

    if !path.join("cgroup.controllers").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "cgroup.controllers not found. directory may not be a cgroup v2 directory",
        ));
    }

    Ok(())
}

fn validate_required_controllers(path: &Path) -> io::Result<()> { 
    let controllers = fs::read_to_string(path.join("cgroup.controllers"))?;

    let available: Vec<&str> = controllers.split_whitespace().collect();

    for required in ["cpu", "memory"] {
        if !available.contains(&required) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("Required cgroup controller not available: {required}"),
            ));
        }
    }

    Ok(())
}

pub fn discover_cgroup_root() -> io::Result<PathBuf> {
    let directory = current_cgroup_directory()?;

    validate_cgroup_directory(&directory)?;
    validate_required_controllers(&directory)?;

    Ok(directory)
}
