use felis_core::*;
use pyo3::{exceptions::PyValueError, prelude::*};
#[pyclass(name = "Cat")]
struct Cat(Engine);
#[pymethods]
impl Cat {
    #[new]
    #[pyo3(signature=(scale=1.0,stride=0.32,lift=0.032,height=0.055,memory=true,lock=true,dynamics=true,articulate=true))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        scale: f32,
        stride: f32,
        lift: f32,
        height: f32,
        memory: bool,
        lock: bool,
        dynamics: bool,
        articulate: bool,
    ) -> PyResult<Self> {
        let s = Settings {
            scale,
            stride,
            lift,
            height,
            memory,
            lock,
            dynamics,
            articulate,
        };
        if !s.valid() {
            return Err(PyValueError::new_err(
                "invalid scale, stride, lift or height",
            ));
        }
        Ok(Self(Engine::new(s)))
    }
    #[pyo3(signature=(speed=0.,turn=0.,look=0.,sit=0.))]
    fn step(&mut self, speed: f32, turn: f32, look: f32, sit: f32) -> PyResult<()> {
        let i = Intent {
            speed,
            turn,
            look,
            sit,
        };
        if !i.valid() {
            return Err(PyValueError::new_err("intent must be finite"));
        }
        self.0.step(i);
        Ok(())
    }
    fn seek(&mut self, tick: usize) {
        self.0 = replay(self.0.settings, tick)
    }
    fn advance(&mut self) -> bool {
        if self.0.tick >= END {
            return false;
        }
        self.0.advance();
        true
    }
    fn contacts(&self) -> [bool; 4] {
        self.0.frame().contacts
    }
    fn pose(&self) -> String {
        serde_json::to_string(&self.0.frame()).unwrap()
    }
    fn parts(&self) -> String {
        serde_json::to_string(&self.0.frame().parts()).unwrap()
    }
    fn evaluate(&self) -> String {
        serde_json::to_string(&qa::measure(self.0.settings)).unwrap()
    }
}
#[pymodule]
fn felis(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Cat>()?;
    m.add("COLORS", COLORS)?;
    m.add("HZ", HZ)?;
    m.add("END", END)?;
    Ok(())
}
