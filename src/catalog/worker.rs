//! Shell image providers keep large private caches until process exit. Stream
//! the index out of a short-lived instance, one premultiplied bitmap at a time.
use super::{enumerate, icon, App, Arc, HashMap, HashSet, Icon, MAX_ICON_SIDE};
use std::{
    io::{self, BufReader, BufWriter, Read, Write},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

type Cache = HashMap<String, Arc<Icon>>;

pub(super) fn scan(cached: &Cache) -> io::Result<Vec<App>> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--index-worker")
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;

    // Finish and close the request before reading. The child consumes the full
    // request before writing anything, even for lists larger than a pipe.
    let result = (|| {
        let mut request = BufWriter::new(child.stdin.take().unwrap());
        for id in cached.keys() {
            write_string(&mut request, id)?;
        }
        write_string(&mut request, "")?;
        request.flush()?;
        drop(request);
        receive(BufReader::new(child.stdout.take().unwrap()), cached)
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    let apps = result?;
    if !status.success() {
        return Err(io::Error::other(format!("worker exited with {status}")));
    }
    Ok(apps)
}

pub(super) fn serve() -> windows::core::Result<()> {
    // Incoming IDs are only a cache filter. Resolve all names and icons from
    // the local AppsFolder, never from a path supplied by the caller.
    let mut input = io::stdin().lock().take(8 * 1024 * 1024);
    let mut known = HashSet::new();
    loop {
        let id = read_string(&mut input)?;
        if id.is_empty() {
            break;
        }
        known.insert(id);
    }
    let mut output = BufWriter::new(io::stdout().lock());
    unsafe {
        enumerate(|name, id, item| {
            let picture = if known.contains(&id) {
                None
            } else {
                icon(item)
            };
            send(&mut output, &id, &name, picture.as_ref())?;
            Ok(())
        })?;
    }
    write_string(&mut output, "")?;
    output.flush()?;
    Ok(())
}

// Both directions end with an empty ID. A broken pipe at any earlier point
// must discard the entire result, including any complete preceding entries.
fn write_string(out: &mut impl Write, text: &str) -> io::Result<()> {
    out.write_all(&(text.len() as u32).to_le_bytes())?;
    out.write_all(text.as_bytes())
}

fn read_u32(input: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_string(input: &mut impl Read) -> io::Result<String> {
    let len = read_u32(input)? as usize;
    if len > 128 * 1024 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut bytes = vec![0; len];
    input.read_exact(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData.into())
}

fn send(out: &mut impl Write, id: &str, name: &str, picture: Option<&Icon>) -> io::Result<()> {
    write_string(out, id)?;
    write_string(out, name)?;
    if let Some(icon) = picture {
        out.write_all(&icon.w.to_le_bytes())?;
        out.write_all(&icon.h.to_le_bytes())?;
        out.write_all(&icon.pixels)
    } else {
        out.write_all(&[0; 8])
    }
}

fn receive(mut input: impl Read, cached: &Cache) -> io::Result<Vec<App>> {
    let mut apps = Vec::new();
    loop {
        let id = read_string(&mut input)?;
        if id.is_empty() {
            return Ok(apps);
        }
        let name = read_string(&mut input)?;
        let w = read_u32(&mut input)?;
        let h = read_u32(&mut input)?;
        let valid = 1..=MAX_ICON_SIDE as u32;
        let picture = if (w, h) == (0, 0) {
            cached.get(&id).cloned()
        } else if valid.contains(&w) && valid.contains(&h) {
            let mut pixels = vec![0; (w * h * 4) as usize];
            input.read_exact(&mut pixels)?;
            Some(Arc::new(Icon { w, h, pixels }))
        } else {
            return Err(io::ErrorKind::InvalidData.into());
        };
        apps.push(App::new(name, id, picture));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receives_new_icons_reuses_cached_pixels_and_drops_removed_apps() {
        let icon = Arc::new(Icon {
            w: 1,
            h: 1,
            pixels: vec![1, 2, 3, 40],
        });
        let cache = Cache::from([
            ("old".into(), icon.clone()),
            ("removed".into(), icon.clone()),
        ]);
        let mut data = Vec::new();
        send(&mut data, "old", "新名称", None).unwrap();
        send(&mut data, "new", "画图", Some(&icon)).unwrap();
        send(&mut data, "missing", "无图标", None).unwrap();
        write_string(&mut data, "").unwrap();
        let apps = receive(&data[..], &cache).unwrap();
        assert_eq!(apps.len(), 3);
        assert_eq!(apps[0].name, "新名称");
        assert!(Arc::ptr_eq(apps[0].icon.as_ref().unwrap(), &icon));
        assert_eq!(apps[1].icon.as_ref().unwrap(), &icon);
        assert!(apps[2].icon.is_none());
    }

    #[test]
    fn rejects_partial_results_and_invalid_bitmap_sizes() {
        let mut data = Vec::new();
        send(&mut data, "a", "A", None).unwrap();
        let cache = Cache::new();
        assert!(receive(&data[..], &cache).is_err());
        write_string(&mut data, "b").unwrap();
        write_string(&mut data, "B").unwrap();
        for (w, h) in [(0u32, 1u32), (513, 512), (u32::MAX, u32::MAX)] {
            let mut broken = data.clone();
            broken.extend(w.to_le_bytes());
            broken.extend(h.to_le_bytes());
            let err = receive(&broken[..], &cache).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        }
    }
}
