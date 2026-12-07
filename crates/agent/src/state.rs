use std::sync::Arc;

use resource::manager::ResourceManager;
use runtime::manager::RuntimeManager;

use crate::controller_client::HttpControllerClient;

pub struct AgentState {
    controller_client: HttpControllerClient,
    pub resource: Arc<ResourceManager>,
    pub runtime: Arc<RuntimeManager>, 
}

impl Default for AgentState {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentState {
    pub fn new() -> Self {
        Self {
            controller_client: HttpControllerClient {
                client: reqwest::Client::new(),
                controller_url: "http://localhost:3000".to_string(),
            },
            resource: Arc::new(ResourceManager::new()),
            runtime: Arc::new(RuntimeManager::build()),
        }
    }

    pub fn get_http_controller_client(&self) -> &HttpControllerClient {
        &self.controller_client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_http_controller_client_success() {
        let state = AgentState::new();

        let client = state.get_http_controller_client();

        assert_eq!(client.controller_url, "http://localhost:3000");
    }
}
