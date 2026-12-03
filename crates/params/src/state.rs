use std::collections::BTreeSet;

use crate::ParamStore;

const VERSION: u8 = 4;
pub(crate) const MAX_PARAMETERS: usize = 1024;
const MAX_STATE_BYTES: usize = 64 * 1024;
const RECORD: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct ModelId {
    pub name: String,
    pub version: String,
}

/// A main-thread copy of instrument values and, when available, their model identity.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub params: Vec<(u32, f32)>,
    pub model: Option<ModelId>,
}

impl Snapshot {
    /// Encodes v4. Returns `None` if the record count or encoded size exceeds the format limits.
    pub fn to_state(&self) -> Option<Vec<u8>> {
        if self.params.len() > MAX_PARAMETERS {
            return None;
        }
        let count = if self.model.is_some() { 2u16 } else { 1 };
        let mut bytes = vec![VERSION];
        bytes.extend(count.to_le_bytes());
        bytes.extend(b"PARM");
        bytes.extend(((2 + self.params.len() * RECORD) as u32).to_le_bytes());
        bytes.extend((self.params.len() as u16).to_le_bytes());
        for (id, value) in &self.params {
            bytes.extend(id.to_le_bytes());
            bytes.extend(value.to_le_bytes());
        }
        if let Some(model) = &self.model {
            let name_len = u16::try_from(model.name.len()).ok()?;
            let version_len = u16::try_from(model.version.len()).ok()?;
            let len = 4 + usize::from(name_len) + usize::from(version_len);
            if bytes.len() + 8 + len > MAX_STATE_BYTES {
                return None;
            }
            bytes.extend(b"MODL");
            bytes.extend((len as u32).to_le_bytes());
            bytes.extend(name_len.to_le_bytes());
            bytes.extend(model.name.as_bytes());
            bytes.extend(version_len.to_le_bytes());
            bytes.extend(model.version.as_bytes());
        }
        Some(bytes)
    }

    /// Decodes v1–v4. Legacy layouts supply the positional ids for v1 and v2.
    pub fn from_state(bytes: &[u8], legacy: &[&[u32]]) -> Option<Self> {
        if bytes.len() > MAX_STATE_BYTES {
            return None;
        }
        let (&version, data) = bytes.split_first()?;
        let params = match version {
            VERSION => return Self::from_sections(data),
            3 => decode_records(data)?,
            1 | 2 => {
                let ids = legacy.get(usize::from(version - 1))?;
                if ids.len() > MAX_PARAMETERS || data.len() != ids.len() * 4 {
                    return None;
                }
                let (values, _) = data.as_chunks::<4>();
                ids.iter()
                    .copied()
                    .zip(values.iter().copied().map(f32::from_le_bytes))
                    .collect()
            }
            _ => return None,
        };
        Some(Self {
            params,
            model: None,
        })
    }

    fn from_sections(data: &[u8]) -> Option<Self> {
        let (count, mut sections) = data.split_first_chunk::<2>()?;
        let mut tags = BTreeSet::new();
        let mut params = None;
        let mut model = None;
        for _ in 0..u16::from_le_bytes(*count) {
            let (tag, rest) = sections.split_first_chunk::<4>()?;
            let (len, rest) = rest.split_first_chunk::<4>()?;
            let len = usize::try_from(u32::from_le_bytes(*len)).ok()?;
            let (section, rest) = rest.split_at_checked(len)?;
            sections = rest;
            if !tags.insert(*tag) {
                return None;
            }
            match tag {
                b"PARM" => params = Some(decode_records(section)?),
                b"MODL" => {
                    let (name, rest) = decode_string(section)?;
                    let (version, rest) = decode_string(rest)?;
                    if !rest.is_empty() {
                        return None;
                    }
                    model = Some(ModelId {
                        name: name.into(),
                        version: version.into(),
                    });
                }
                _ => {}
            }
        }
        if !sections.is_empty() {
            return None;
        }
        Some(Self {
            params: params?,
            model,
        })
    }
}

fn decode_records(data: &[u8]) -> Option<Vec<(u32, f32)>> {
    let (count, records) = data.split_first_chunk::<2>()?;
    let count = usize::from(u16::from_le_bytes(*count));
    if count > MAX_PARAMETERS || records.len() != count * RECORD {
        return None;
    }
    let (records, _) = records.as_chunks::<RECORD>();
    Some(
        records
            .iter()
            .map(|record| {
                let (id, value) = record.split_first_chunk::<4>().unwrap();
                (
                    u32::from_le_bytes(*id),
                    f32::from_le_bytes(value.try_into().unwrap()),
                )
            })
            .collect(),
    )
}

fn decode_string(data: &[u8]) -> Option<(&str, &[u8])> {
    let (len, data) = data.split_first_chunk::<2>()?;
    let (value, rest) = data.split_at_checked(usize::from(u16::from_le_bytes(*len)))?;
    Some((str::from_utf8(value).ok()?, rest))
}

impl ParamStore {
    /// A stream reader can read one extra byte to detect overflow.
    pub const MAX_STATE_BYTES: usize = MAX_STATE_BYTES;

    /// Captures values in table order, including edits waiting for host acceptance.
    pub fn snapshot(&self, model: Option<ModelId>) -> Snapshot {
        Snapshot {
            params: self
                .cells
                .iter()
                .map(|cell| (cell.desc().id, cell.value()))
                .collect(),
            model,
        }
    }

    pub fn save_state(&self) -> Vec<u8> {
        self.snapshot(None)
            .to_state()
            .expect("a validated parameter table fits in state v4")
    }

    /// Loads v1–v4. Invalid payloads leave the store untouched. Call on the main thread.
    pub fn load_state(&self, bytes: &[u8], legacy: &[&[u32]]) -> bool {
        let Some(snapshot) = Snapshot::from_state(bytes, legacy) else {
            return false;
        };
        self.apply_snapshot(&snapshot);
        true
    }

    /// Unknown ids are ignored, missing ids reset to defaults, and the last record for an id
    /// wins. Each cell gets one state-load write. Call on the main thread.
    pub fn apply_snapshot(&self, snapshot: &Snapshot) {
        let mut values = [None; MAX_PARAMETERS];
        for &(id, value) in &snapshot.params {
            if let Some(index) = self.table.index(id) {
                values[index] = Some(value);
            }
        }
        for (cell, value) in self.cells.iter().zip(values) {
            cell.load_value(value.unwrap_or(cell.desc().default));
        }
    }
}
