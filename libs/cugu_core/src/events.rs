//! P6: qué se informa y cuándo. Una reconexión no es un inicio nuevo ni un fin.

#[derive(Default)]
pub struct Events {
    started: bool,
    ended: bool,
}

impl Events {
    /// El equipo ha aceptado la conexión. `true` si hay que informar del inicio.
    pub fn on_connected(&mut self) -> bool {
        let report = !self.started && !self.ended;
        self.started = true;
        report
    }

    /// La ventana se ha cerrado. `true` si hay que informar del fin, haya
    /// llegado a conectar o no: en ambos casos la sesión ha terminado.
    pub fn on_closed(&mut self) -> bool {
        !std::mem::replace(&mut self.ended, true)
    }

    pub fn is_ended(&self) -> bool {
        self.ended
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnections_report_a_single_start_and_end() {
        let mut e = Events::default();
        assert!(e.on_connected());
        assert!(!e.on_connected());
        assert!(!e.is_ended());
        assert!(e.on_closed());
        assert!(!e.on_closed());
        assert!(!e.on_connected());
    }

    #[test]
    fn a_session_that_never_connected_also_ends() {
        let mut e = Events::default();
        assert!(e.on_closed());
        assert!(!e.on_connected());
    }
}
