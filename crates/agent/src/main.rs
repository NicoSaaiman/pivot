use std::{
    env,
    error::Error,
    sync::{Arc, RwLock},
};

use tokio::net::TcpListener;

use pivot_agent::{routes, state::AgentState};
use pivot_agent::controller_client::ControllerClient;
use resource::{
    manager::ResourceManager,
    utils,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let port = env::args().nth(2).unwrap_or("3000".to_string());

    let root_path = utils::discover_cgroup_root()?;
    let root_path = root_path
        .to_str()
        .ok_or("Cgroup path is not valid UTF-8")?;

    ResourceManager::initialize_cgroup(root_path)?;

    let agent = Arc::new(RwLock::new(AgentState::new()));

    let client = {
        let state = agent
            .read()
            .expect("Agent state lock poisoned during startup");

        state.get_http_controller_client().clone()
    };

    let router = routes::create_router(agent);

    let url = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&url).await?;

    let server = tokio::spawn(async move { axum::serve(listener, router).await });

    client.register_node().await?;

    server.await??;

    Ok(())
}
