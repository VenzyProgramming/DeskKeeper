//! Bilder der Symbole, wie der Explorer sie zeigt.

use eframe::egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::mpsc;
use windows::core::HSTRING;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::*;

pub fn of_item(id: &str, n: i32) -> Option<ColorImage> {
    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(id), None).ok()?;
        let bmp = item.GetImage(SIZE { cx: n, cy: n }, SIIGBF_ICONONLY).ok()?;
        let mut head = BITMAPINFO::default();
        head.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut data = vec![0u8; (n * n * 4) as usize];
        let dc = GetDC(None);
        let rows = GetDIBits(dc, bmp, 0, n as u32, Some(data.as_mut_ptr().cast()), &mut head, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(bmp);
        // Windows liefert mit der Deckkraft verrechnete Farben
        (rows == n).then(|| ColorImage { size: [n as usize; 2], pixels: data.chunks(4).map(|p| Color32::from_rgba_premultiplied(p[2], p[1], p[0], p[3])).collect() })
    }
}

/// Lädt nebenher, was gebraucht wird.
pub struct Icons {
    ask: mpsc::Sender<String>,
    got: mpsc::Receiver<(String, Option<ColorImage>)>,
    known: HashMap<String, Option<TextureHandle>>,
}
impl Icons {
    pub fn new(ctx: &Context) -> Self {
        let (ask, questions) = mpsc::channel::<String>();
        let (say, got) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            for id in questions {
                let img = of_item(&id, 64);
                if say.send((id, img)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Icons { ask, got, known: HashMap::new() }
    }
    pub fn collect(&mut self, ctx: &Context) {
        while let Ok((id, img)) = self.got.try_recv() {
            let t = img.map(|i| ctx.load_texture(&id, i, TextureOptions::LINEAR));
            self.known.insert(id, t);
        }
    }
    pub fn get(&mut self, id: &str) -> Option<TextureHandle> {
        if let Some(t) = self.known.get(id) {
            return t.clone();
        }
        self.known.insert(id.into(), None);
        let _ = self.ask.send(id.into());
        None
    }
}
