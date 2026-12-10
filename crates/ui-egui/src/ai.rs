//! The AI tab: HALFTONERS turns an image into a halftone pattern, with export and print.
//!
//! The trained model is a PyTorch checkpoint, so the conversion runs in the Python 3.11 the
//! checkpoint needs (`py -3.11`) on a background thread: the tab stays responsive and shows the
//! result when it arrives. The inference script is embedded in the binary and written to the
//! temporary folder when a conversion starts.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use craft::behavior::IconId;
use craft::host::PickRequest;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Props as _, Show as _, clicked};

use super::WordApp;
use crate::file_dialogs::AfterPick;

/// The trained HALFTONERS checkpoint; the project folder holding `train_halftoners.py` is
/// three levels up.
const CHECKPOINT: &str = r"C:\Users\Usuario\Downloads\halftone-kaggle\runs\local\last.pt";

/// The inference script, embedded: written to the temporary folder when a conversion starts.
const INFER_SCRIPT: &str = include_str!("../../../assets/ai/halftone_infer.py");

/// The AI tab's state: the image to convert, the last result, the running conversion and its
/// preview texture.
pub struct AiState {
    /// The image the user opened.
    pub source: Option<PathBuf>,
    /// The halftone PNG of the last finished conversion.
    pub result: Option<PathBuf>,
    /// What the tab says: a running conversion or the last error.
    pub notice: Option<String>,
    job: Option<Arc<Mutex<Option<Result<PathBuf, String>>>>>,
    preview: Option<(PathBuf, egui::TextureHandle)>,
}

impl Default for AiState {
    fn default() -> Self {
        Self { source: None, result: None, notice: None, job: None, preview: None }
    }
}

impl AiState {
    /// Whether a conversion is running.
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Takes a finished conversion's answer (every frame, from `window_work`).
    pub(crate) fn poll(&mut self, ctx: &egui::Context) {
        let Some(job) = &self.job else { return };
        let answer = job.lock().ok().and_then(|mut slot| slot.take());
        match answer {
            Some(Ok(path)) => {
                self.result = Some(path);
                self.notice = None;
                self.preview = None;
                self.job = None;
            }
            Some(Err(error)) => {
                self.notice = Some(error);
                self.job = None;
            }
            None => ctx.request_repaint_after(std::time::Duration::from_millis(250)),
        }
    }

    /// Starts converting `source` in the background.
    pub(crate) fn convert(&mut self, source: PathBuf) {
        if self.busy() {
            return;
        }
        let checkpoint = PathBuf::from(CHECKPOINT);
        let Some(project) = checkpoint.parent().and_then(Path::parent).and_then(Path::parent).map(Path::to_path_buf) else {
            self.notice = Some(format!("no project folder above {CHECKPOINT}"));
            return;
        };
        let stem = source.file_stem().map_or_else(|| "imagen".into(), |s| s.to_string_lossy().into_owned());
        let output = std::env::temp_dir().join("euroecosia-halftone").join(format!("{stem}-trama.png"));
        let slot: Arc<Mutex<Option<Result<PathBuf, String>>>> = Arc::new(Mutex::new(None));
        let answer = Arc::clone(&slot);
        self.source = Some(source.clone());
        self.result = None;
        self.preview = None;
        self.notice = None;
        self.job = Some(slot);
        std::thread::spawn(move || {
            let result = run_inference(&project, &checkpoint, &source, &output);
            if let Ok(mut slot) = answer.lock() {
                *slot = Some(result);
            }
        });
    }

    /// The preview texture of `path`, decoded once per result.
    fn texture(&mut self, ctx: &egui::Context, path: &Path) -> Option<egui::TextureHandle> {
        if let Some((cached, texture)) = &self.preview
            && cached == path
        {
            return Some(texture.clone());
        }
        let bytes = std::fs::read(path).ok()?;
        let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
        let size = [image.width() as usize, image.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        let texture = ctx.load_texture("ai-preview", pixels, egui::TextureOptions::LINEAR);
        self.preview = Some((path.to_path_buf(), texture.clone()));
        Some(texture)
    }
}

/// Runs the inference script and returns the written PNG.
fn run_inference(project: &Path, checkpoint: &Path, source: &Path, output: &Path) -> Result<PathBuf, String> {
    let script = std::env::temp_dir().join("euroecosia-halftone-infer.py");
    std::fs::write(&script, INFER_SCRIPT).map_err(|e| format!("{}: {e}", script.display()))?;
    if let Some(dir) = output.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut command = std::process::Command::new("py");
    command.arg("-3.11").arg(&script).arg(project).arg(checkpoint).arg(source).arg(output);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashes over the app.
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().map_err(|e| format!("no se pudo ejecutar py -3.11: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let lines: Vec<&str> = stderr.lines().filter(|l| !l.trim().is_empty()).collect();
        let tail = lines[lines.len().saturating_sub(4)..].join(" ");
        return Err(if tail.is_empty() { format!("la conversión falló ({})", out.status) } else { tail });
    }
    Ok(output.to_path_buf())
}

impl WordApp {
    /// Opens the image to convert.
    pub(crate) fn ai_open_image(&mut self) {
        let request = PickRequest::open("ai").title(tl!("Open image").to_string()).filter("Images", &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"]);
        let _ = self.ask_file(request, AfterPick::AiSource);
    }

    /// Exports the halftone result as a PNG.
    pub(crate) fn ai_export(&mut self) {
        let Some(result) = self.ai.result.clone() else {
            self.status(tl!("Convert an image first.").to_string());
            return;
        };
        let name = result.file_stem().map_or_else(|| "trama".into(), |s| s.to_string_lossy().into_owned());
        let request = PickRequest::save("ai")
            .title(tl!("Export halftone image").to_string())
            .filter("PNG", &["png"])
            .file_name(format!("{name}.png"))
            .suggested_extension("png");
        let _ = self.ask_file(request, AfterPick::AiExport);
    }

    /// Inserts the halftone result into the document at the caret.
    pub(crate) fn ai_insert(&mut self) {
        let Some(result) = self.ai.result.clone() else {
            self.status(tl!("Convert an image first.").to_string());
            return;
        };
        let path = result.display().to_string();
        let _ = self.run("insert.picture", serde_json::json!({"path": path}));
        self.status(tl!("Inserted the halftone image.").to_string());
    }

    /// Prints the halftone result with the system's print handler.
    pub(crate) fn ai_print(&mut self) {
        let Some(result) = self.ai.result.clone() else {
            self.status(tl!("Convert an image first.").to_string());
            return;
        };
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let path = result.display().to_string().replace('\'', "''");
            let script = format!("Start-Process -FilePath '{path}' -Verb Print");
            let _ = std::process::Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                .creation_flags(0x0800_0000)
                .spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("lp").arg(&result).spawn();
        }
        self.status(tl!("Printing the halftone image…").to_string());
    }
}

/// The AI tab: open an image (converted at once), then insert, export or print the result.
pub(crate) fn tab(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("ai.image", tl!("Image").to_string(), crate::icons::spec("picture")), |ui| {
        if clicked(&Button::new(tl!("Open image…").to_string()).icon(crate::icons::spec("picture")).arrangement(Arrangement::Stacked).show(ui).response) {
            app.ai_open_image();
        }
    });
    row.group(RibbonGroup::new("ai.output", tl!("Output").to_string(), IconId::new("macros").into()), |ui| {
        let ready = app.ai.result.is_some();
        if clicked(&Button::new(tl!("Insert").to_string()).arrangement(Arrangement::Stacked).enabled(ready).show(ui).response) {
            app.ai_insert();
        }
        if clicked(&Button::new(tl!("Export…").to_string()).arrangement(Arrangement::Stacked).enabled(ready).show(ui).response) {
            app.ai_export();
        }
        if clicked(&Button::new(tl!("Print").to_string()).arrangement(Arrangement::Stacked).enabled(ready).show(ui).response) {
            app.ai_print();
        }
    });
    row.group(RibbonGroup::new("ai.preview", tl!("Preview").to_string(), IconId::new("picture").into()), |ui| {
        if let Some(path) = app.ai.result.clone() {
            if let Some(texture) = app.ai.texture(ui.ctx(), &path) {
                ui.add(egui::Image::new(&texture).fit_to_exact_size(egui::vec2(88.0, 66.0)));
                return;
            }
        }
        let text = if app.ai.busy() {
            tl!("Converting…").to_string()
        } else if let Some(notice) = &app.ai.notice {
            notice.clone()
        } else if let Some(source) = &app.ai.source {
            source.file_name().map_or_else(|| source.display().to_string(), |n| n.to_string_lossy().into_owned())
        } else {
            tl!("No result yet").to_string()
        };
        ui.label(text);
    });
}
