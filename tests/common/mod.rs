use sinf::Error;

pub fn skip_unsupported<T>(result: Result<T, Error>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(Error::Unsupported) => None,
        Err(error) => panic!("Expected `Error::Unsupported`, found {error:?}"),
    }
}
