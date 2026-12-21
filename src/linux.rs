use std::{io, path::Path, process::Command};

pub fn verify(root: &Path, files: &[String]) -> io::Result<()> {
    for relative in files
        .iter()
        .filter(|path| path.contains(".so") || path.starts_with("bin/"))
    {
        let path = root.join(relative);
        let readelf = Command::new("readelf").args(["-d"]).arg(&path).output()?;
        if !readelf.status.success() {
            return Err(io::Error::other(format!(
                "readelf rejected packaged ELF {relative}: {}",
                String::from_utf8_lossy(&readelf.stderr).trim()
            )));
        }
        let dynamic = String::from_utf8_lossy(&readelf.stdout);
        if dynamic.lines().any(|line| {
            (line.contains("RUNPATH") || line.contains("RPATH")) && !line.contains("$ORIGIN")
        }) {
            return Err(io::Error::other(format!(
                "packaged ELF has a non-relative RUNPATH or RPATH: {relative}"
            )));
        }
        let ldd = Command::new("ldd").arg(&path).output()?;
        let output = String::from_utf8_lossy(&ldd.stdout);
        if output
            .lines()
            .any(|line| line.contains("=> not found") || line.trim() == "not found")
        {
            return Err(io::Error::other(format!(
                "packaged ELF has an unresolved dependency: {relative}"
            )));
        }
        if !ldd.status.success() {
            return Err(io::Error::other(format!(
                "ldd rejected packaged ELF {relative}: {}",
                String::from_utf8_lossy(&ldd.stderr).trim()
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn verifies_a_system_elf_without_a_missing_dependency() {
        super::verify(std::path::Path::new("/"), &["usr/bin/true".to_owned()])
            .expect("system ELF should pass readelf and ldd");
    }
}
