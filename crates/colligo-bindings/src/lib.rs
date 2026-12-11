//! Thin foreign-language handles. No organization or collection rules here.
use colligo_framework::{Session, COMMANDS};

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    pub struct Operation(Session);
    #[wasm_bindgen]
    impl Operation {
        #[wasm_bindgen(constructor)]
        pub fn new(request: &str) -> Self {
            Self(Session::begin(request))
        }
        pub fn current(&self) -> String {
            self.0.current()
        }
        pub fn resume(&mut self, reply: &str) -> String {
            self.0.resume(reply)
        }
    }
    #[wasm_bindgen]
    pub fn command_table() -> String {
        COMMANDS.to_owned()
    }
}

#[cfg(not(target_arch = "wasm32"))]
uniffi::setup_scaffolding!();
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::sync::{Arc, Mutex};
    #[derive(uniffi::Object)]
    pub struct Operation(Mutex<Session>);
    #[uniffi::export]
    impl Operation {
        #[uniffi::constructor]
        pub fn new(request: String) -> Arc<Self> {
            Arc::new(Self(Mutex::new(Session::begin(&request))))
        }
        pub fn current(&self) -> String {
            self.0.lock().unwrap().current()
        }
        pub fn resume(&self, reply: String) -> String {
            self.0.lock().unwrap().resume(&reply)
        }
    }
    #[uniffi::export]
    pub fn command_table() -> String {
        COMMANDS.to_owned()
    }
}
