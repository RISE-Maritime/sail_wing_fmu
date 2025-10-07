# Sail Wing FMU

A Functional Mock-up Unit (FMU) implementation for a rigid wing sail, compatible with FMI 3.0 standard. This FMU models the aerodynamic behavior and actuator dynamics of a sail wing and is designed to be integrated into a larger sail wing control system.

## Features

- **FMI 3.0 Compliant**: Co-simulation FMU with standard FMI interface
- **Aerodynamic Modeling**: 2D rigid wing model with interpolated lift/drag coefficients
- **Actuator Dynamics**: Rate-limited boom and flap control with position limits
- **Cross-Platform**: Supports Linux and Windows (x86_64)
- **Rust Implementation**: Using `fmu_from_struct` macro for automatic FMU generation

## Model Inputs/Outputs

### Inputs
- `apparent_wind_speed_ms` (m/s): Wind speed relative to the wing
- `apparent_wind_angle_rad` (rad): Wind direction relative to the wing
- `boom_angle_order_rad` (rad): Commanded boom angle
- `flap_angle_order_rad` (rad): Commanded flap deflection angle

### Outputs
- `boom_angle_rad` (rad): Actual boom angle
- `flap_angle_rad` (rad): Actual flap deflection angle
- `force_x_kN` (kN): Aerodynamic force in X direction (body frame)
- `force_y_kN` (kN): Aerodynamic force in Y direction (body frame)
- `force_z_kN` (kN): Aerodynamic force in Z direction (body frame)
- `moment_x_Nm` (N·m): Roll moment
- `moment_y_Nm` (N·m): Pitch moment
- `moment_z_Nm` (N·m): Yaw moment
- `hinge_moment_Nm` (N·m): Flap hinge moment
- `lift_coefficient`: Lift coefficient (Cl)
- `drag_coefficient`: Drag coefficient (Cd)
- `angle_of_attack_rad` (rad): Effective angle of attack
- `error_rad` (rad): Control error (difference between desired and actual AoA)

### Parameters
- `air_density` (kg/m³): Air density (default: 1.225)

## Building

### Standard Build
```bash
cargo build --release
```

### FMU Generation
Generate cross-compiled FMU for Linux and Windows:
```bash
./build_fmu.sh
```

Output: `dist/SailWing.fmu`

## Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_sail_wing_do_step

# Generate aerodynamic plots
cargo test test_lift_drag_coefficient_plots -- --nocapture
cargo test test_force_analysis_plots -- --nocapture
```

## Configuration

Wing parameters and aerodynamic data are defined in [wing_config.json](wing_config.json):
- Physical dimensions (length, chord, aerodynamic center)
- Actuator limits (min/max angles, rate limits)
- Aerodynamic coefficient tables (Cl/Cd vs. angle of attack and flap angle)

## Dependencies

- `fmu_from_struct`: FMU macro generation
- `serde`, `serde_json`: Configuration loading
- `more-asserts`: Enhanced test assertions
- `plotters` (dev): Plot generation for analysis

## License

See LICENSE file for details.
