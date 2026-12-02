use crate::ParamStore;

const VERSION: u8 = 3;
pub(crate) const MAX_PARAMETERS: usize = 1024;
const HEADER: usize = 3;
const RECORD: usize = 8;

impl ParamStore {
    /// Largest possible v3 payload. A stream reader can read one extra byte to detect overflow.
    pub const MAX_STATE_BYTES: usize = HEADER + MAX_PARAMETERS * RECORD;

    /// Saves v3 state in table order, including editor edits waiting for host acceptance.
    pub fn save_state(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER + self.cells.len() * RECORD);
        bytes.push(VERSION);
        bytes.extend((self.cells.len() as u16).to_le_bytes());
        for cell in &self.cells {
            bytes.extend(cell.desc().id.to_le_bytes());
            bytes.extend(cell.value().to_le_bytes());
        }
        bytes
    }

    /// Loads v3 or an explicitly supplied legacy layout (v1 and v2, indexed by version minus
    /// one). Unknown ids are ignored, missing ids reset to defaults, and the last record for
    /// an id wins. Invalid payloads leave the store untouched. Call on the main thread.
    pub fn load_state(&self, bytes: &[u8], legacy: &[&[u32]]) -> bool {
        let Some((&version, data)) = bytes.split_first() else {
            return false;
        };
        match version {
            VERSION => {
                let Some((count, records)) = data.split_first_chunk::<2>() else {
                    return false;
                };
                let count = usize::from(u16::from_le_bytes(*count));
                if count > MAX_PARAMETERS || records.len() != count * RECORD {
                    return false;
                }
                let (records, _) = records.as_chunks::<RECORD>();
                self.load_records(records.iter().map(|record| {
                    let (id, value) = record.split_at(4);
                    (
                        u32::from_le_bytes(id.try_into().unwrap()),
                        f32::from_le_bytes(value.try_into().unwrap()),
                    )
                }));
            }
            1 | 2 => {
                let Some(ids) = legacy.get(usize::from(version - 1)) else {
                    return false;
                };
                if ids.len() > MAX_PARAMETERS || data.len() != ids.len() * 4 {
                    return false;
                }
                let (values, _) = data.as_chunks::<4>();
                self.load_records(
                    ids.iter()
                        .copied()
                        .zip(values.iter().copied().map(f32::from_le_bytes)),
                );
            }
            _ => return false,
        }
        true
    }

    fn load_records(&self, records: impl Iterator<Item = (u32, f32)>) {
        // Resolve records first so each cell gets one state-load write, including missing ids.
        let mut values = [None; MAX_PARAMETERS];
        for (id, value) in records {
            if let Some(index) = self.table.index(id) {
                values[index] = Some(value);
            }
        }
        for (cell, value) in self.cells.iter().zip(values) {
            cell.load_value(value.unwrap_or(cell.desc().default));
        }
    }
}
