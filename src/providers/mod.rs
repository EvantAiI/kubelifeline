pub mod error;
pub mod ssh;

use async_trait::async_trait;
use error::ProviderResult;
use crate::providers::error::ProviderError;

#[async_trait]
pub trait KllProvider {
    async fn fetch_kubeconfig(&self) -> Result<String, ProviderError>;

    async fn setup_tunnel(&self, local_port: u16, remote_port: u16) -> ProviderResult<()>;
}