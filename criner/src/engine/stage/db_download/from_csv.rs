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
