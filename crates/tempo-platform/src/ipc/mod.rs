#[cfg(windows)]
pub mod windows;

use tempo_ipc::IpcClient;

pub fn create_client() -> Box<dyn IpcClient> {
    #[cfg(windows)]
    {
        Box::new(windows::WindowsIpcClient::new())
    }
}
