use std::collections::HashMap;
use std::ffi::{c_int, CString};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::sync::{OnceLock, RwLock};
use std::time::SystemTime;

use bollard::Docker;
use bollard::models::ContainerCreateBody;
use bollard::models::ContainerStateStatusEnum;
use bollard::query_parameters::CreateContainerOptionsBuilder;
use bollard::query_parameters::InspectContainerOptionsBuilder;
use bollard::query_parameters::RemoveContainerOptionsBuilder;

use shared::models::{
    ExecutionState, ExecutionType, Process, Workload, WorkloadId, WorkloadStatus, WorkloadToDelete,
};

use crate::{
    errors::{Result, RuntimeError},
};

pub struct RuntimeManager {
    docker: OnceLock<Docker>,
    pub workloads: RwLock<HashMap<WorkloadId, RuntimeHandle>>,
}

impl RuntimeManager {
    pub fn build() -> Self {
        Self {
            docker: OnceLock::new(),
            workloads: RwLock::new(HashMap::new()),
        }
    }

    pub fn add_workload(
        &mut self,
        workload_id: WorkloadId,
        runtime_handle: RuntimeHandle,
    ) -> Result<()> {
        let mut workloads = self
            .workloads
            .write()
            .map_err(|_| RuntimeError::PoisonError)?;

        workloads.insert(workload_id, runtime_handle);

        Ok(())
    }

    pub fn docker(&self) -> Result<&Docker> {
        if self.docker.get().is_none() {
            let docker = Docker::connect_with_local_defaults()?;
            let _ = self.docker.set(docker);
        }

        Ok(self.docker.get().expect("Docker client was initialized"))
    }

    pub async fn execute_workload(&self, workload: Workload, cgroup_name: &str) -> Result<()> {
        match workload.get_execution_type() {
            ExecutionType::Process(process) => {
                let child = RuntimeManager::process_create(&process, cgroup_name)?;

                {
                    let mut workloads = self
                        .workloads
                        .write()
                        .map_err(|_| RuntimeError::PoisonError)?;

                    workloads.insert(workload.get_workload_id(), RuntimeHandle::Process(child));
                }
            }
            ExecutionType::DockerContainer(docker_container) => {
                let container_id = self
                    .docker_create_container(
                        &docker_container.name,
                        docker_container.image,
                        docker_container.cmd,
                    )
                    .await?;

                self.docker_start_container(&container_id).await?;

                let mut workloads = self
                    .workloads
                    .write()
                    .map_err(|_| RuntimeError::PoisonError)?;

                workloads.insert(
                    workload.get_workload_id(),
                    RuntimeHandle::Docker { container_id },
                );
            }
            ExecutionType::CustomContainer(custom_container) => {
                if custom_container.processes.is_empty() {
                    return Err(RuntimeError::EmptyProcessCollection);
                }

                let mut processes: Vec<CustomProcessHandle> =
                    Vec::with_capacity(custom_container.processes.len());
                for process in &custom_container.processes {
                    let pid = match RuntimeManager::custom_create_process(process, cgroup_name) {
                        Ok(pid) => pid,
                        Err(error) => {
                            for process in &processes {
                                RuntimeManager::custom_terminate_process(process.pid)?;
                            }

                            return Err(error);
                        }
                    };

                    processes.push(CustomProcessHandle {
                        pid,
                        cached_state: ExecutionState::Running,
                    });
                }

                let mut workloads = self
                    .workloads
                    .write()
                    .map_err(|_| RuntimeError::PoisonError)?;

                workloads.insert(
                    workload.get_workload_id(),
                    RuntimeHandle::Custom { processes },
                );
            }
        }

        Ok(())
    }

    pub async fn get_workload(&self, workload_id: WorkloadId) -> Result<WorkloadStatus> {
        let workload_info = {
            let mut workloads = self
                .workloads
                .write()
                .map_err(|_| RuntimeError::PoisonError)?;

            let workload = workloads
                .get_mut(&workload_id)
                .ok_or_else(|| RuntimeError::WorkloadNotFound(workload_id.clone()))?;

            match workload {
                RuntimeHandle::Process(child) => {
                    let execution_state = match child.try_wait() {
                        Ok(Some(_)) => ExecutionState::Exited,
                        Ok(None) => ExecutionState::Running,
                        Err(_) => ExecutionState::Unknown,
                    };

                    WorkloadStateSource::Resolved(execution_state)
                }
                RuntimeHandle::Docker { container_id } => {
                    WorkloadStateSource::Docker(container_id.clone())
                }
                RuntimeHandle::Custom { processes } => {
                    let mut process_states = Vec::with_capacity(processes.len());

                    for process in processes {
                        if process.cached_state == ExecutionState::Running {
                            process.cached_state = RuntimeManager::custom_get_state(process.pid)?;
                        }

                        process_states.push(process.cached_state.clone());
                    }

                    WorkloadStateSource::Resolved(aggregate_process_states(&process_states))
                }
            }
        };

        let execution_state = match workload_info {
            WorkloadStateSource::Resolved(execution_state) => execution_state,
            WorkloadStateSource::Docker(container_id) => {
                self.docker_get_state(&container_id).await?
            }
        };

        let workload_status = WorkloadStatus {
            state: execution_state,
            last_updated: SystemTime::now(),
        };

        Ok(workload_status)
    }

    pub async fn get_workloads(&self) -> Result<HashMap<WorkloadId, ExecutionState>> {
        let mut workloads = HashMap::new();

        let workload_ids = {
            let workloads = self
                .workloads
                .read()
                .map_err(|_| RuntimeError::PoisonError)?;

            workloads.keys().cloned().collect::<Vec<WorkloadId>>()
        };

        for workload_id in workload_ids {
            let workload_info = {
                let mut workloads = self
                    .workloads
                    .write()
                    .map_err(|_| RuntimeError::PoisonError)?;

                let workload = workloads
                    .get_mut(&workload_id)
                    .ok_or_else(|| RuntimeError::WorkloadNotFound(workload_id.clone()))?;

                match workload {
                    RuntimeHandle::Process(child) => {
                        let execution_state = match child.try_wait() {
                            Ok(Some(_)) => ExecutionState::Exited,
                            Ok(None) => ExecutionState::Running,
                            Err(_) => ExecutionState::Unknown,
                        };

                        WorkloadStateSource::Resolved(execution_state)
                    }
                    RuntimeHandle::Docker { container_id } => {
                        WorkloadStateSource::Docker(container_id.clone())
                    }
                    RuntimeHandle::Custom { processes } => {
                        let mut process_states = Vec::with_capacity(processes.len());

                        for process in processes {
                            if process.cached_state == ExecutionState::Running {
                                process.cached_state =
                                    RuntimeManager::custom_get_state(process.pid)?;
                            }

                            process_states.push(process.cached_state.clone());
                        }

                        WorkloadStateSource::Resolved(aggregate_process_states(&process_states))
                    }
                }
            };

            let execution_state = match workload_info {
                WorkloadStateSource::Resolved(execution_state) => execution_state,
                WorkloadStateSource::Docker(container_id) => {
                    self.docker_get_state(&container_id).await?
                }
            };

            workloads.insert(workload_id, execution_state);
        }

        Ok(workloads)
    }

    pub async fn delete_workload(&self, workload_id: WorkloadId) -> Result<String> {
        let workload_to_delete = {
            let workloads = self
                .workloads
                .read()
                .map_err(|_| RuntimeError::PoisonError)?;

            let runtime_handle = workloads
                .get(&workload_id)
                .ok_or_else(|| RuntimeError::WorkloadNotFound(workload_id.clone()))?;

            match runtime_handle {
                RuntimeHandle::Process(_) => WorkloadToDelete::Process,
                RuntimeHandle::Docker { container_id } => {
                    WorkloadToDelete::Docker(container_id.clone())
                }
                RuntimeHandle::Custom { processes } => {
                    WorkloadToDelete::Custom(processes.iter().map(|process| process.pid).collect())
                }
            }
        };

        match workload_to_delete {
            WorkloadToDelete::Process => {
                let mut workloads = self
                    .workloads
                    .write()
                    .map_err(|_| RuntimeError::PoisonError)?;

                let child = match workloads.get_mut(&workload_id) {
                    Some(RuntimeHandle::Process(child)) => child,
                    _ => {
                        return Err(RuntimeError::WorkloadNotFound(workload_id));
                    }
                };

                child.kill()?;
                child.wait()?;

                workloads.remove(&workload_id);

                Ok("Process workload deleted".to_string())
            }
            WorkloadToDelete::Docker(container_id) => {
                self.docker_delete_container(&container_id).await?;

                let mut workloads = self
                    .workloads
                    .write()
                    .map_err(|_| RuntimeError::PoisonError)?;

                workloads.remove(&workload_id);

                Ok("Docker workload deleted".to_string())
            }
            WorkloadToDelete::Custom(pids) => {
                for pid in pids {
                    // todo (handle unhappy cases)
                    RuntimeManager::custom_terminate_process(pid)?;
                }

                Ok("Custom container termination requested".to_string())
            }
        }
    }

    pub async fn docker_create_container(
        &self,
        name: &str,
        image: Option<String>,
        cmd: Option<Vec<String>>,
    ) -> Result<String> {
        let options = CreateContainerOptionsBuilder::default().name(name).build();

        let config = ContainerCreateBody {
            image,
            cmd,
            ..Default::default()
        };

        let container = self
            .docker()?
            .create_container(Some(options), config)
            .await?;

        Ok(container.id)
    }

    pub async fn docker_start_container(&self, container_id: &str) -> Result<()> {
        self.docker()?.start_container(container_id, None).await?;

        Ok(())
    }

    pub async fn docker_get_state(&self, container_id: &str) -> Result<ExecutionState> {
        let options = InspectContainerOptionsBuilder::default()
            .size(false)
            .build();

        let result = self
            .docker()?
            .inspect_container(container_id, Some(options))
            .await?;

        let state = result.state.ok_or(RuntimeError::UnknownExecutionState)?;

        let status = state.status.ok_or(RuntimeError::UnknownExecutionStatus)?;

        let state = match status {
            ContainerStateStatusEnum::RUNNING => ExecutionState::Running,
            ContainerStateStatusEnum::EXITED => ExecutionState::Exited,
            _ => ExecutionState::Unknown,
        };

        Ok(state)
    }

    pub async fn docker_delete_container(&self, container_id: &str) -> Result<()> {
        let options = RemoveContainerOptionsBuilder::default().force(true).build();

        self.docker()?
            .remove_container(container_id, Some(options))
            .await?;

        Ok(())
    }

    pub fn custom_get_state(pid: c_int) -> Result<ExecutionState> {
        let state = crate::ffi::get_process_state(pid)?;
        Ok(state)
    }

    pub fn custom_terminate_process(pid: c_int) -> Result<()> {
        crate::ffi::terminate_process(pid)?;
        Ok(())
    }

    pub fn custom_wait_process_blocking(pid: c_int) -> Result<()> {
        crate::ffi::wait_process_blocking(pid)?;
        Ok(())
    }

    pub fn custom_create_process(
        process: &Process,
        cgroup_name: &str,
    ) -> Result<c_int> {
        // Create the child. It remains blocked, waiting for the pipe signal.
        let (pid, start_fd) = crate::ffi::create_process(process)?;

        // Attempt to attach the child to its workload cgroup.
        let attachment_result = resource::ffi::attach_process(cgroup_name, pid);

        match attachment_result {
            Ok(0) => {
                // Attachment succeeded. Allow the child to execute.
            }
            Ok(_) => {
                let error = std::io::Error::last_os_error();

                // Attachment failed. Abort and reap the child.
                let _ = crate::ffi::finish_process(pid, start_fd, false);

                return Err(RuntimeError::IoError(error));
            }
            Err(error) => {
                // The attachment wrapper itself failed.
                let _ = crate::ffi::finish_process(pid, start_fd, false);

                return Err(error.into());
            }
        }

        // Release the child now that it belongs to the correct cgroup.
        crate::ffi::finish_process(pid, start_fd, true)?;

        Ok(pid)
    }

    pub fn process_create(process: &Process, cgroup_name: &str) -> Result<Child> {
        let cgroup_name = CString::new(cgroup_name)?;
        let mut command = Command::new(process.get_command());
        command.args(process.get_args());
        
        unsafe {
            command.pre_exec(move || {
                let result = resource::ffi::ffi_attach_current_process(cgroup_name.as_ptr());

                if result != 0 {
                    return Err(std::io::Error::last_os_error());
                }

                Ok(())
            });
        }

        let child = command.spawn()?;

        Ok(child)
    }
}

pub enum RuntimeHandle {
    Process(Child),
    Docker { container_id: String },
    Custom { processes: Vec<CustomProcessHandle> },
}

pub struct CustomProcessHandle {
    pub pid: c_int,
    pub cached_state: ExecutionState,
}

enum WorkloadStateSource {
    Resolved(ExecutionState),
    Docker(String),
}

fn aggregate_process_states(states: &[ExecutionState]) -> ExecutionState {
    if states.iter().all(|s| *s == ExecutionState::Running) {
        return ExecutionState::Running;
    }

    if states.contains(&ExecutionState::Exited) {
        return ExecutionState::Exited;
    }

    if states.contains(&ExecutionState::Unknown) {
        return ExecutionState::Unknown;
    }

    if states.iter().all(|s| *s == ExecutionState::Stopped) {
        return ExecutionState::Stopped;
    }

    ExecutionState::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    use shared::models::ExecutionState;

    #[test]
    fn aggregate_all_running_processes() {
        let states = vec![ExecutionState::Running, ExecutionState::Running];

        let aggregate_state = aggregate_process_states(&states);
        assert_eq!(aggregate_state, ExecutionState::Running);
    }

    #[test]
    fn aggregate_contains_exited_process() {
        let states = vec![ExecutionState::Running, ExecutionState::Exited];

        let aggregate_state = aggregate_process_states(&states);
        assert_eq!(aggregate_state, ExecutionState::Exited);
    }

    #[test]
    fn aggregate_contains_unknown_process() {
        let states = vec![ExecutionState::Running, ExecutionState::Unknown];

        let aggregate_state = aggregate_process_states(&states);
        assert_eq!(aggregate_state, ExecutionState::Unknown);
    }

    #[test]
    fn aggregate_all_stopped_processes() {
        let states = vec![ExecutionState::Stopped, ExecutionState::Stopped];

        let aggregate_state = aggregate_process_states(&states);
        assert_eq!(aggregate_state, ExecutionState::Stopped);
    }

    //#[test]
    //fn add_workload_success() {
    //    let mut state = AgentState::new();
    //
    //    let workload_id = "test-workload".to_string();
    //    let runtime_handle = RuntimeHandle::Custom { processes: vec![], };
    //
    //    state.add_workload(workload_id.clone(), runtime_handle);
    //
    //    assert!(state.workloads.contains_key(&workload_id));
    //}
}
