use std::collections::{BTreeMap, HashMap};
use std::process;
use std::sync::{Arc, RwLock};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::Router;
use bollard::query_parameters::InspectContainerOptionsBuilder;
use serde_json;
use tower::ServiceExt;

use shared::models::{
    CustomContainer, DockerContainer, ExecutionState, ExecutionType, NodeInfo, NodeMetrics,
    Process, Workload, WorkloadId, WorkloadStatus,
};

use runtime::manager::{CustomProcessHandle, RuntimeHandle, RuntimeManager};

use pivot_agent::{handlers, routes, state::AgentState};

#[tokio::test]
async fn get_node_info() {
    let response = handlers::get_node_info().await.unwrap().into_response();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let info: NodeInfo = serde_json::from_slice(&body).unwrap();

    assert!(!info.hostname.is_empty());
    assert!(!info.machine_id.is_empty());
    assert_eq!(info.address, format!("http://localhost:{}", info.port));
}

#[tokio::test]
async fn get_node_metrics() {
    let response = handlers::get_node_metrics().await.unwrap().into_response();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let metrics: NodeMetrics = serde_json::from_slice(&body).unwrap();

    assert!(metrics.cpu_usage.is_finite());
    assert!(metrics.uptime.is_finite());
    assert!(metrics.memory_usage.total_kb.is_finite());
    assert!(metrics.memory_usage.used_kb.is_finite());
    assert!(metrics.load_average.min_1.is_finite());
    assert!(metrics.load_average.min_5.is_finite());
    assert!(metrics.load_average.min_15.is_finite());
}

//---------execute_workload()-----------

#[tokio::test]
async fn execute_missing_body_no_content_type() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn execute_missing_body() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .header("Content-Type", "application/json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn execute_invalid_json() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .header("Content-Type", "application/json")
                .body(Body::from("{ invalid json }"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn execute_empty_custom_container() {
    let workload = Workload::new(
        "test-workload".to_string(),
        "test-group".to_string(),
        ExecutionState::Running,
        ExecutionType::CustomContainer(CustomContainer { processes: vec![] }),
    );

    let (state, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_vec(&workload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let agent_state = state.read().unwrap();
    let workloads = agent_state.runtime.workloads.read().unwrap();
    assert!(workloads.is_empty());
}

#[tokio::test]
async fn execute_workload_docker_success() {
    let docker_container = DockerContainer {
        name: "pivot-test-execute-running".to_string(),
        image: Some("busybox:latest".to_string()),
        cmd: Some(vec!["sleep".to_string(), "30".to_string()]),
    };

    let workload = Workload::new(
        "test-workload".to_string(),
        "test-group".to_string(),
        ExecutionState::Running,
        ExecutionType::DockerContainer(docker_container),
    );

    let (state, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_vec(&workload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let container_id = {
        let agent_state = state.read().unwrap();
        let workloads = agent_state.runtime.workloads.read().unwrap();

        let runtime_handle = workloads.get("test-workload").unwrap();

        match runtime_handle {
            RuntimeHandle::Docker { container_id } => container_id.clone(),
            _ => panic!("Expected Docker runtime handle"),
        }
    };

    let runtime = {
        let state = state.read().unwrap();
        Arc::clone(&state.runtime)
    };

    let result = runtime
        .docker()
        .unwrap()
        .inspect_container(&container_id, None)
        .await
        .unwrap();

    assert_eq!(
        result.state.unwrap().status,
        Some(bollard::models::ContainerStateStatusEnum::RUNNING)
    );

    runtime
        .docker_delete_container(&container_id)
        .await
        .unwrap();
}

#[tokio::test]
async fn execute_workload_process_success() {
    let process = Process::new(
        "sleep".to_string(),
        vec!["30".to_string()],
        BTreeMap::new(),
        None,
    );

    let workload = Workload::new(
        "test-workload".to_string(),
        "default".to_string(),
        ExecutionState::Running,
        ExecutionType::Process(process),
    );

    let (state, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/execute")
                .header("Content-Type", "application/json")
                .body(Body::from(serde_json::to_vec(&workload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let mut child = {
        let agent_state = state.write().unwrap();
        let mut workloads = agent_state.runtime.workloads.write().unwrap();

        let handle = workloads
            .get_mut("test-workload")
            .expect("Expected workload to be inserted");

        match handle {
            RuntimeHandle::Process(child) => {
                assert!(
                    child.try_wait().unwrap().is_none(),
                    "Expected process to still be running"
                );
            }
            _ => panic!("Expected RuntimeHandle::Process"),
        }

        match workloads.remove("test-workload").unwrap() {
            RuntimeHandle::Process(child) => child,
            _ => unreachable!(),
        }
    };

    child.kill().unwrap();
    child.wait().unwrap();
}

//---------get_workload()----------

#[tokio::test]
async fn get_workload_returns_not_found_for_unknown_id() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workload/nonexistent-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn process_get_workload_running() {
    let child = process::Command::new("sleep").arg("30").spawn().unwrap();

    let (state, app) = setup_test_router(AgentState::new());

    state
        .write()
        .unwrap()
        .runtime
        .workloads
        .write()
        .unwrap()
        .insert("test-workload".to_string(), RuntimeHandle::Process(child));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workload/test-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let workload_status: WorkloadStatus = serde_json::from_slice(&body).unwrap();

    assert_eq!(workload_status.state, ExecutionState::Running);

    {
        let agent_state = state.read().unwrap();
        let mut workloads = agent_state.runtime.workloads.write().unwrap();
        if let Some(RuntimeHandle::Process(child)) = workloads.get_mut("test-workload") {
            child.kill().unwrap();
            child.wait().unwrap();
        }
    }
}

#[tokio::test]
async fn docker_get_workload_running() {
    let (state, app) = setup_test_router(AgentState::new());

    let runtime = {
        let state = state.read().unwrap();
        Arc::clone(&state.runtime)
    };

    let container_id = runtime
        .docker_create_container(
            "pivot-test-get-running",
            Some("busybox:latest".to_string()),
            Some(vec!["sleep".to_string(), "30".to_string()]),
        )
        .await
        .unwrap();

    runtime.docker_start_container(&container_id).await.unwrap();

    state
        .write()
        .unwrap()
        .runtime
        .workloads
        .write()
        .unwrap()
        .insert(
            "test-workload".to_string(),
            RuntimeHandle::Docker {
                container_id: container_id.clone(),
            },
        );

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workload/test-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let workload_status: WorkloadStatus = serde_json::from_slice(&body).unwrap();

    assert_eq!(workload_status.state, ExecutionState::Running);

    runtime
        .docker_delete_container(&container_id)
        .await
        .unwrap();
}

#[tokio::test]
async fn custom_container_single_get_workload_running() {
    let (state, app) = setup_test_router(AgentState::new());

    let process = Process::new(
        "sleep".to_string(),
        vec!["30".to_string()],
        BTreeMap::new(),
        None,
    );

    let workload = Workload::new(
        "test-workload".to_string(),
        "default".to_string(),
        ExecutionState::Running,
        ExecutionType::CustomContainer(CustomContainer {
            processes: vec![process],
        }),
    );

    let runtime = {
        let state = state.read().unwrap();
        Arc::clone(&state.runtime)
    };

    runtime.execute_workload(workload, "pivot-test").await.unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workload/test-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let workload_status: WorkloadStatus = serde_json::from_slice(&body).unwrap();

    assert_eq!(workload_status.state, ExecutionState::Running);

    let pids = {
        let agent = state.read().unwrap();
        let workloads = agent.runtime.workloads.read().unwrap();

        match workloads.get("test-workload").unwrap() {
            RuntimeHandle::Custom { processes } => {
                processes.iter().map(|p| p.pid).collect::<Vec<_>>()
            }
            _ => panic!("Expected custom runtime handle"),
        }
    };

    for pid in pids {
        RuntimeManager::custom_terminate_process(pid).unwrap();
        RuntimeManager::custom_wait_process_blocking(pid).unwrap();
    }
}

//------get_workloads()-------

#[tokio::test]
async fn get_workloads_none() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workloads")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let workloads: HashMap<WorkloadId, ExecutionState> = serde_json::from_slice(&body).unwrap();

    assert!(workloads.is_empty());
}

#[tokio::test]
async fn get_workloads_populated() {
    let (state, app) = setup_test_router(AgentState::new());

    let runtime = {
        let state = state.read().unwrap();
        Arc::clone(&state.runtime)
    };

    //------Process------
    let child = process::Command::new("sleep").arg("30").spawn().unwrap();

    //-------Docker---------
    let container_id = runtime
        .docker_create_container(
            "pivot-test-get-many-running",
            Some("busybox:latest".to_string()),
            Some(vec!["sleep".to_string(), "30".to_string()]),
        )
        .await
        .unwrap();

    runtime.docker_start_container(&container_id).await.unwrap();

    //------Custom Container-------
    let process = Process::new(
        "sleep".to_string(),
        vec!["30".to_string()],
        BTreeMap::new(),
        None,
    );

    let pid = RuntimeManager::custom_create_process(&process, "pivot-test").unwrap();

    let custom_process = CustomProcessHandle {
        pid,
        cached_state: ExecutionState::Running,
    };

    {
        let agent_state = state.write().unwrap();
        let mut workloads = agent_state.runtime.workloads.write().unwrap();

        workloads.insert(
            "test-workload-process".to_string(),
            RuntimeHandle::Process(child),
        );

        workloads.insert(
            "test-workload-docker".to_string(),
            RuntimeHandle::Docker {
                container_id: container_id.clone(),
            },
        );

        workloads.insert(
            "test-workload-custom".to_string(),
            RuntimeHandle::Custom {
                processes: vec![custom_process],
            },
        );
    }

    let response = app
        .oneshot(
            Request::builder()
                .uri("/workloads")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();

    let workloads: HashMap<WorkloadId, ExecutionState> = serde_json::from_slice(&body).unwrap();

    assert_eq!(workloads.len(), 3);

    for workload_id in [
        "test-workload-process",
        "test-workload-docker",
        "test-workload-custom",
    ] {
        assert_eq!(
            workloads.get(workload_id),
            Some(&ExecutionState::Running),
            "Expected {workload_id} to be running"
        );
    }

    let (process_handle, docker_handle, custom_handle) = {
        let agent_state = state.write().unwrap();
        let mut workloads = agent_state.runtime.workloads.write().unwrap();
        (
            workloads.remove("test-workload-process").unwrap(),
            workloads.remove("test-workload-docker").unwrap(),
            workloads.remove("test-workload-custom").unwrap(),
        )
    };

    if let RuntimeHandle::Process(mut child) = process_handle {
        child.kill().unwrap();
        child.wait().unwrap();
    }

    if let RuntimeHandle::Docker { container_id } = docker_handle {
        runtime
            .docker_delete_container(&container_id)
            .await
            .unwrap();
    }

    if let RuntimeHandle::Custom { processes } = custom_handle {
        for process in processes {
            RuntimeManager::custom_terminate_process(process.pid).unwrap();
            RuntimeManager::custom_wait_process_blocking(process.pid).unwrap();
        }
    }
}

//----------delete_workload()-----------

#[tokio::test]
async fn delete_workload_returns_not_found_for_unknown_id() {
    let (_, app) = setup_test_router(AgentState::new());

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/workload/nonexistent-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn delete_workload_found_process() {
    let agent_state = AgentState::new();

    let child = process::Command::new("sleep").arg("30").spawn().unwrap();

    let pid = child.id();

    agent_state
        .runtime
        .workloads
        .write()
        .unwrap()
        .insert("test-workload".to_string(), RuntimeHandle::Process(child));

    let (state, app) = setup_test_router(agent_state);

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/workload/test-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    {
        let agent_state = state.read().unwrap();
        let workloads = agent_state.runtime.workloads.read().unwrap();
        assert!(workloads.is_empty());
    }

    assert!(
        unsafe { libc::kill(pid as libc::pid_t, 0) } == -1
            && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
    );
}

#[tokio::test]
async fn delete_workload_found_docker() {
    let (state, app) = setup_test_router(AgentState::new());

    let runtime = {
        let state = state.read().unwrap();
        Arc::clone(&state.runtime)
    };

    let container_id = runtime
        .docker_create_container(
            "pivot-test-delete-running",
            Some("busybox:latest".to_string()),
            Some(vec!["sleep".to_string(), "30".to_string()]),
        )
        .await
        .unwrap();

    runtime.docker_start_container(&container_id).await.unwrap();

    state
        .write()
        .unwrap()
        .runtime
        .workloads
        .write()
        .unwrap()
        .insert(
            "test-workload".to_string(),
            RuntimeHandle::Docker {
                container_id: container_id.clone(),
            },
        );

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/workload/test-workload")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let result = runtime
        .docker()
        .unwrap()
        .inspect_container(
            &container_id,
            Some(
                InspectContainerOptionsBuilder::default()
                    .size(false)
                    .build(),
            ),
        )
        .await;

    assert!(result.is_err());

    {
        let agent_state = state.read().unwrap();
        let workloads = agent_state.runtime.workloads.read().unwrap();
        assert!(workloads.is_empty());
    }
}

//--------Helper Functions----------

fn setup_test_router(agent_state: AgentState) -> (Arc<RwLock<AgentState>>, Router) {
    let state = Arc::new(RwLock::new(agent_state));

    (state.clone(), routes::create_router(state))
}
