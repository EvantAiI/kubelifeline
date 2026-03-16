use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProviderError {

}

pub type ProviderResult<T> = Result<T, ProviderError>;
