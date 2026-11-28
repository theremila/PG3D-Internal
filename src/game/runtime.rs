use crate::il2cpp::Il2CppApi;
use crate::sdk::Pg3dSdk;

#[derive(Default)]
pub struct GameRuntime {
    api: Option<Il2CppApi>,
    sdk: Option<Pg3dSdk>,
}

impl GameRuntime {
    pub fn ensure_initialized(&mut self) -> bool {
        if self.sdk.is_some() {
            return true;
        }

        let api = match &self.api {
            Some(a) => a,
            None => {
                let Some(loaded) = Il2CppApi::load() else {
                    return false;
                };
                self.api = Some(loaded);
                self.api.as_ref().unwrap()
            }
        };

        let Some(sdk) = Pg3dSdk::resolve(api) else {
            return false;
        };
        self.sdk = Some(sdk);
        true
    }

    pub fn api(&self) -> Option<&Il2CppApi> {
        self.api.as_ref()
    }

    pub fn sdk(&self) -> Option<&Pg3dSdk> {
        self.sdk.as_ref()
    }
}
