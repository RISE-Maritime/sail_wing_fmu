#![allow(non_snake_case)]

pub use fmu_from_struct::prelude::*;
use std::{f64::consts::PI};

mod aerodatabase;
pub use aerodatabase::{AeroCoefficient, AeroDatabase};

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

#[derive(Debug, Clone, Fmu, Default)]
#[fmi_version = 3]
pub struct SailWing {
    #[parameter]
    pub wing_length_m: f64,
    pub wing_chord_m: f64,
    pub boom_speed_deg_per_s: f64,
    pub flap_speed_deg_per_s: f64,

    // Aerodynamic database
    aero_db: AeroDatabase,

    #[input]
    pub apparent_wind_speed_ms: f64,
    pub apparent_wind_angle_rad: f64,
    pub boom_angle_order_rad: f64,
    pub flap_angle_order_rad: f64,

    #[output]
    pub boom_angle_rad: f64,
    pub flap_angle_rad: f64,
    pub force_x_N: f64,
    pub force_y_N: f64,
    pub force_z_N: f64,
    pub lift_coefficient: f64,
    pub drag_coefficient: f64,
    pub angle_of_attack_rad: f64,
}


impl FmuFunctions for SailWing {
    fn do_step(&mut self, _current_time: f64, time_step: f64) {
        // Get wing configuration values from input parameters
        let boom_max_speed = self.boom_speed_deg_per_s.to_radians();
        let flap_max_speed = self.flap_speed_deg_per_s.to_radians();
        let flap_max_angle = self.aero_db.flap_max_angle_deg.to_radians();
        let wing_length = self.wing_length_m;
        let wing_chord = self.wing_chord_m;

        // Update actuator positions with rate limiting and physical constraints

        // Boom actuator dynamics
        let boom_error = self.boom_angle_order_rad - self.boom_angle_rad;
        let boom_max_delta = boom_max_speed * time_step;
        let boom_delta = boom_error.clamp(-boom_max_delta, boom_max_delta);
        let boom_new = (self.boom_angle_rad + boom_delta) % (2.0 * PI); 
        self.boom_angle_rad = boom_new;

        // Flap actuator dynamics
        let flap_error = self.flap_angle_order_rad - self.flap_angle_rad;
        let flap_max_delta = flap_max_speed * time_step;
        let flap_delta = flap_error.clamp(-flap_max_delta, flap_max_delta);
        let flap_new = (self.flap_angle_rad + flap_delta).clamp(-flap_max_angle, flap_max_angle);
        self.flap_angle_rad = flap_new;

        // Calculate angle of attack relative to apparent wind
        let aoa_rad = (self.apparent_wind_angle_rad - self.boom_angle_rad) % (2.0 * PI);
        self.angle_of_attack_rad = aoa_rad;
        

        // Get aerodynamic coefficients from database
        let lookup_aoa_angle = if self.flap_angle_rad < 0.0 {
            360.0 - aoa_rad.to_degrees()
        } else {
            aoa_rad.to_degrees()
        };
        let lookup_flap_angle = self.flap_angle_rad.to_degrees().abs(); // Ensure positive for lookup
        let (cx, cy_) = self.aero_db.interpolate(lookup_aoa_angle, lookup_flap_angle);
        let sign_y = if self.flap_angle_rad < 0.0 { -1.0 } else { 1.0 };
        let cy = cy_ * sign_y;
        self.lift_coefficient = cy;
        self.drag_coefficient = cx;

        // Calculate dynamic pressure
        let air_density_kg_per_m3 = 1.225; // Standard sea level
        let dynamic_pressure = 0.5 * air_density_kg_per_m3 * self.apparent_wind_speed_ms * self.apparent_wind_speed_ms;

        // Calculate wing area from length and chord
        let wing_area = wing_length * wing_chord;

        // Calculate aerodynamic forces in wing coordinate system
        let wing_force_x = cx * dynamic_pressure * wing_area;
        let wing_force_y = cy * dynamic_pressure * wing_area;

        // Transform forces from wing coordinates to body coordinates
        // Wing coordinates: x is along the chord, y is perpendicular to chord
        // Body coordinates: x is forward, y is starboard
        // The rotation is given by the boom angle.
        // The transformation uses 2D rotation matrix with angle positive if counter clockwise
        // Note the negative sign for force_x_N to account for direction
        self.force_x_N = -1.0*wing_force_x*self.boom_angle_rad.cos() - wing_force_y * self.boom_angle_rad.sin();
        self.force_y_N = wing_force_x*self.boom_angle_rad.sin() + wing_force_y * self.boom_angle_rad.cos();
        self.force_z_N = 0.0; // 2D model

    }

}