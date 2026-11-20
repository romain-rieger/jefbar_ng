//! Calculs longs (analyses aux valeurs propres) exécutés dans un fil séparé.
//!
//! Un résultat n'est affiché que s'il correspond au modèle et aux réglages courants : toute
//! modification le rend « périmé » sans le détruire (annuler la modification le rétablit).

use eframe::egui;
use jefbar_core::model::{Model, SelfWeight};
use std::sync::mpsc;

/// Ce dont dépend un résultat : modèle, cas de poids propre et réglages de l'analyse.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub model: Model,
    pub sw: SelfWeight,
    pub modes: usize,
    pub subdivisions: usize,
    /// Réglage supplémentaire (fraction P/P_cr pour les vibrations sous charge).
    pub extra: u64,
}

impl Key {
    fn matches(&self, model: &Model, sw: SelfWeight, modes: usize, subdivisions: usize, extra: u64) -> bool {
        self.sw == sw && self.modes == modes && self.subdivisions == subdivisions && self.extra == extra && self.model == *model
    }
}

type Message<T> = (Key, Result<T, String>);

pub struct Job<T> {
    result: Option<(Key, T)>,
    rx: Option<mpsc::Receiver<Message<T>>>,
    /// Message de la dernière erreur (affiché dans le panneau de l'analyse).
    pub error: Option<(Key, String)>,
}

impl<T> Default for Job<T> {
    fn default() -> Self {
        Job { result: None, rx: None, error: None }
    }
}

/// Fin d'un calcul.
pub enum Event {
    Done,
    Failed(String),
}

impl<T: Send + 'static> Job<T> {
    pub fn get(&self, model: &Model, sw: SelfWeight, modes: usize, subdivisions: usize, extra: u64) -> Option<&T> {
        match &self.result {
            Some((k, r)) if k.matches(model, sw, modes, subdivisions, extra) => Some(r),
            _ => None,
        }
    }

    pub fn error_for(&self, model: &Model, sw: SelfWeight, modes: usize, subdivisions: usize, extra: u64) -> Option<&str> {
        match &self.error {
            Some((k, e)) if k.matches(model, sw, modes, subdivisions, extra) => Some(e),
            _ => None,
        }
    }

    /// Un résultat existe, éventuellement périmé.
    pub fn has_any(&self) -> bool {
        self.result.is_some()
    }

    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    pub fn start(&mut self, ctx: &egui::Context, key: Key, f: impl FnOnce(&Model) -> Result<T, String> + Send + 'static) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = f(&key.model);
            let _ = tx.send((key, r));
            ctx.request_repaint();
        });
        self.rx = Some(rx);
    }

    pub fn poll(&mut self) -> Option<Event> {
        let msg = match self.rx.as_ref()?.try_recv() {
            Ok(m) => m,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                return Some(Event::Failed("le calcul s'est interrompu (erreur interne)".into()));
            }
        };
        self.rx = None;
        let (key, r) = msg;
        Some(match r {
            Ok(v) => {
                self.result = Some((key, v));
                self.error = None;
                Event::Done
            }
            Err(e) => {
                self.error = Some((key, e.clone()));
                Event::Failed(e)
            }
        })
    }

    pub fn clear(&mut self) {
        self.result = None;
        self.error = None;
    }
}
