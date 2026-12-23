use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActionVector { pub combination_id: String, pub n_kn: f64, pub vx_kn: f64, pub vy_kn: f64, pub mz_knm: f64 }
impl ActionVector { pub fn validate(&self) -> Result<(), &'static str> { if self.combination_id.trim().is_empty() { return Err("Combination identity is required"); } if ![self.n_kn,self.vx_kn,self.vy_kn,self.mz_knm].iter().all(|v| v.is_finite()) { return Err("Actions must be finite numbers"); } Ok(()) } }
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() { tauri::Builder::default().run(tauri::generate_context!()).expect("error while running Steel Connect"); }
#[cfg(test)] mod tests { use super::*; #[test] fn keeps_combination_identity() { let a=ActionVector{combination_id:"ULS-01".into(),n_kn:1.0,vx_kn:2.0,vy_kn:3.0,mz_knm:4.0}; assert_eq!(a.validate(),Ok(())); assert_eq!(a.combination_id,"ULS-01"); } #[test] fn rejects_non_finite_actions() { let a=ActionVector{combination_id:"ULS-01".into(),n_kn:f64::NAN,vx_kn:0.0,vy_kn:0.0,mz_knm:0.0}; assert!(a.validate().is_err()); } }
