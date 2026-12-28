use anyhow::{Context, Result};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use super::{
    BACKUP_SUFFIX, EXE_NAME, NEW_SUFFIX, remove_empty_folders, remove_file, remove_leftovers,
    retry, temp_path,
};

/// The new executable, copied next to its final place but not used yet. Dropping it undoes the copy.
pub struct Staged {
    location: PathBuf,
    file: PathBuf,
    created_folders: Vec<PathBuf>,
}

impl Staged {
    pub fn copy(source: &Path, location: &Path, report: &dyn Fn(f32)) -> Result<Self> {
        let created_folders = location
            .ancestors()
            .take_while(|folder| !folder.exists())
            .map(Path::to_path_buf)
            .collect();
        let staged = Self {
            location: location.to_path_buf(),
            file: temp_path(location, NEW_SUFFIX),
            created_folders,
        };

        fs::create_dir_all(location)?;
        remove_leftovers(location);
        copy_file(source, &staged.file, report)?;
        Ok(staged)
    }

    pub fn commit(mut self) -> Result<Placed> {
        let exe = self.location.join(EXE_NAME);
        let backup = if exe.exists() {
            let backup = temp_path(&self.location, BACKUP_SUFFIX);
            retry(|| fs::rename(&exe, &backup)).context("could not move the old version aside")?;
            Some(backup)
        } else {
            None
        };

        let placed = Placed {
            exe,
            backup,
            created_folders: std::mem::take(&mut self.created_folders),
        };
        if let Err(err) = retry(|| fs::rename(&self.file, &placed.exe)) {
            placed.roll_back();
            return Err(err).context("could not move the new version into place");
        }
        Ok(placed)
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if self.file.exists()
            && let Err(err) = fs::remove_file(&self.file)
        {
            log::warn!("Could not remove {}: {err}", self.file.display());
        }
        remove_empty_folders(&self.created_folders);
    }
}

/// The new executable in its final place, with the one it replaced kept beside it.
#[must_use]
pub struct Placed {
    exe: PathBuf,
    backup: Option<PathBuf>,
    created_folders: Vec<PathBuf>,
}

impl Placed {
    /// Drops the old executable for good.
    pub fn finish(self) {
        if let Some(backup) = &self.backup
            && let Err(err) = fs::remove_file(backup)
        {
            // Another user may still be running it. The next update tries again.
            log::warn!("Could not remove {}: {err}", backup.display());
        }
    }

    pub fn roll_back(self) {
        let restored = match &self.backup {
            Some(backup) => retry(|| fs::rename(backup, &self.exe)),
            None => retry(|| remove_file(&self.exe)),
        };
        if let Err(err) = restored {
            log::error!(
                "Could not undo the changes to {}: {err}",
                self.exe.display()
            );
        }
        remove_empty_folders(&self.created_folders);
    }
}

fn copy_file(source: &Path, target: &Path, report: &dyn Fn(f32)) -> io::Result<()> {
    let mut source = File::open(source)?;
    let total = source.metadata()?.len().max(1);
    // Never opens an existing file, which could be a link to somewhere else.
    let mut target = File::create_new(target)?;

    let mut buffer = vec![0; 1024 * 1024];
    let mut copied = 0;
    loop {
        let read = source.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        target.write_all(&buffer[..read])?;
        copied += read as u64;
        report(copied as f32 / total as f32);
    }
    target.sync_all()
}
