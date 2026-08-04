use std::thread::JoinHandle;

pub struct EnkiThreads {
    pub camera: JoinHandle<()>,
    pub inference: JoinHandle<()>,
    pub core: JoinHandle<()>,
    pub output: JoinHandle<()>,
}
