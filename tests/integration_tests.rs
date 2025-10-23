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
    // Wing already has default aerodynamic database loaded
    let mut wing = SailWing::default();
    wing.wing_length_m = 10.0;
    wing.wing_chord_m = 3.0;
    wing.boom_speed_deg_per_s = 1.0;  // ~1 rad/s in deg/s
    wing.flap_speed_deg_per_s = 1.0;  // ~2 rad/s in deg/s
    wing.apparent_wind_speed_ms = 10.0;
    wing.apparent_wind_angle_rad = 0.0;

    // Test with crosswind (90 degrees apparent wind angle)
    wing.apparent_wind_angle_rad = 90.0_f64.to_radians();
    wing.do_step(0.0, 0.1);
    assert_ne!(wing.force_x_N.abs(), 0.0);
    assert_lt!(wing.force_y_N, 0.0);
    // For 90 degree wind angle and 0 boom angle, we should have 90 degree AoA
    assert_eq!(wing.angle_of_attack_rad.to_degrees().abs(), 90.0);

    // Test with different wind angle
    wing.apparent_wind_angle_rad = -90.0_f64.to_radians();
    wing.do_step(0.0, 0.1);
    assert_ne!(wing.force_y_N, 0.0);

}

#[test]
fn test_aero_database_loading() {
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cx: 0.0, cy: 0.02 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 10.0, cx: 0.2, cy: 0.025 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);
    assert_eq!(db.data.len(), 2);
    assert_eq!(db.flap_angles.len(), 1);
    assert_eq!(db.aoa_values.len(), 2);
}

#[test]
fn test_aero_interpolation() {
    // Test with positive coefficients
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 40.0, cx: 0.78, cy: 0.125 },
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 50.0, cx: 0.80, cy: 0.195 },
        AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 40.0, cx: 0.93, cy: 0.157 },
        AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 50.0, cx: 0.98, cy: 0.240 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);
    let (cx, cy) = db.interpolate(45.0, 15.0);
    assert_gt!(cx, 0.0);
    assert_gt!(cy, 0.0);
    // Interpolated values should be between the bounds
    assert_gt!(cx, 0.78);
    assert_lt!(cx, 0.98);
    assert_gt!(cy, 0.125);
    assert_lt!(cy, 0.240);

    // Test with negative coefficients (as in the new aerodynamic database)
    let coeffs_negative = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 5.0, cx: -0.02, cy: -0.41 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 10.0, cx: -0.22, cy: -0.82 },
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 5.0, cx: -0.10, cy: -1.02 },
        AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 10.0, cx: -0.36, cy: -1.36 },
    ];
    let db_neg = AeroDatabase::from_coefficients(coeffs_negative);
    let (cx_neg, cy_neg) = db_neg.interpolate(7.5, 5.0);
    // Both should be negative
    assert_lt!(cx_neg, 0.0);
    assert_lt!(cy_neg, 0.0);
    // Interpolated values should be between the bounds
    assert_gt!(cx_neg, -0.36);
    assert_lt!(cx_neg, -0.02);
}

#[test]
fn test_aero_interpolation_edge_cases() {
    // Test AOA wrapping (360 degrees = 0 degrees)
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cx: 0.1, cy: 0.02 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 10.0, cx: 0.2, cy: 0.03 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 350.0, cx: 0.05, cy: 0.015 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 360.0, cx: 0.1, cy: 0.02 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);

    // Test that 360 degrees wraps to 0
    let (cl_0, cd_0) = db.interpolate(0.0, 0.0);
    let (cl_360, cd_360) = db.interpolate(360.0, 0.0);
    assert_eq!(cl_0, cl_360);
    assert_eq!(cd_0, cd_360);

    // Test that 370 degrees wraps to 10 degrees
    let (cl_10, cd_10) = db.interpolate(10.0, 0.0);
    let (cl_370, cd_370) = db.interpolate(370.0, 0.0);
    assert_eq!(cl_10, cl_370);
    assert_eq!(cd_10, cd_370);

    // Test negative angles wrap correctly (-10 = 350)
    let (cl_350, cd_350) = db.interpolate(350.0, 0.0);
    let (cl_neg10, cd_neg10) = db.interpolate(-10.0, 0.0);
    assert_eq!(cl_350, cl_neg10);
    assert_eq!(cd_350, cd_neg10);
}

#[test]
fn test_aero_interpolation_boundary_conditions() {
    let coeffs = vec![
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cx: 0.0, cy: 0.02 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 90.0, cx: 1.0, cy: 0.5 },
        AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 180.0, cx: 0.0, cy: 0.02 },
        AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 0.0, cx: 0.2, cy: 0.05 },
        AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 90.0, cx: 1.2, cy: 0.6 },
        AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 180.0, cx: 0.2, cy: 0.05 },
    ];
    let db = AeroDatabase::from_coefficients(coeffs);

    let (cx_350, _) = db.interpolate(350.0, 0.0);
    let (cx_neg10, _) = db.interpolate(-10.0, 0.0);
    assert!(cx_350 == cx_neg10, "CX should be equal for 350 and -10 degrees");

    let (cx_flap_0, _) = db.interpolate(20.0, 0.0);
    let (cx_flap_30, _) = db.interpolate(20.0, 30.0);
    assert!(cx_flap_30 > cx_flap_0, "Cx should increase with flap deflection");


    // Test panic if flap angle is out of bounds
    let result = std::panic::catch_unwind(|| {
        db.interpolate(45.0, 40.0); // Flap angle 40 is out of bounds
    });
    assert!(result.is_err(), "Expected panic for out-of-bounds flap angle");
}


#[test]
fn test_aero_interpolation_default_values() {
    // Test with the default aerodynamic database which has 0-360 degree coverage
    let db = AeroDatabase::default();

    // Test with values directly from the database to verify correctness
    let (cx, cy) = db.interpolate(90.0, 0.0);
    assert_eq!(cx, -0.569137871);
    assert_eq!(cy, -2.264478646);

    let (cx, cy) = db.interpolate(180.0, 30.0);
    assert_eq!(cx, -0.176488314);
    assert_eq!(cy, -0.046139818);
}



#[test]
fn test_actuator_rate_limiting() {
    // Wing already has default aerodynamic database loaded
    let mut wing = SailWing::default();
    wing.wing_length_m = 5.0;
    wing.wing_chord_m = 2.0;
    wing.boom_speed_deg_per_s = 28.6;  // 0.5 rad/s in deg/s
    wing.flap_speed_deg_per_s = 57.3;  // 1.0 rad/s in deg/s
    wing.boom_angle_order_rad = 45.0_f64.to_radians();  // Large command
    wing.flap_angle_order_rad = 20.0_f64.to_radians();  // Large command

    let time_step = 0.1;  // 0.1 second

    // After one step, should move by max_speed * time_step
    wing.do_step(0.0, time_step);
    let expected_boom_delta = wing.boom_speed_deg_per_s.to_radians() * time_step;  // 0.05 rad
    let expected_flap_delta = wing.flap_speed_deg_per_s.to_radians() * time_step;  // 0.1 rad

    assert_eq!(wing.boom_angle_rad, expected_boom_delta);
    assert_eq!(wing.flap_angle_rad, expected_flap_delta);

    // Should not reach the commanded position in one step
    assert_lt!(wing.boom_angle_rad, wing.boom_angle_order_rad);
    assert_lt!(wing.flap_angle_rad, wing.flap_angle_order_rad);
}

#[test]
fn test_actuator_limits() {
    // Wing already has default aerodynamic database loaded
    let mut wing = SailWing::default();
    wing.wing_length_m = 5.0;
    wing.wing_chord_m = 2.0;
    wing.boom_speed_deg_per_s = 573.0;  // Very fast (10 rad/s in deg/s)
    wing.flap_speed_deg_per_s = 573.0;  // Very fast (10 rad/s in deg/s)
    wing.boom_angle_order_rad = 370.0_f64.to_radians();  
    wing.flap_angle_order_rad = -45.0_f64.to_radians(); // Beyond limit

    wing.do_step(0.0, 1.0);  // Large time step

    // Flap angle should be clamped limit of 30 degrees
    assert_eq!(wing.flap_angle_rad, -30.0_f64.to_radians());

    // Boom angle should wrap around correctly (0 to 360 degrees)
    assert!((wing.boom_angle_rad.to_degrees() - 10.0).abs() < 1e-9);
}

#[test]
fn test_handling_of_flap_angles() {
    // Wing already has default aerodynamic database loaded
    let mut wing = SailWing::default();
    wing.wing_length_m = 5.0;
    wing.wing_chord_m = 2.0;
    wing.boom_speed_deg_per_s = 573.0; 
    wing.flap_speed_deg_per_s = 573.0; 

    wing.apparent_wind_speed_ms = 10.0;

    // Test positive flap angle command
    wing.flap_angle_order_rad = 25.0_f64.to_radians();
    wing.apparent_wind_angle_rad = 30.0_f64.to_radians();
    wing.do_step(0.0, 1.0);
    assert_eq!(wing.flap_angle_rad, 25.0_f64.to_radians());
    assert_gt!(wing.force_x_N, 0.0); // Should generate a positive force in X direction
    assert_lt!(wing.force_y_N, 0.0); // Should generate a negative force in Y direction
    let y_force = wing.force_y_N;

    // Test negative flap angle command
    wing.flap_angle_order_rad = -25.0_f64.to_radians();
    wing.apparent_wind_angle_rad = -30.0_f64.to_radians();
    wing.do_step(0.0, 1.0);
    assert_eq!(wing.flap_angle_rad, -25.0_f64.to_radians());
    assert_gt!(wing.force_x_N, 0.0); // Should generate a positive force in X direction
    assert_gt!(wing.force_y_N, 0.0); // Should generate a positive force in Y direction
    assert!((wing.force_y_N + y_force).abs() < 1e-9); // Y force should be negated
}

#[test]
fn test_force_analysis_plots() {
    use plotters::prelude::*;
    use std::fs;

    // Create output directory if it doesn't exist
    fs::create_dir_all("tests/output").unwrap();

    // Aerodynamic database is automatically loaded when creating SailWing
    let mut wing = SailWing::default();
    wing.wing_length_m = 10.0;
    wing.wing_chord_m = 3.0;
    wing.boom_speed_deg_per_s = 90.0;
    wing.flap_speed_deg_per_s = 90.0;

    // Test conditions
    let apparent_wind_speed = 10.0; // m/s
    let apparent_wind_angle = 0.0_f64.to_radians(); // 0 degree wind angle

    // Angle ranges to test
    let boom_angles: Vec<f64> = (-180..=180).step_by(1).map(|a| a as f64).collect();
    let flap_angles: Vec<f64> = (-30..=30).step_by(15).map(|a| a as f64).collect();

    // Data storage for plots
    let mut force_data: Vec<(f64, f64, f64, f64)> = Vec::new(); // (boom_deg, flap_deg, fx, fy)

    // Generate force data
    for &boom_deg in &boom_angles {
        for &flap_deg in &flap_angles {
            wing.apparent_wind_speed_ms = apparent_wind_speed;
            wing.apparent_wind_angle_rad = apparent_wind_angle;
            wing.boom_angle_order_rad = boom_deg.to_radians();
            wing.flap_angle_order_rad = flap_deg.to_radians();

            // Run simulation for 10 seconds to reach steady state
            let time_step = 0.1;
            let total_time = 10.0;
            let num_steps = (total_time / time_step) as usize;

            for i in 0..num_steps {
                wing.do_step(i as f64 * time_step, time_step);
            }

            force_data.push((wing.boom_angle_rad.to_degrees(), wing.flap_angle_rad.to_degrees(), wing.force_x_N, wing.force_y_N));
        }
    }

    // Find force ranges for plotting
    let min_fx = force_data.iter().map(|(_, _, fx, _)| *fx).fold(f64::INFINITY, f64::min);
    let max_fx = force_data.iter().map(|(_, _, fx, _)| *fx).fold(f64::NEG_INFINITY, f64::max);
    let min_fy = force_data.iter().map(|(_, _, _, fy)| *fy).fold(f64::INFINITY, f64::min);
    let max_fy = force_data.iter().map(|(_, _, _, fy)| *fy).fold(f64::NEG_INFINITY, f64::max);

    // Create Fx plot
    let root_fx = BitMapBackend::new("tests/output/force_fx_analysis.png", (800, 600)).into_drawing_area();
    root_fx.fill(&WHITE).unwrap();

    let mut fx_chart = ChartBuilder::on(&root_fx)
        .caption("X-Force vs Boom Angle", ("sans-serif", 40))
        .margin(50)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(-180f64..180f64, min_fx..max_fx)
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
            .filter(|(_, f, _, _)| (*f - flap_deg).abs() < 0.01)
            .map(|(boom, _, fx, _)| (*boom, *fx))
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
        .build_cartesian_2d(-180f64..180f64, min_fy..max_fy)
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
            .filter(|(_, f, _, _)| (*f - flap_deg).abs() < 0.01)
            .map(|(boom, _, _, fy)| (*boom, *fy))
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

#[test]
fn test_aero_database_raw_plots() {
    use plotters::prelude::*;
    use std::fs;

    // Create output directory if it doesn't exist
    fs::create_dir_all("tests/output").unwrap();

    // Get the default aerodynamic database
    let db = AeroDatabase::default();

    // Extract unique flap angles for plotting
    let flap_angles: Vec<f64> = db.flap_angles.clone();

    // Create Cy Coefficient plot
    let root_cy = BitMapBackend::new("tests/output/raw_cy_coefficient_plot.png", (1000, 700)).into_drawing_area();
    root_cy.fill(&WHITE).unwrap();

    let x_spec = (0.0..360.0).step(45.0);
    let mut cy_chart = ChartBuilder::on(&root_cy)
        .caption("Cy Coefficient vs Angle of Attack (Raw Database)", ("sans-serif", 45))
        .margin(60)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(x_spec, -2.5f64..2.5f64)
        .unwrap();

    cy_chart.configure_mesh()
        .x_desc("Angle of Attack (degrees)")
        .y_desc("Cy Coefficient")
        .x_label_formatter(&|x| format!("{:.0}°", x))
        .axis_desc_style(("sans-serif", 20))
        .draw()
        .unwrap();

    // Define colors for different flap angles
    let colors = [&RED, &BLUE, &GREEN, &MAGENTA, &BLACK];

    // Plot Cy for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];

        // Extract data points for this flap angle
        let mut flap_cy_data: Vec<(f64, f64)> = db.data.iter()
            .filter(|c| (c.flap_angle_deg - flap_deg).abs() < 0.01)
            .map(|c| (c.angle_of_attack_deg, c.cy))
            .collect();

        // Sort by angle of attack for proper line plotting
        flap_cy_data.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        cy_chart.draw_series(LineSeries::new(flap_cy_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 15, y)], color));
    }

    cy_chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();
    root_cy.present().unwrap();
    println!("Raw cy coefficient plot saved to tests/output/raw_cy_coefficient_plot.png");

    // Create Cx Coefficient plot
    let root_cx = BitMapBackend::new("tests/output/raw_cx_coefficient_plot.png", (1000, 700)).into_drawing_area();
    root_cx.fill(&WHITE).unwrap();

    let x_spec_cx = (0.0..360.0).step(45.0);
    let mut cx_chart = ChartBuilder::on(&root_cx)
        .caption("Cx Coefficient vs Angle of Attack (Raw Database)", ("sans-serif", 45))
        .margin(60)
        .x_label_area_size(70)
        .y_label_area_size(90)
        .build_cartesian_2d(x_spec_cx, -1.0f64..0.5f64)
        .unwrap();

    cx_chart.configure_mesh()
        .x_desc("Angle of Attack (degrees)")
        .y_desc("Cx Coefficient")
        .x_label_formatter(&|x| format!("{:.0}°", x))
        .axis_desc_style(("sans-serif", 20))
        .draw()
        .unwrap();

    // Plot Cx for each flap angle
    for (i, &flap_deg) in flap_angles.iter().enumerate() {
        let color = colors[i % colors.len()];

        // Extract data points for this flap angle
        let mut flap_cx_data: Vec<(f64, f64)> = db.data.iter()
            .filter(|c| (c.flap_angle_deg - flap_deg).abs() < 0.01)
            .map(|c| (c.angle_of_attack_deg, c.cx))
            .collect();

        // Sort by angle of attack for proper line plotting
        flap_cx_data.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        cx_chart.draw_series(LineSeries::new(flap_cx_data.iter().cloned(), color))
            .unwrap()
            .label(format!("Flap {}°", flap_deg))
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 15, y)], color));
    }

    cx_chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();
    root_cx.present().unwrap();
    println!("Raw cx coefficient plot saved to tests/output/raw_cx_coefficient_plot.png");

    // Verify data was processed
    assert!(!db.data.is_empty());
    assert_eq!(db.flap_angles.len(), 4); // 0, 10, 20, 30 degrees
}
