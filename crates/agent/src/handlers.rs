use std::sync::{Arc, RwLock};

use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};

use crate::{
    errors::{AgentError, Result},
    info, metrics,
    state::AgentState,
};

use shared::models::{Workload, WorkloadId};

pub async fn execute_workload(
    State(state): State<Arc<RwLock<AgentState>>>,
    Json(workload): Json<Workload>,
) -> Result<impl IntoResponse> {
    let (resource, runtime) = {
        let agent_state = state.read().map_err(|_| AgentError::PoisonError)?;

        (Arc::clone(&agent_state.resource), Arc::clone(&agent_state.runtime))
    };

    let cgroup_name = format!("workload-{}", workload.get_workload_id());

    resource.create_cgroup(&cgroup_name)?;
    resource.set_memory_limit(&cgroup_name, 1024 * 1024)?;
    resource.set_cpu_quota(&cgroup_name, 50000, 100000)?;

    runtime.execute_workload(workload, &cgroup_name).await?;

    Ok(Json("Workload started"))
}

pub async fn get_workload(
    State(state): State<Arc<RwLock<AgentState>>>,
    Path(workload_id): Path<WorkloadId>,
) -> Result<impl IntoResponse> {
    let runtime = {
        let agent_state = state.read().map_err(|_| AgentError::PoisonError)?;

        Arc::clone(&agent_state.runtime)
    };

    let workload_status = runtime.get_workload(workload_id).await?;

    Ok(Json(workload_status))
}

pub async fn get_workloads(
    State(state): State<Arc<RwLock<AgentState>>>,
) -> Result<impl IntoResponse> {
    let runtime = {
        let agent_state = state.read().map_err(|_| AgentError::PoisonError)?;

        Arc::clone(&agent_state.runtime)
    };

    let workloads = runtime.get_workloads().await?;

    Ok(Json(workloads))
}

pub async fn delete_workload(
    State(state): State<Arc<RwLock<AgentState>>>,
    Path(workload_id): Path<WorkloadId>,
) -> Result<impl IntoResponse> {
    let runtime = {
        let agent_state = state.read().map_err(|_| AgentError::PoisonError)?;

        Arc::clone(&agent_state.runtime)
    };

    let result = runtime.delete_workload(workload_id).await?;

    Ok(Json(result))
}

pub async fn get_node_info() -> Result<impl IntoResponse> {
    let info = info::get_node_info()?;

    Ok(Json(info))
}

pub async fn get_node_metrics() -> Result<impl IntoResponse> {
    let metrics = metrics::get_node_metrics()?;

    Ok(Json(metrics))
}
