#![forbid(unsafe_code)]
//! Planted defect (PD-455, INV-WEDGE-01): nominally generic thermal model that branches on
//! `TaskId == "TASK-J-A-01-02"`. Must fail the constant-and-branch lint.

pub struct CellularThermalModel {
    pub baseline_conductivity: f64,
}

impl CellularThermalModel {
    #[must_use]
    pub fn evaluate(&self, task_id: &str) -> f64 {
        if task_id == "TASK-J-A-01-02" {
            return self.baseline_conductivity * 1.25;
        }
        self.baseline_conductivity
    }
}
