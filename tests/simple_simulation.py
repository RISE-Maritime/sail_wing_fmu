#!/usr/bin/env python3
"""
Simple simulation test for SailWing FMU
Tests with constant wind conditions:
- Apparent wind speed: 10 m/s
- Apparent wind angle: 0 rad
- Boom angle order: 10 deg
"""

from fmpy import simulate_fmu
import numpy as np
import math


def test_simple_simulation():
    """Run a simple simulation with fixed wind conditions"""

    print('=== Testing SailWing FMU with Simple Simulation ===')

    # Test parameters
    apparent_wind_speed = 10.0  # m/s
    apparent_wind_angle = math.radians(90.0)
    boom_angle_order = math.radians(0.0)
    flap_angle_order = math.radians(0.0)

    # Define start values for inputs (constant throughout simulation)
    start_values = {
        'air_density_kg_per_m3': 1.225,
        'wing_length_m': 10.0,
        'wing_chord_m': 3.0,
        'aerodynamic_center': 0.25,
        'boom_speed_deg_per_s': 1,
        'flap_speed_deg_per_s': 1,
        'boom_min_angle_deg': -90,
        'boom_max_angle_deg': 90,
        'flap_min_angle_deg': -30,
        'flap_max_angle_deg': 30,
        'apparent_wind_speed_ms': apparent_wind_speed,
        'apparent_wind_angle_rad': apparent_wind_angle,
        'boom_angle_order_rad': boom_angle_order,
        'flap_angle_order_rad': flap_angle_order
    }

    # Run simulation
    result = simulate_fmu(
        'dist/SailWing.fmu',
        start_time=0.0,
        stop_time=60.0,
        output_interval=0.1,
        start_values=start_values,
        validate=False
    )

    # Print results
    print(f'\nSimulation completed successfully!')
    print(f'Time steps: {len(result)}')
    print(f'Time range: {result["time"][0]:.2f} to {result["time"][-1]:.2f} s')

    # Print final state
    print(f'\nFinal state at t={result["time"][-1]:.2f} s:')
    print(
        f'  Boom angle: {math.degrees(result["boom_angle_rad"][-1]):.2f} deg')
    print(
        f'  Flap angle: {math.degrees(result["flap_angle_rad"][-1]):.2f} deg')
    print(
        f'  Angle of attack: {math.degrees(result["angle_of_attack_rad"][-1]):.2f} deg')
    print(f'  Force X: {result["force_x_N"][-1]:.2f} N')
    print(f'  Force Y: {result["force_y_N"][-1]:.2f} N')
    print(f'  Force Z: {result["force_z_N"][-1]:.2f} N')
    print(f'  Moment Z: {result["moment_z_Nm"][-1]:.2f} Nm')
    print(f'  Lift coefficient: {result["lift_coefficient"][-1]:.4f}')
    print(f'  Drag coefficient: {result["drag_coefficient"][-1]:.4f}')

    # Print time evolution of key variables
    print(f'\nTime evolution:')
    print(
        f'{"Time [s]":>10} {"Boom [deg]":>12} {"AoA [deg]":>12} {"Force X [N]":>14} {"Force Y [N]":>14}')
    print('-' * 66)
    for i in range(0, len(result), 10):  # Print every 10th point
        t = result["time"][i]
        boom = math.degrees(result["boom_angle_rad"][i])
        aoa = math.degrees(result["angle_of_attack_rad"][i])
        fx = result["force_x_N"][i]
        fy = result["force_y_N"][i]
        print(
            f'{t:10.2f} {boom:12.2f} {aoa:12.2f} {fx:14.2f} {fy:14.2f}')

    assert result["force_x_N"][-1] > + \
        100, "Expected positive force_x_N for forward sail force"
    assert result["force_y_N"][-1] < - \
        100, "Expected negative force_y_N for side force"

    return True


if __name__ == '__main__':
    test_simple_simulation()
