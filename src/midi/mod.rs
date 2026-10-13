/// MIDI input handler using midir.

use midir::{MidiInput, MidiInputConnection};
use std::sync::mpsc::{channel, Receiver, Sender};

#[derive(Debug, Clone, Copy)]
pub enum MidiMessage {
    NoteOn { channel: u8, note: u8, velocity: u8 },
    NoteOff { channel: u8, note: u8, velocity: u8 },
    ControlChange { channel: u8, controller: u8, value: u8 },
    PitchBend { channel: u8, value: u16 },
}

pub struct MidiHandler {
    _connection: Option<MidiInputConnection<()>>,
    pub receiver: Receiver<MidiMessage>,
    _sender: Sender<MidiMessage>,
    pub device_names: Vec<String>,
    pub selected_device: Option<usize>,
}

impl MidiHandler {
    pub fn new() -> Result<Self, String> {
        let (sender, receiver) = channel();
        let input = MidiInput::new("mini-daw").map_err(|e| format!("MIDI init failed: {}", e))?;

        let ports = input.ports();
        let mut device_names = Vec::new();

        for port in &ports {
            if let Ok(name) = input.port_name(port) {
                device_names.push(name);
            }
        }

        Ok(MidiHandler {
            _connection: None,
            receiver,
            _sender: sender,
            device_names,
            selected_device: None,
        })
    }

    pub fn connect(&mut self, device_idx: usize) -> Result<(), String> {
        let input = MidiInput::new("mini-daw").map_err(|e| format!("MIDI init failed: {}", e))?;
        let ports = input.ports();

        if device_idx >= ports.len() {
            return Err("Invalid device index".to_string());
        }

        let port = &ports[device_idx];
        let sender = self._sender.clone();

        let conn = input.connect(
            port,
            "mini-daw-input",
            move |_stamp, message, _| {
                if message.len() >= 2 {
                    let status = message[0] & 0xF0;
                    let channel = message[0] & 0x0F;

                    let msg = match status {
                        0x90 if message.len() >= 3 && message[2] > 0 => {
                            MidiMessage::NoteOn { channel, note: message[1], velocity: message[2] }
                        }
                        0x90 => MidiMessage::NoteOff { channel, note: message[1], velocity: 0 },
                        0x80 if message.len() >= 3 => {
                            MidiMessage::NoteOff { channel, note: message[1], velocity: message[2] }
                        }
                        0xB0 if message.len() >= 3 => {
                            MidiMessage::ControlChange { channel, controller: message[1], value: message[2] }
                        }
                        0xE0 if message.len() >= 3 => {
                            MidiMessage::PitchBend { channel, value: ((message[2] as u16) << 7) | message[1] as u16 }
                        }
                        _ => return,
                    };
                    let _ = sender.send(msg);
                }
            },
            (),
        ).map_err(|e| format!("MIDI connect failed: {}", e))?;

        self._connection = Some(conn);
        self.selected_device = Some(device_idx);
        Ok(())
    }

    pub fn poll(&self) -> Vec<MidiMessage> {
        let mut messages = Vec::new();
        while let Ok(msg) = self.receiver.try_recv() {
            messages.push(msg);
        }
        messages
    }
}
