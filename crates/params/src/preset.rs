use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use serde::{Deserialize, Serialize};
use toml::{Table, Value};

use crate::{ModelId, ParamTable, Snapshot, Theme, TuningFiles};

const FORMAT: &str = "instruments-piano-preset";
const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct PresetMetadata {
    pub name: String,
    pub creator: String,
    pub description: String,
}

#[derive(Debug)]
pub enum PresetError {
    TooLarge,
    /// A Scala file or name in `[tuning]` exceeds [`TuningFiles`]'s limits.
    TuningTooLarge,
    UnsupportedFormat,
    Decode(toml::de::Error),
    Encode(toml::ser::Error),
}

impl fmt::Display for PresetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => f.write_str("Instruments Piano preset exceeds 64 KiB"),
            Self::TuningTooLarge => {
                f.write_str("Scala file in the preset exceeds 16 KiB or its name 255 bytes")
            }
            Self::UnsupportedFormat => {
                f.write_str("Unsupported Instruments Piano preset format or version")
            }
            Self::Decode(error) => error.fmt(f),
            Self::Encode(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for PresetError {}

#[derive(Deserialize, Serialize)]
struct PresetFile {
    format: String,
    format_version: u32,
    preset: PresetMetadata,
    model: Option<ModelId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tuning: Option<TuningFiles>,
    #[serde(default, skip_serializing_if = "Table::is_empty")]
    params: Table,
}

impl Snapshot {
    pub const MAX_PRESET_BYTES: usize = 64 * 1024;

    /// Reads a preset. Non-finite or non-numeric values use the parameter's default on application.
    pub fn from_preset(text: &str) -> Result<(Self, PresetMetadata), PresetError> {
        if text.len() > Self::MAX_PRESET_BYTES {
            return Err(PresetError::TooLarge);
        }
        let file: PresetFile = toml::from_str(text).map_err(PresetError::Decode)?;
        if file.format != FORMAT || file.format_version != VERSION {
            return Err(PresetError::UnsupportedFormat);
        }
        if file.tuning.as_ref().is_some_and(|t| !t.is_within_limits()) {
            return Err(PresetError::TuningTooLarge);
        }
        let mut params = Vec::new();
        for (key, value) in file.params {
            let Ok(id) = key.parse::<u32>() else {
                continue;
            };
            let value = match value {
                Value::Float(value) if !value.is_finite() => f32::NAN,
                Value::Float(value) => {
                    value.clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32
                }
                Value::Integer(value) => value as f32,
                // Like a non-finite number: a known id takes its default, an unknown id is ignored.
                _ => f32::NAN,
            };
            params.push((id, value));
        }
        params.sort_by_key(|(id, _)| *id);
        Ok((
            Self {
                params,
                model: file.model,
                theme: Theme::System,
                editor_size: None,
                tuning: file.tuning,
            },
            file.preset,
        ))
    }

    /// Writes a preset with parameter names from the supplied table as comments.
    pub fn to_preset(
        &self,
        metadata: &PresetMetadata,
        table: ParamTable,
    ) -> Result<String, PresetError> {
        let header = PresetFile {
            format: FORMAT.into(),
            format_version: VERSION,
            preset: metadata.clone(),
            model: self.model.clone(),
            tuning: self.tuning.clone(),
            params: Table::new(),
        };
        let mut text = toml::to_string(&header).map_err(PresetError::Encode)?;
        text.push_str("\n[params]\n");
        let records: BTreeMap<_, _> = self.params.iter().copied().collect();
        for (id, value) in records {
            write!(text, "\"{id}\" = {}", Value::Float(f64::from(value))).unwrap();
            if let Some(index) = table.index(id) {
                let name = table.entries()[index].name.replace(['\n', '\r'], " ");
                write!(text, " # {name}").unwrap();
            }
            text.push('\n');
        }
        if text.len() > Self::MAX_PRESET_BYTES {
            return Err(PresetError::TooLarge);
        }
        Ok(text)
    }
}
