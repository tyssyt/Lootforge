use crate::prelude::*;
use crate::game::Game;
use crate::storage::ser::ValidatedBytes;
use crate::storage::ser_v1;

#[apply(Enum)]
#[derive(PartialEq)]
pub enum LoadingState<L,D> {
    None,
    Loading(L),
    Done(D),
}
pub trait Store {
    fn initializing(&mut self) -> bool;
    fn file_names(&self) -> Vec<String>;

    fn start_save(&mut self, file_name: String, bytes: Vec<u8>);
    fn saving(&mut self) -> Option<String>;

    fn start_load(&mut self, file_name: Vec<String>);
    fn loading(&mut self) -> LoadingState<Vec<String>, Vec<Vec<u8>>>;
}

#[derive(Debug)]
pub struct StorageManager {
    #[cfg(target_arch = "wasm32")]
    store: super::web::WebStore,
    #[cfg(not(target_arch = "wasm32"))]
    store: super::native::NativeStore,

    save0: bool,
    pub load_quicksaves_after_init: bool,
}
impl Default for StorageManager {
    fn default() -> Self {
        #[cfg(target_arch = "wasm32")]
        return Self { store: super::web::WebStore::new(), save0: true, load_quicksaves_after_init: false };
        #[cfg(not(target_arch = "wasm32"))]
        return Self { store: super::native::NativeStore::new(), save0: true, load_quicksaves_after_init: false };
    }
}

impl StorageManager {
    pub fn saving(&mut self) -> bool {
        self.store.saving().is_some()
    }

    pub fn maybe_save(&mut self, game: &mut Game) {
        if self.saving() || !game.model.timekeeper.needs_save() {
            return;
        }
        self.def_save(game);
    }

    pub fn def_save(&mut self, game: &mut Game) {
        let epoch_millis = game.model.timekeeper.save_now();

        if self.save0 {
            self.save_game("auto0.save".to_owned(), game, epoch_millis);
            self.save0 = false;
        } else {
            self.save_game("auto1.save".to_owned(), game, epoch_millis);
            self.save0 = true;
        }
    }

    fn save_game(&mut self, file_name: String, game: &Game, epoch_millis: u64) {
        let bytes = ser_v1::ser(game, epoch_millis);
        self.save_bytes(file_name, bytes);
    }
    
    fn save_bytes(&mut self, file_name: String, bytes: Vec<u8>) {
        info!("saving to {}", file_name);
        // TODO compress but also that should be async...
        
        self.store.start_save(file_name, bytes);
    }

    pub fn loading(&mut self, game: &mut Game) -> LoadingState<(),()> {
        if self.store.initializing() {
            return LoadingState::Loading(());
        }

        let loading = self.store.loading();

        if loading == LoadingState::None && self.load_quicksaves_after_init {
            self.load_quicksaves_after_init = false;

            if !self.start_loading_quicksaves() {
                game.start_fresh();
                return LoadingState::Done(());
            }
            return LoadingState::Loading(());
        }

        match loading {
            LoadingState::None => LoadingState::None,
            LoadingState::Loading(_) => LoadingState::Loading(()),
            LoadingState::Done(bytes) => {
                if let Some(loaded_game) = self.load_saves(bytes) {
                    self.manage_saves();
                    *game = loaded_game;
                    info!("load successful");
                } else {
                    warn!("Failed to load last save, starting new game");
                    game.start_fresh();
                }
                LoadingState::Done(())
            },
        }
    }

    fn start_loading_quicksaves(&mut self) -> bool {
        let quicksaves: Vec<_> = self.store.file_names()
            .into_iter()
            .filter(|save| save.starts_with("auto"))
            .collect();

        if quicksaves.is_empty() {
            info!("no quicksave found, starting new game");
            return false;
        }

        info!("loading {:?}", &quicksaves);
        self.store.start_load(quicksaves);
        true
    }

    fn load_saves(&self, bytes: Vec<Vec<u8>>) -> Option<Game> {
        // TODO decompress
        bytes.into_iter()
            .filter_map(|bytes| ValidatedBytes::validate(bytes))
            .max_by_key(|v| (v.version, v.ts))
            .and_then(|v| match v.version {
                1 => ser_v1::deser(&v.bytes),
                _ => panic!(),
            })
    }

    fn manage_saves(&mut self) {}
    // then it copies the loaded autosave to a timestamped file (only if it does not exist? because if shit fails we might load more then once)
    
    // then it deletes the oldest timestamped file if there are more then 10
    // but I guess I can keep 1 a month?
    
    // after the timeskip we will automatically do the first autosave
    
    // Problem scenario: shit is broke and user keeps reloading, overwriting the last 10 saves
    
    // we keep
    // the newest save
    // the newest save older 1h
    // the newest save older 3h
    // the newest save older 6h
    // the newest save older 12h
    // the newest save older 24h
    // the newest save older 48h
    // the newest save older 120h
    // the newest save older 240h
}

