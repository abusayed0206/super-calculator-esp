//! Files on the memory card: `<id>/guest.bin`, `<id>/skin.bin`, and the saves `<id>/a.sav` and
//! `<id>/b.sav`. `cargo run -p checks --bin card` prepares such a folder on a PC.

use alloc::{format, string::String, vec, vec::Vec};
use block_device_adapters::BufStream;
use block_device_driver::BlockDevice;
use calc_core::saves;
use embassy_futures::block_on;
use embedded_fatfs::{FileSystem, FsOptions, ReadWriteSeek};
use embedded_io_async::{Read, Write};
use embedded_partitions::mbr::Scheme;
use ui::{Skin, Storage};

/// The largest file is the 4 MB image of the TI-89 Titanium.
const LARGEST: usize = 8 << 20;
const SLOTS: [&str; 2] = ["a.sav", "b.sav"];

pub struct Card<D>(pub D);

enum Work<'a> {
    Read,
    Write(&'a [u8]),
}

async fn on_files<IO: ReadWriteSeek>(
    io: IO,
    path: &str,
    work: Work<'_>,
) -> Result<Vec<u8>, String> {
    let error = |e| format!("{path}: {e:?}");
    let files = FileSystem::new(io, FsOptions::new()).await.map_err(error)?;
    let mut data = Vec::new();
    {
        let root = files.root_dir();
        match work {
            Work::Read => {
                let mut file = root.open_file(path).await.map_err(error)?;
                let mut block = vec![0; 32 << 10];
                loop {
                    let n = file.read(&mut block).await.map_err(error)?;
                    if n == 0 {
                        break;
                    }
                    if data.len() + n > LARGEST {
                        return Err(format!("{path}: the file is too large"));
                    }
                    data.extend_from_slice(&block[..n]);
                }
            }
            Work::Write(bytes) => {
                let mut file = root.create_file(path).await.map_err(error)?;
                file.truncate().await.map_err(error)?;
                file.write_all(bytes).await.map_err(error)?;
                file.flush().await.map_err(error)?;
            }
        }
    }
    files.unmount().await.map_err(error)?;
    Ok(data)
}

impl<D: BlockDevice<512>> Card<D> {
    async fn on_volume(&mut self, path: &str, work: Work<'_>) -> Result<Vec<u8>, String> {
        let stream = BufStream::<_, 512>::new(&mut self.0);
        match Scheme::open(stream).await {
            Ok(Scheme::Mbr(mut table)) => {
                let index = table.iter_used().find(|(_, p)| p.is_fat()).map(|(i, _)| i);
                let index = index.ok_or("The card has no FAT partition")?;
                let volume = table.open_partition(index).await;
                on_files(volume.map_err(|e| format!("{e:?}"))?, path, work).await
            }
            Ok(Scheme::Superfloppy(volume)) => on_files(volume, path, work).await,
            Ok(Scheme::Unknown(_)) => Err("Format the memory card as FAT32".into()),
            Err(e) => Err(format!("Memory card: {e:?}")),
        }
    }

    fn read(&mut self, id: &str, name: &str) -> Result<Vec<u8>, String> {
        block_on(self.on_volume(&format!("{id}/{name}"), Work::Read))
    }

    fn slots(&mut self, id: &str) -> [Option<Vec<u8>>; 2] {
        SLOTS.map(|name| self.read(id, name).ok())
    }
}

impl<D: BlockDevice<512>> Storage for Card<D> {
    fn guest(&mut self, id: &str) -> Result<Vec<u8>, String> {
        self.read(id, "guest.bin")
    }

    fn skin(&mut self, id: &str) -> Result<Skin, String> {
        let file = self.read(id, "skin.bin")?;
        Skin::from_bytes(&file).ok_or_else(|| format!("{id}/skin.bin is damaged"))
    }

    fn load(&mut self, id: &str) -> Option<Vec<u8>> {
        let slots = self.slots(id);
        let (newest, ..) = saves::plan([slots[0].as_deref(), slots[1].as_deref()]);
        Some(saves::unpack(slots[newest?].as_deref()?)?.1.to_vec())
    }

    fn save(&mut self, id: &str, data: &[u8]) -> Result<(), String> {
        let slots = self.slots(id);
        let (_, next, sequence) = saves::plan([slots[0].as_deref(), slots[1].as_deref()]);
        let file = saves::pack(sequence, data);
        let path = format!("{id}/{}", SLOTS[next]);
        block_on(self.on_volume(&path, Work::Write(&file))).map(|_| ())
    }
}

/// Stands in for a card that did not start, and says why.
pub struct NoCard(pub String);

impl Storage for NoCard {
    fn guest(&mut self, _: &str) -> Result<Vec<u8>, String> {
        Err(self.0.clone())
    }
    fn skin(&mut self, _: &str) -> Result<Skin, String> {
        Err(self.0.clone())
    }
    fn load(&mut self, _: &str) -> Option<Vec<u8>> {
        None
    }
    fn save(&mut self, _: &str, _: &[u8]) -> Result<(), String> {
        Err(self.0.clone())
    }
}
