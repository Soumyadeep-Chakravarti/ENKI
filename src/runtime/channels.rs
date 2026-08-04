use std::sync::mpsc::{Receiver, Sender};

use crate::hand::state::HandState;

pub struct Frame;

pub struct Landmarks;

pub struct EnkiChannels {
    pub frame_tx: Sender<Frame>,
    pub frame_rx: Receiver<Frame>,

    pub landmark_tx: Sender<Landmarks>,
    pub landmark_rx: Receiver<Landmarks>,

    pub state_tx: Sender<HandState>,
    pub state_rx: Receiver<HandState>,
}
