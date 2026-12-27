use std::{path::PathBuf, sync::LazyLock};

use anyhow::Context;
use typst::{
    Library, LibraryExt,
    diag::FileResult,
    foundations::{Bytes, Datetime, Duration},
    syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
};
use typst_kit::{files::FileStore, fonts::FontStore};

use crate::source;

#[allow(dead_code)]
fn exe_dir() -> anyhow::Result<PathBuf> {
    let exe_path: PathBuf = std::env::current_exe()?;
    let parent: PathBuf = exe_path
        .parent()
        .with_context(|| format!("failed to get parent of {}", exe_path.display()))?
        .to_owned();
    Ok(parent)
}

pub struct World {
    library: LazyHash<Library>,
    fonts: FontStore,
    files: FileStore<FileLoader>,
}

impl World {
    pub fn new() -> Self {
        let library = Library::default();
        let mut fonts = FontStore::new();
        // fonts.extend(typst_kit::fonts::scan(exe_dir().unwrap().as_path()));
        // fonts.extend(typst_kit::fonts::scan(
        //     std::env::current_dir().unwrap().as_path(),
        // ));
        fonts.extend(typst_kit::fonts::embedded());
        // fonts.extend(typst_kit::fonts::system());
        // dbg!(fonts.book());
        // dbg!(fonts.font(0));
        let files = FileStore::new(FileLoader::new());
        Self {
            library: LazyHash::new(library),
            fonts,
            files,
        }
    }
}

impl typst::World for World {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.files.loader().main
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        self.files.source(id)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.file(id)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        typst_kit::datetime::Time::system().today(offset)
    }
}

static IN_MEMORY_FILE_ID: LazyLock<FileId> = LazyLock::new(|| {
    FileId::unique(RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new("<in-memory>").unwrap(),
    ))
});

pub struct FileLoader {
    main: FileId,
}

impl FileLoader {
    pub fn new() -> Self {
        let main = *IN_MEMORY_FILE_ID;

        Self { main }
    }
}

impl typst_kit::files::FileLoader for FileLoader {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        if id == *IN_MEMORY_FILE_ID {
            Ok(Bytes::new(source::SOURCE.clone()))
        } else {
            Ok(Bytes::new([]))
        }
    }
}
