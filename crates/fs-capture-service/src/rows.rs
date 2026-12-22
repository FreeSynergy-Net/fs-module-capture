//! One line of the capture list as the record of a tile.
//!
//! Pattern: Adapter (Projection) – an `Entry` as a `RecordView` by the field names of `catalog/forms.json`.

use fs_kernel_interfaces::module::{RecordView, Value};
use fs_module_capture::Entry;

/// The field that carries the picture (`preview` of the form); `FormSource.blob` answers its bytes.
pub const PICTURE_FIELD: &str = "file";

/// The longest title or program name that is sent, in characters (a window title is foreign text of any length).
const TEXT_MAX: usize = 300;

fn short(text: &str) -> String {
    text.chars().take(TEXT_MAX).collect()
}

/// The tile of `e`. Its id is the file name: unlike the running number it is not given again after a delete.
#[must_use]
pub fn tile(e: &Entry) -> RecordView {
    let title = if e.title.is_empty() {
        e.file.clone()
    } else {
        short(&e.title)
    };
    let mut record = RecordView::default();
    record.id.clone_from(&e.file);
    record.values = [
        ("title", title),
        (PICTURE_FIELD, e.file.clone()),
        ("kind", e.kind.as_str().to_owned()),
        ("time", e.time.to_rfc3339().unwrap_or_default()),
        ("nr", e.nr.to_string()),
        ("app_name", short(&e.app_name)),
        ("width", e.width.to_string()),
        ("height", e.height.to_string()),
    ]
    .iter()
    .map(|(path, text)| Value::new(path, text))
    .collect();
    record
}
