use super::csv_model;
use std::collections::BTreeMap;

pub trait AsId {
    fn as_id(&self) -> csv_model::Id;
}

macro_rules! impl_as_id {
    ($name:ident) => {
        impl AsId for csv_model::$name {
            fn as_id(&self) -> csv_model::Id {
                self.id
            }
        }
    };
}

impl_as_id!(Keyword);
impl_as_id!(Version);
impl_as_id!(Category);
impl_as_id!(User);
impl_as_id!(Team);
impl_as_id!(Crate);

pub fn records<T>(csv: impl std::io::Read, mut cb: impl FnMut(T)) -> crate::Result<()>
where
    T: serde::de::DeserializeOwned,
{
    let mut rd = csv::ReaderBuilder::new()
        .delimiter(b',')
        .has_headers(true)
        .flexible(true)
        .from_reader(csv);
    for item in rd.deserialize() {
        cb(item?);
    }
    Ok(())
}

pub fn mapping<T>(rd: impl std::io::Read) -> crate::Result<BTreeMap<csv_model::Id, T>>
where
    T: serde::de::DeserializeOwned + AsId,
{
    let mut map = BTreeMap::new();
    records(rd, |v: T| {
        map.insert(v.as_id(), v);
    })?;
    Ok(map)
}

pub fn vec<T>(rd: impl std::io::Read) -> crate::Result<Vec<T>>
where
    T: serde::de::DeserializeOwned,
{
    let mut vec = Vec::new();
    records(rd, |v: T| {
        vec.push(v);
    })?;
    vec.shrink_to_fit();
    Ok(vec)
}
