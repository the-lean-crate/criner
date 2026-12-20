use crate::model::db_dump;

fn expect<T, E: std::fmt::Display>(r: std::result::Result<T, E>, panic_message: impl FnOnce(E) -> String) -> T {
    match r {
        Ok(v) => v,
        Err(e) => std::panic::panic_any(panic_message(e)),
    }
}

impl From<&[u8]> for db_dump::Crate {
    fn from(b: &[u8]) -> Self {
        expect(rmp_serde::from_slice(b), |e| {
            format!(
                "&[u8]: migration should succeed: db_dump::Crate{:#?}: {}",
                rmpv::decode::value::read_value(&mut std::io::Cursor::new(b)).unwrap(),
                e
            )
        })
    }
}
