use ::SailWing::*;
use std::f64::consts::PI;
use more_asserts::*;

#[test]
fn test_wrap_angle_pi_pi() {
    let result = wrap_angle_pi_pi(0.0);
    assert_eq!(result, 0.0);

    let result = wrap_angle_pi_pi(2.0 * PI);
    assert_eq!(result, 0.0);

    let result = wrap_angle_pi_pi(-2.0 * PI);
    assert_eq!(result, 0.0);
}

#[test]
fn test_sail_wing_do_step() {
    let aero_coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cl: 0.0, cd: 0.02 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 45.0, cl: 0.64, cd: 0.14 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 90.0, cl: 0.0, cd: 0.635 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 270.0, cl: 0.0, cd: 0.635 },  // 270° equivalent to -90°
        AeroCoefficient { flap_angle_deg: 15.0, angle_of_attack_deg: 0.0, cl: 0.15, cd: 0.025 },
        AeroCoefficient { flap_angle_deg: 15.0, angle_of_attack_deg: 45.0, cl: 0.8, cd: 0.17 },
        AeroCoefficient { flap_angle_deg: 15.0, angle_of_attack_deg: 90.0, cl: 0.15, cd: 0.715 },
        AeroCoefficient { flap_angle_deg: 15.0, angle_of_attack_deg: 270.0, cl: 0.15, cd: 0.715 },
    ];
    let config = WingConfig {
        wing_length_m: 5.0,
        wing_chord_m: 2.0,
        aerodynamic_center: 0.25,
        boom_speed_deg_per_s: 57.3,  // ~1 rad/s in deg/s
        flap_speed_deg_per_s: 114.6,  // ~2 rad/s in deg/s
        boom_min_angle_deg: -90.0,
        boom_max_angle_deg: 90.0,
        flap_min_angle_deg: -30.0,
        flap_max_angle_deg: 30.0,
        aerodynamic_coefficients: aero_coeffs,
    };

    let mut wing = SailWing::default();
    wing.set_wing_config(config);
    wing.air_density = 1.225;
    wing.apparent_wind_speed_ms = 10.0;

    // Test with crosswind (90 degrees apparent wind angle)
    wing.apparent_wind_angle_rad = 90.0_f64.to_radians();
    wing.do_step(0.0, 0.1);
    assert_ne!(wing.force_x_kN.abs(), 0.0);
    assert_gt!(wing.drag_coefficient, 0.0);
    // For 90 degree wind angle and 0 boom angle, we should have 90 degree AoA
    assert_eq!(wing.angle_of_attack_rad.to_degrees().abs(), 90.0);

    // Test with different wind angle
    wing.apparent_wind_angle_rad = -90.0_f64.to_radians();
    wing.do_step(0.0, 0.1);
    assert_ne!(wing.force_y_kN, 0.0);

    // Test with flap deflection and moderate angle of attack
    wing.apparent_wind_angle_rad = 45.0_f64.to_radians();
    wing.flap_angle_order_rad = 15.0_f64.to_radians();
    wing.do_step(0.0, 0.1);
    assert_ne!(wing.hinge_moment_Nm, 0.0);
    assert_gt!(wing.lift_coefficient.abs(), 0.0); // Should have lift at 45 degrees AoA
}

#[test]
fn test_aero_database_loading() {
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cl: 0.0, cd: 0.02 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 10.0, cl: 0.2, cd: 0.025 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);
    assert_eq!(db.data.len(), 2);
    assert_eq!(db.flap_angles.len(), 1);
    assert_eq!(db.aoa_values.len(), 2);
}

#[test]
fn test_aero_interpolation() {
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 40.0, cl: 0.78, cd: 0.125 },
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 50.0, cl: 0.78, cd: 0.195 },
        AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 40.0, cl: 0.93, cd: 0.157 },
        AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 50.0, cl: 0.93, cd: 0.240 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);
    let (cl, cd) = db.interpolate(45.0, 15.0);
    assert_gt!(cl, 0.0);
    assert_gt!(cd, 0.0);
}

#[test]
fn test_actuator_rate_limiting() {
    let aero_coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cl: 0.0, cd: 0.02 },
    ];
    let config = WingConfig {
        wing_length_m: 5.0,
        wing_chord_m: 2.0,
        aerodynamic_center: 0.25,
        boom_speed_deg_per_s: 28.6,  // 0.5 rad/s in deg/s
        flap_speed_deg_per_s: 57.3,  // 1.0 rad/s in deg/s
        boom_min_angle_deg: -90.0,
        boom_max_angle_deg: 90.0,
        flap_min_angle_deg: -30.0,
        flap_max_angle_deg: 30.0,
        aerodynamic_coefficients: aero_coeffs,
    };

    let mut wing = SailWing::default();
    wing.set_wing_config(config);
    wing.air_density = 1.225;
    wing.boom_angle_order_rad = 45.0_f64.to_radians();  // Large command
    wing.flap_angle_order_rad = 20.0_f64.to_radians();  // Large command

    let time_step = 0.1;  // 0.1 second

    // After one step, should move by max_speed * time_step
    wing.do_step(0.0, time_step);
    let config = wing.get_wing_config();
    let expected_boom_delta = config.boom_speed_deg_per_s.to_radians() * time_step;  // 0.05 rad
    let expected_flap_delta = config.flap_speed_deg_per_s.to_radians() * time_step;  // 0.1 rad

    assert_eq!(wing.boom_angle_rad, expected_boom_delta);
    assert_eq!(wing.flap_angle_rad, expected_flap_delta);

    // Should not reach the commanded position in one step
    assert_lt!(wing.boom_angle_rad, wing.boom_angle_order_rad);
    assert_lt!(wing.flap_angle_rad, wing.flap_angle_order_rad);
}

#[test]
fn test_actuator_limits() {
    let aero_coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cl: 0.0, cd: 0.02 },
    ];
    let config = WingConfig {
        wing_length_m: 5.0,
        wing_chord_m: 2.0,
        aerodynamic_center: 0.25,
        boom_speed_deg_per_s: 573.0,  // Very fast (10 rad/s in deg/s)
        flap_speed_deg_per_s: 573.0,  // Very fast (10 rad/s in deg/s)
        boom_min_angle_deg: -45.0,
        boom_max_angle_deg: 45.0,
        flap_min_angle_deg: -15.0,
        flap_max_angle_deg: 15.0,
        aerodynamic_coefficients: aero_coeffs,
    };

    let mut wing = SailWing::default();
    wing.set_wing_config(config);
    wing.air_density = 1.225;
    wing.boom_angle_order_rad = 90.0_f64.to_radians();  // Beyond limit
    wing.flap_angle_order_rad = -45.0_f64.to_radians(); // Beyond limit

    wing.do_step(0.0, 1.0);  // Large time step

    // Should be clamped to limits
    let config = wing.get_wing_config();
    assert_eq!(wing.boom_angle_rad, config.boom_max_angle_deg.to_radians());
    assert_eq!(wing.flap_angle_rad, config.flap_min_angle_deg.to_radians());
}

#[test]
fn test_wing_config_json_loading() {
    let json_config = r#"{
        "wing_length_m": 8.0,
        "wing_chord_m": 3.0,
        "aerodynamic_center": 0.3,
        "boom_speed_deg_per_s": 85.9,
        "flap_speed_deg_per_s": 143.2,
        "boom_min_angle_deg": -68.8,
        "boom_max_angle_deg": 68.8,
        "flap_min_angle_deg": -22.9,
        "flap_max_angle_deg": 22.9,
        "aerodynamic_coefficients": [
            {"flap_angle_deg": 0.0, "angle_of_attack_deg": 0.0, "cl": 0.0, "cd": 0.02},
            {"flap_angle_deg": 0.0, "angle_of_attack_deg": 45.0, "cl": 0.64, "cd": 0.14}
        ]
    }"#;

    let config = WingConfig::from_json_str(json_config).unwrap();
    assert_eq!(config.wing_length_m, 8.0);
    assert_eq!(config.wing_chord_m, 3.0);
    assert_eq!(config.aerodynamic_center, 0.3);
    assert_eq!(config.boom_speed_deg_per_s, 85.9);
    assert_eq!(config.flap_speed_deg_per_s, 143.2);
    assert_eq!(config.boom_min_angle_deg, -68.8);
    assert_eq!(config.boom_max_angle_deg, 68.8);
    assert_eq!(config.flap_min_angle_deg, -22.9);
    assert_eq!(config.flap_max_angle_deg, 22.9);
    assert_eq!(config.aerodynamic_coefficients.len(), 2);

    let mut wing = SailWing::default();
    wing.set_wing_config(config);
    wing.air_density = 1.225;

    // Test that the wing can use the loaded configuration
    wing.do_step(0.0, 0.1);
    // Note: Default instantiation already loads config, so force may not be zero
}

#[test]
fn test_wing_config_file_loading() {
    let mut wing = SailWing::default();
    wing.load_wing_config("resources/wing_config.json").unwrap();
    wing.air_density = 1.225;

    // Test that the wing can use the file-loaded configuration
    wing.do_step(0.0, 0.1);

    // Check that config was loaded correctly
    let config = wing.get_wing_config();
    assert_eq!(config.wing_length_m, 5.0);
    assert_eq!(config.wing_chord_m, 2.0);
    assert_eq!(config.aerodynamic_coefficients.len(), 72); // All coefficients from file
}

#[test]
fn test_lift_drag_coefficient_plots() {
    use plotters::prelude::*;
    use std::fs;

    // Create output directory if it doesn't exist
    fs::create_dir_all("tests/output").unwrap();

    // Load wing configuration from JSON file
    let mut wing = SailWing::default();
    wing.load_wing_config("resources/wing_config.json").unwrap();
    wing.air_density = 1.225;

    // Test different flap angles
    let flap_angles: Vec<f64> = vec![0.0, 10.0, 15.0, 20.0, 30.0];

    // Angle of attack range (-90 to 90 degrees)
    let aoa_range: Vec<f64> = (-90..=90).step_by(5).map(|a| a as f64).collect();

    // Storage for coefficient data
    let mut cl_data: Vec<(f64, f64, f64)> = Vec::new(); // (aoa_deg, flap_deg, cl)
    let mut cd_data: Vec<(f64, f64, f64)> = Vec::new(); // (aoa_deg, flap_deg, cd)

    // Generate coefficient data
    for &flap_deg in &flap_angles {
        for &aoa_deg in &aoa_range {
            // Set up wing state
            wing.apparent_wind_speed_ms = 10.0;
            wing.apparent_wind_angle_rad = aoa_deg.to_radians();
            wing.boom_angle_rad = 0.0; // Keep boom at zero
            wing.flap_angle_rad = flap_deg.to_radians();
            wing.boom_angle_order_rad = 0.0;
            wing.flap_angle_order_rad = flap_deg.to_radians();

            // Run simulation step
            wing.do_step(0.0, 0.1);

            // Store coefficient data
            // Note: The actual angle of attack calculated in do_step might differ
            // For negative AoA, lift coefficient should be negated for proper symmetry
            let cl = if aoa_deg < 0.0 { -wing.lift_coefficient } else { wing.lift_coefficient };
            cl_data.push((aoa_deg, flap_deg, cl));
            cd_data.push((aoa_deg, flap_deg, wing.drag_coefficient));
        }
    }

    // Create Lift Coefficient plot
    let root_cl = BitMapBackend::new("tests/output/lift_coefficient_plot.png", (1000, 700)).into_drawing_area();
    root_cl.fill(&WHITE).unwrap();

    let mut cl_chart = ChartBuilder::on(&root_cl)
        .caption("Lift Coefficient vs Angle of Attack", ("sans-serif", 45))
        .margin(60)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(-90f64..90f64, -1.5f64..1.5f64)
        .unwrap();

    cl_chart.configure_mesh()
        .x_desc("Angle of Attack (degrees)")
        .y_desc("Lift Coefficient (Cl)")
        .x_label_formatter(&|x| format!("{:.0}°", x))
        .draw()
        .unwrap();

    // Define colors for different flap angles
    let colors = [&RED, &BLUE, &GREEN, &MAGENTA, &BLACK];

    // Plot Cl lines for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];
        let flap_cl_data: Vec<(f64, f64)> = cl_data.iter()
            .filter(|(_, f, _)| *f == flap_deg)
            .map(|(aoa, _, cl)| (*aoa, *cl))
            .collect();

        cl_chart.draw_series(LineSeries::new(flap_cl_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 15, y)], color));
    }

    cl_chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();
    root_cl.present().unwrap();
    println!("Lift coefficient plot saved to tests/output/lift_coefficient_plot.png");

    // Create Drag Coefficient plot
    let root_cd = BitMapBackend::new("tests/output/drag_coefficient_plot.png", (1000, 700)).into_drawing_area();
    root_cd.fill(&WHITE).unwrap();

    let mut cd_chart = ChartBuilder::on(&root_cd)
        .caption("Drag Coefficient vs Angle of Attack", ("sans-serif", 45))
        .margin(60)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(-90f64..90f64, 0f64..1.0f64)
        .unwrap();

    cd_chart.configure_mesh()
        .x_desc("Angle of Attack (degrees)")
        .y_desc("Drag Coefficient (Cd)")
        .x_label_formatter(&|x| format!("{:.0}°", x))
        .draw()
        .unwrap();

    // Plot Cd lines for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];
        let flap_cd_data: Vec<(f64, f64)> = cd_data.iter()
            .filter(|(_, f, _)| *f == flap_deg)
            .map(|(aoa, _, cd)| (*aoa, *cd))
            .collect();

        cd_chart.draw_series(LineSeries::new(flap_cd_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 15, y)], color));
    }

    cd_chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();
    root_cd.present().unwrap();
    println!("Drag coefficient plot saved to tests/output/drag_coefficient_plot.png");

    // Create Lift-to-Drag Ratio plot
    let root_ld = BitMapBackend::new("tests/output/lift_to_drag_ratio_plot.png", (1000, 700)).into_drawing_area();
    root_ld.fill(&WHITE).unwrap();

    let mut ld_chart = ChartBuilder::on(&root_ld)
        .caption("Lift-to-Drag Ratio vs Angle of Attack", ("sans-serif", 45))
        .margin(60)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(-90f64..90f64, -10f64..10f64)
        .unwrap();

    ld_chart.configure_mesh()
        .x_desc("Angle of Attack (degrees)")
        .y_desc("L/D Ratio")
        .x_label_formatter(&|x| format!("{:.0}°", x))
        .draw()
        .unwrap();

    // Plot L/D ratio for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];
        let flap_ld_data: Vec<(f64, f64)> = cl_data.iter()
            .zip(cd_data.iter())
            .filter(|((_, f1, _), (_, f2, _))| *f1 == flap_deg && *f2 == flap_deg)
            .map(|((aoa, _, cl), (_, _, cd))| {
                let ld = if cd.abs() > 0.001 { cl / cd } else { 0.0 };
                (*aoa, ld.clamp(-10.0, 10.0))
            })
            .collect();

        ld_chart.draw_series(LineSeries::new(flap_ld_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 15, y)], color));
    }

    ld_chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();
    root_ld.present().unwrap();
    println!("Lift-to-drag ratio plot saved to tests/output/lift_to_drag_ratio_plot.png");

    // Verify data was generated
    assert!(!cl_data.is_empty());
    assert!(!cd_data.is_empty());
    assert_eq!(cl_data.len(), flap_angles.len() * aoa_range.len());
}

#[test]
fn test_force_analysis_plots() {
    use plotters::prelude::*;
    use std::fs;

    // Create output directory if it doesn't exist
    fs::create_dir_all("tests/output").unwrap();

    // Load wing configuration from JSON file
    let mut wing = SailWing::default();
    wing.load_wing_config("resources/wing_config.json").unwrap();
    wing.air_density = 1.225;

    // Test conditions
    let apparent_wind_speed = 10.0; // m/s
    let apparent_wind_angle = 0.0_f64.to_radians(); // 0 degree wind angle

    // Angle ranges to test
    let boom_angles: Vec<f64> = (-60..=60).step_by(10).map(|a| a as f64).collect();
    let flap_angles: Vec<f64> = (-20..=20).step_by(10).map(|a| a as f64).collect();

    // Data storage for plots
    let mut force_data: Vec<(f64, f64, f64, f64)> = Vec::new(); // (boom_deg, flap_deg, fx, fy)

    // Generate force data
    for &boom_deg in &boom_angles {
        for &flap_deg in &flap_angles {
            wing.apparent_wind_speed_ms = apparent_wind_speed;
            wing.apparent_wind_angle_rad = apparent_wind_angle;
            wing.boom_angle_rad = boom_deg.to_radians();
            wing.flap_angle_rad = flap_deg.to_radians();
            wing.boom_angle_order_rad = boom_deg.to_radians();
            wing.flap_angle_order_rad = flap_deg.to_radians();

            // Run simulation step
            wing.do_step(0.0, 0.1);

            force_data.push((boom_deg, flap_deg, wing.force_x_kN, wing.force_y_kN));
        }
    }

    // Find force ranges for plotting
    let min_fx = force_data.iter().map(|(_, _, fx, _)| *fx * 1000.0).fold(f64::INFINITY, f64::min);
    let max_fx = force_data.iter().map(|(_, _, fx, _)| *fx * 1000.0).fold(f64::NEG_INFINITY, f64::max);
    let min_fy = force_data.iter().map(|(_, _, _, fy)| *fy * 1000.0).fold(f64::INFINITY, f64::min);
    let max_fy = force_data.iter().map(|(_, _, _, fy)| *fy * 1000.0).fold(f64::NEG_INFINITY, f64::max);

    // Create Fx plot
    let root_fx = BitMapBackend::new("tests/output/force_fx_analysis.png", (800, 600)).into_drawing_area();
    root_fx.fill(&WHITE).unwrap();

    let mut fx_chart = ChartBuilder::on(&root_fx)
        .caption("X-Force vs Boom Angle", ("sans-serif", 40))
        .margin(50)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(-60f64..60f64, min_fx..max_fx)
        .unwrap();

    fx_chart.configure_mesh()
        .x_desc("Boom Angle (deg)")
        .y_desc("X-Force (N)")
        .draw()
        .unwrap();

    // Define colors for different flap angles
    let colors = [&RED, &BLUE, &GREEN, &MAGENTA, &CYAN];

    // Plot lines for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];
        let flap_data: Vec<(f64, f64)> = force_data.iter()
            .filter(|(_, f, _, _)| *f == flap_deg)
            .map(|(boom, _, fx, _)| (*boom, *fx * 1000.0))
            .collect();

        fx_chart.draw_series(LineSeries::new(flap_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], color));
    }

    fx_chart.configure_series_labels().draw().unwrap();
    root_fx.present().unwrap();
    println!("X-Force analysis plot saved to tests/output/force_fx_analysis.png");

    // Create Fy plot
    let root_fy = BitMapBackend::new("tests/output/force_fy_analysis.png", (800, 600)).into_drawing_area();
    root_fy.fill(&WHITE).unwrap();

    let mut fy_chart = ChartBuilder::on(&root_fy)
        .caption("Y-Force vs Boom Angle", ("sans-serif", 40))
        .margin(50)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(-60f64..60f64, min_fy..max_fy)
        .unwrap();

    fy_chart.configure_mesh()
        .x_desc("Boom Angle (deg)")
        .y_desc("Y-Force (N)")
        .draw()
        .unwrap();

    // Plot lines for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];
        let flap_data: Vec<(f64, f64)> = force_data.iter()
            .filter(|(_, f, _, _)| *f == flap_deg)
            .map(|(boom, _, _, fy)| (*boom, *fy * 1000.0))
            .collect();

        fy_chart.draw_series(LineSeries::new(flap_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], color));
    }

    fy_chart.configure_series_labels().draw().unwrap();
    root_fy.present().unwrap();
    println!("Y-Force analysis plot saved to tests/output/force_fy_analysis.png");

    // Verify some basic properties
    assert!(!force_data.is_empty());
    assert_eq!(force_data.len(), boom_angles.len() * flap_angles.len());

    // Check that forces are reasonable (non-zero for most cases)
    let non_zero_forces = force_data.iter().filter(|(_, _, fx, fy)| fx.abs() > 1e-6 || fy.abs() > 1e-6).count();
    assert!(non_zero_forces > force_data.len() / 2, "Most configurations should produce non-zero forces");
}
