#![allow(non_snake_case)]

pub use fmu_from_struct::prelude::*;
use std::f64::consts::PI;
use serde::Deserialize;



pub fn wrap_angle_pi_pi(angle: f64) -> f64 {
    let mut output = angle;

    while output > PI {
        output -= 2.0 * PI;
    }
    while output < -PI {
        output += 2.0 * PI;
    }
    output
}

#[derive(Debug, Deserialize, Clone)]
pub struct AeroCoefficient {
    pub flap_angle_deg: f64,
    pub angle_of_attack_deg: f64,
    pub cl: f64,  // dimensionless coefficient
    pub cd: f64,  // dimensionless coefficient
}

#[derive(Debug, Clone)]
pub struct AeroDatabase {
    pub data: Vec<AeroCoefficient>,
    pub flap_angles: Vec<f64>,
    pub aoa_values: Vec<f64>,
}

impl AeroDatabase {
    pub fn from_coefficients(coefficients: Vec<AeroCoefficient>) -> Self {
        let mut flap_set = std::collections::HashSet::new();
        let mut aoa_set = std::collections::HashSet::new();

        for record in &coefficients {
            flap_set.insert((record.flap_angle_deg * 1000.0).round() as i64);
            aoa_set.insert((record.angle_of_attack_deg * 1000.0).round() as i64);
        }

        let mut flap_angles: Vec<f64> = flap_set.iter().map(|&x| x as f64 / 1000.0).collect();
        let mut aoa_values: Vec<f64> = aoa_set.iter().map(|&x| x as f64 / 1000.0).collect();
        flap_angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
        aoa_values.sort_by(|a, b| a.partial_cmp(b).unwrap());

        AeroDatabase {
            data: coefficients,
            flap_angles,
            aoa_values,
        }
    }

    pub fn interpolate(&self, aoa_deg: f64, flap_deg: f64) -> (f64, f64) {
        let aoa = aoa_deg.clamp(0.0, 180.0);
        let flap = flap_deg.clamp(0.0, 30.0);

        let mut aoa_low_idx = 0;
        let mut aoa_high_idx = self.aoa_values.len() - 1;
        for (i, &val) in self.aoa_values.iter().enumerate() {
            if aoa <= val {
                aoa_high_idx = i;
                aoa_low_idx = if i > 0 { i - 1 } else { 0 };
                break;
            }
        }

        let mut flap_low_idx = 0;
        let mut flap_high_idx = self.flap_angles.len() - 1;
        for (i, &val) in self.flap_angles.iter().enumerate() {
            if flap <= val {
                flap_high_idx = i;
                flap_low_idx = if i > 0 { i - 1 } else { 0 };
                break;
            }
        }

        let aoa_low = self.aoa_values[aoa_low_idx];
        let aoa_high = self.aoa_values[aoa_high_idx];
        let flap_low = self.flap_angles[flap_low_idx];
        let flap_high = self.flap_angles[flap_high_idx];

        let get_coeff = |aoa_val: f64, flap_val: f64| -> Option<&AeroCoefficient> {
            self.data.iter().find(|c| {
                (c.angle_of_attack_deg - aoa_val).abs() < 0.001 && (c.flap_angle_deg - flap_val).abs() < 0.001
            })
        };

        let c_ll = get_coeff(aoa_low, flap_low);
        let c_lh = get_coeff(aoa_low, flap_high);
        let c_hl = get_coeff(aoa_high, flap_low);
        let c_hh = get_coeff(aoa_high, flap_high);

        if let (Some(c_ll), Some(c_lh), Some(c_hl), Some(c_hh)) = (c_ll, c_lh, c_hl, c_hh) {
            let (cl, cd) = if aoa_low == aoa_high && flap_low == flap_high {
                (c_ll.cl, c_ll.cd)
            } else if aoa_low == aoa_high {
                let t = (flap - flap_low) / (flap_high - flap_low);
                (
                    c_ll.cl * (1.0 - t) + c_lh.cl * t,
                    c_ll.cd * (1.0 - t) + c_lh.cd * t,
                )
            } else if flap_low == flap_high {
                let t = (aoa - aoa_low) / (aoa_high - aoa_low);
                (
                    c_ll.cl * (1.0 - t) + c_hl.cl * t,
                    c_ll.cd * (1.0 - t) + c_hl.cd * t,
                )
            } else {
                let t_aoa = (aoa - aoa_low) / (aoa_high - aoa_low);
                let t_flap = (flap - flap_low) / (flap_high - flap_low);

                let cl_1 = c_ll.cl * (1.0 - t_aoa) + c_hl.cl * t_aoa;
                let cl_2 = c_lh.cl * (1.0 - t_aoa) + c_hh.cl * t_aoa;
                let cl = cl_1 * (1.0 - t_flap) + cl_2 * t_flap;

                let cd_1 = c_ll.cd * (1.0 - t_aoa) + c_hl.cd * t_aoa;
                let cd_2 = c_lh.cd * (1.0 - t_aoa) + c_hh.cd * t_aoa;
                let cd = cd_1 * (1.0 - t_flap) + cd_2 * t_flap;

                (cl, cd)
            };
            (cl, cd)
        } else {
            (0.0, 0.1)
        }
    }
}

// Removed global AERO_DB - now loaded from wing config

#[derive(Debug, Deserialize, Clone)]
pub struct WingConfig {
    pub wing_length_m: f64,
    pub wing_chord_m: f64,
    pub aerodynamic_center: f64,  // dimensionless (fraction of chord)
    pub boom_speed_deg_per_s: f64,
    pub flap_speed_deg_per_s: f64,
    pub boom_min_angle_deg: f64,
    pub boom_max_angle_deg: f64,
    pub flap_min_angle_deg: f64,
    pub flap_max_angle_deg: f64,
    pub aerodynamic_coefficients: Vec<AeroCoefficient>,
}

impl WingConfig {
    pub fn from_json_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: WingConfig = serde_json::from_str(&content)?;
        Ok(config)
    }

    pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Debug, Clone, Fmu)]
#[fmi_version = 3]
pub struct SailWing {
    #[parameter]
    pub air_density: f64,

    // Wing configuration loaded from JSON file
    wing_config: Option<WingConfig>,

    // Aerodynamic database built from wing config
    aero_db: Option<AeroDatabase>,

    #[input]
    pub apparent_wind_speed_ms: f64,
    pub apparent_wind_angle_rad: f64,
    pub boom_angle_order_rad: f64,
    pub flap_angle_order_rad: f64,

    #[output]
    pub boom_angle_rad: f64,
    pub flap_angle_rad: f64,
    pub force_x_kN: f64,
    pub force_y_kN: f64,
    pub force_z_kN: f64,
    pub moment_x_Nm: f64,
    pub moment_y_Nm: f64,
    pub moment_z_Nm: f64,
    pub hinge_moment_Nm: f64,
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
    pub angle_of_attack_rad: f64,
    pub error_rad: f64,
}

impl Default for SailWing {
    fn default() -> Self {
        let mut wing = Self {
            air_density: 0.0,
            wing_config: None,
            aero_db: None,
            apparent_wind_speed_ms: 10.0,
            apparent_wind_angle_rad: 0.0,
            boom_angle_order_rad: 0.0,
            flap_angle_order_rad: 0.0,
            boom_angle_rad: 0.0,
            flap_angle_rad: 0.0,
            force_x_kN: 0.0,
            force_y_kN: 0.0,
            force_z_kN: 0.0,
            moment_x_Nm: 0.0,
            moment_y_Nm: 0.0,
            moment_z_Nm: 0.0,
            hinge_moment_Nm: 0.0,
            lift_coefficient: 0.0,
            drag_coefficient: 0.0,
            angle_of_attack_rad: 0.0,
            error_rad: 0.0,
        };

        // Load wing configuration from JSON file
        if let Ok(config) = WingConfig::from_json_file("resources/wing_config.json") {
            wing.set_wing_config(config);
        }

        wing
    }
}

impl SailWing {
    pub fn load_wing_config(&mut self, config_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let config: WingConfig = WingConfig::from_json_file(config_path)?;
        self.aero_db = Some(AeroDatabase::from_coefficients(config.aerodynamic_coefficients.clone()));
        self.wing_config = Some(config);
        Ok(())
    }

    pub fn set_wing_config(&mut self, config: WingConfig) {
        self.aero_db = Some(AeroDatabase::from_coefficients(config.aerodynamic_coefficients.clone()));
        self.wing_config = Some(config);
    }

    pub fn get_wing_config(&self) -> &WingConfig {
        self.wing_config.as_ref().expect("Wing configuration not loaded. Call load_wing_config() or set_wing_config() first.")
    }

    pub fn get_aero_db(&self) -> &AeroDatabase {
        self.aero_db.as_ref().expect("Aerodynamic database not loaded. Call load_wing_config() or set_wing_config() first.")
    }
}

impl FmuFunctions for SailWing {
    fn do_step(&mut self, _current_time: f64, time_step: f64) {
        // Get wing configuration values
        let config = self.get_wing_config();
        let boom_max_speed = config.boom_speed_deg_per_s.to_radians();
        let boom_min_angle = config.boom_min_angle_deg.to_radians();
        let boom_max_angle = config.boom_max_angle_deg.to_radians();
        let flap_max_speed = config.flap_speed_deg_per_s.to_radians();
        let flap_min_angle = config.flap_min_angle_deg.to_radians();
        let flap_max_angle = config.flap_max_angle_deg.to_radians();
        let wing_length = config.wing_length_m;
        let wing_chord = config.wing_chord_m;
        let aerodynamic_center = config.aerodynamic_center;

        // Update actuator positions with rate limiting and physical constraints

        // Boom actuator dynamics
        let boom_error = self.boom_angle_order_rad - self.boom_angle_rad;
        let boom_max_delta = boom_max_speed * time_step;
        let boom_delta = boom_error.clamp(-boom_max_delta, boom_max_delta);
        let boom_new = (self.boom_angle_rad + boom_delta).clamp(boom_min_angle, boom_max_angle);
        self.boom_angle_rad = boom_new;

        // Flap actuator dynamics
        let flap_error = self.flap_angle_order_rad - self.flap_angle_rad;
        let flap_max_delta = flap_max_speed * time_step;
        let flap_delta = flap_error.clamp(-flap_max_delta, flap_max_delta);
        let flap_new = (self.flap_angle_rad + flap_delta).clamp(flap_min_angle, flap_max_angle);
        self.flap_angle_rad = flap_new;

        // Calculate angle of attack relative to apparent wind
        let awa = wrap_angle_pi_pi(self.apparent_wind_angle_rad);
        let boom_angle_wrapped = wrap_angle_pi_pi(self.boom_angle_rad);
        let aoa_rad = wrap_angle_pi_pi(awa - boom_angle_wrapped);
        self.angle_of_attack_rad = aoa_rad;
        

        // Get aerodynamic coefficients from database
        let aoa_deg = aoa_rad.to_degrees().abs(); // Ensure positive for lookup
        let flap_deg = self.flap_angle_rad.to_degrees().abs(); // Ensure positive for lookup
        let aero_db = self.get_aero_db();
        let (cl, cd) = aero_db.interpolate(aoa_deg, flap_deg);
        self.lift_coefficient = cl;
        self.drag_coefficient = cd;

        // Calculate dynamic pressure
        let dynamic_pressure = 0.5 * self.air_density * self.apparent_wind_speed_ms * self.apparent_wind_speed_ms;

        // Calculate wing area from length and chord
        let wing_area = wing_length * wing_chord;

        // Calculate aerodynamic forces in wind coordinate system
        let lift = cl * dynamic_pressure * wing_area;
        let drag = cd * dynamic_pressure * wing_area;

        // Transform forces from wind coordinates to body coordinates
        // In wind coordinates: lift is perpendicular to wind, drag is parallel to wind
        // Wind direction is opposite to apparent wind angle
        let wind_direction = awa + PI;

        // Lift force is perpendicular to wind direction (90 degrees CW)
        let lift_direction = wind_direction - PI / 2.0;

        // Force components in global coordinate system (convert to kN)
        self.force_x_kN = (drag * wind_direction.cos() + lift * lift_direction.cos()) / 1000.0;
        self.force_y_kN = (drag * wind_direction.sin() + lift * lift_direction.sin()) / 1000.0;
        self.force_z_kN = 0.0; // 2D model

        // Calculate moments about aerodynamic center
        let _moment_arm = wing_chord * (0.25 - aerodynamic_center);

        // Pitching moment about aerodynamic center (simplified model)
        // For cambered airfoils, moment coefficient typically around -0.05 to -0.15
        let cm = -0.1 * cl.abs(); // Simplified moment coefficient
        let pitching_moment = cm * dynamic_pressure * wing_area * wing_chord;

        // Moments in body coordinate system
        self.moment_x_Nm = 0.0; // Roll moment (none for 2D symmetric case)
        self.moment_y_Nm = 0.0; // Pitch moment (out of 2D plane)
        self.moment_z_Nm = pitching_moment; // Yaw moment (in 2D plane)

        // Calculate hinge moment for flap (simplified model)
        // Hinge moment coefficient typically -0.005 to -0.01 per degree of flap deflection
        let flap_area_ratio = 0.25; // Assume flap is 25% of wing area
        let chm = -0.007 * flap_deg.to_radians(); // Hinge moment coefficient
        self.hinge_moment_Nm = chm * dynamic_pressure * (wing_area * flap_area_ratio) * (wing_chord * flap_area_ratio);

        // Calculate control error (difference between desired and actual angle of attack)
        self.error_rad = aoa_rad - self.boom_angle_order_rad;
    }
}