use super::keycodes::{KeyCode, Modifier};

#[derive(Debug, Clone, PartialEq)]
pub enum Binding {
    KeyPress(KeyCode),
    ModifierPress(Modifier),
    MomentaryLayer(usize),
    ToggleLayer(usize),
    Transparent,
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EngineOutput {
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    ModifierDown(Modifier),
    ModifierUp(Modifier),
}

#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    pub bindings: Vec<Binding>,
}

pub struct KeymapEngine {
    layers: Vec<Layer>,
    active_layers: Vec<bool>,
    num_keys: usize,
    held_bindings: Vec<Option<Binding>>,
}

impl KeymapEngine {
    pub fn new(layers: Vec<Layer>, num_keys: usize) -> Self {
        let num_layers = layers.len();
        let mut active_layers = vec![false; num_layers];
        if num_layers > 0 {
            active_layers[0] = true;
        }
        Self { layers, active_layers, num_keys, held_bindings: vec![None; num_keys] }
    }

    pub fn resolve_binding(&self, position: usize) -> &Binding {
        for layer_idx in (0..self.layers.len()).rev() {
            if !self.active_layers[layer_idx] { continue; }
            if let Some(binding) = self.layers[layer_idx].bindings.get(position) {
                if *binding != Binding::Transparent { return binding; }
            }
        }
        &Binding::None
    }

    pub fn process_press(&mut self, position: usize) -> Vec<EngineOutput> {
        let binding = self.resolve_binding(position).clone();
        let mut outputs = Vec::new();
        match &binding {
            Binding::KeyPress(kc) => outputs.push(EngineOutput::KeyDown(*kc)),
            Binding::ModifierPress(m) => outputs.push(EngineOutput::ModifierDown(*m)),
            Binding::MomentaryLayer(idx) => {
                if let Some(active) = self.active_layers.get_mut(*idx) { *active = true; }
            }
            Binding::ToggleLayer(idx) => {
                if let Some(active) = self.active_layers.get_mut(*idx) { *active = !*active; }
            }
            Binding::Transparent | Binding::None => {}
        }
        self.held_bindings[position] = Some(binding);
        outputs
    }

    pub fn process_release(&mut self, position: usize) -> Vec<EngineOutput> {
        let mut outputs = Vec::new();
        if let Some(binding) = self.held_bindings[position].take() {
            match &binding {
                Binding::KeyPress(kc) => outputs.push(EngineOutput::KeyUp(*kc)),
                Binding::ModifierPress(m) => outputs.push(EngineOutput::ModifierUp(*m)),
                Binding::MomentaryLayer(idx) => {
                    if let Some(active) = self.active_layers.get_mut(*idx) { *active = false; }
                }
                _ => {}
            }
        }
        outputs
    }

    pub fn active_layer_name(&self) -> &str {
        for idx in (0..self.layers.len()).rev() {
            if self.active_layers[idx] { return &self.layers[idx].name; }
        }
        "None"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use Modifier::*;

    fn two_layer_keymap() -> KeymapEngine {
        let base = Layer {
            name: "Base".into(),
            bindings: vec![
                Binding::KeyPress(Q), Binding::KeyPress(W), Binding::KeyPress(E),
                Binding::KeyPress(R), Binding::KeyPress(T), Binding::MomentaryLayer(1),
            ],
        };
        let lower = Layer {
            name: "Lower".into(),
            bindings: vec![
                Binding::KeyPress(Num1), Binding::KeyPress(Num2), Binding::KeyPress(Num3),
                Binding::Transparent, Binding::Transparent, Binding::Transparent,
            ],
        };
        KeymapEngine::new(vec![base, lower], 6)
    }

    #[test]
    fn test_basic_keypress() {
        let mut engine = two_layer_keymap();
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Q)]);
    }

    #[test]
    fn test_key_release() {
        let mut engine = two_layer_keymap();
        engine.process_press(0);
        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::KeyUp(Q)]);
    }

    #[test]
    fn test_momentary_layer_activation() {
        let mut engine = two_layer_keymap();
        let out = engine.process_press(5);
        assert!(out.is_empty());
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Num1)]);
        assert_eq!(engine.active_layer_name(), "Lower");
    }

    #[test]
    fn test_momentary_layer_deactivation() {
        let mut engine = two_layer_keymap();
        engine.process_press(5);
        engine.process_press(0);
        engine.process_release(5);
        let out = engine.process_press(1);
        assert_eq!(out, vec![EngineOutput::KeyDown(W)]);
        assert_eq!(engine.active_layer_name(), "Base");
    }

    #[test]
    fn test_transparent_falls_through() {
        let mut engine = two_layer_keymap();
        engine.process_press(5);
        let out = engine.process_press(3);
        assert_eq!(out, vec![EngineOutput::KeyDown(R)]);
    }

    #[test]
    fn test_release_routes_to_original_binding() {
        let mut engine = two_layer_keymap();
        engine.process_press(5);
        engine.process_press(0);
        engine.process_release(5);
        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::KeyUp(Num1)]);
    }

    #[test]
    fn test_toggle_layer() {
        let base = Layer { name: "Base".into(), bindings: vec![Binding::KeyPress(A), Binding::ToggleLayer(1)] };
        let upper = Layer { name: "Upper".into(), bindings: vec![Binding::KeyPress(Num1), Binding::ToggleLayer(1)] };
        let mut engine = KeymapEngine::new(vec![base, upper], 2);
        engine.process_press(1); engine.process_release(1);
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Num1)]);
        engine.process_release(0);
        engine.process_press(1); engine.process_release(1);
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(A)]);
    }

    #[test]
    fn test_modifier_press_and_release() {
        let base = Layer { name: "Base".into(), bindings: vec![Binding::ModifierPress(LeftShift), Binding::KeyPress(A)] };
        let mut engine = KeymapEngine::new(vec![base], 2);
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::ModifierDown(LeftShift)]);
        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::ModifierUp(LeftShift)]);
    }
}
