
#[derive(Debug, Clone)]
pub struct AeroCoefficient {
    pub flap_angle_deg: f64,
    pub angle_of_attack_deg: f64,
    pub cx: f64,  // dimensionless coefficient
    pub cy: f64,  // dimensionless coefficient
}

#[derive(Debug, Clone)]
pub struct AeroDatabase {
    pub data: Vec<AeroCoefficient>,
    pub flap_angles: Vec<f64>,
    pub aoa_values: Vec<f64>,
    pub flap_max_angle_deg: f64,
    coeff_map: std::collections::HashMap<(i64, i64), usize>, // (flap_millideg, aoa_millideg) -> index in data
}

impl Default for AeroDatabase {
    fn default() -> Self {
        let coefficients = vec![
            // Flap 0°
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 0.0, cx: 0.042369634, cy: -0.068463702 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 5.0, cx: 0.017065926, cy: -0.411765467 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 7.5, cx: -0.019205738, cy: -0.631181068 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 10.0, cx: -0.070103257, cy: -0.848574356 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 12.5, cx: -0.12897345, cy: -1.051328579 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 15.0, cx: -0.187514981, cy: -1.191268949 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 17.5, cx: -0.213978527, cy: -1.207103768 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 20.0, cx: -0.218437594, cy: -1.190197979 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 22.5, cx: -0.205317715, cy: -1.199263803 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 25.0, cx: -0.233422921, cy: -1.340798829 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 27.5, cx: -0.255706717, cy: -1.407217927 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 30.0, cx: -0.27041702, cy: -1.445711198 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 40.0, cx: -0.320467023, cy: -1.668645014 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 60.0, cx: -0.411399153, cy: -2.067250795 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 90.0, cx: -0.569137871, cy: -2.264478646 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 120.0, cx: -0.517560714, cy: -1.649846376 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 150.0, cx: -0.352452799, cy: -0.945600892 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 180.0, cx: -0.056112559, cy: -0.110367768 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 210.0, cx: -0.349317362, cy: 0.814556533 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 240.0, cx: -0.52639381, cy: 1.64045051 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 270.0, cx: -0.53106325, cy: 2.194119432 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 300.0, cx: -0.398954747, cy: 2.081408644 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 330.0, cx: -0.273691051, cy: 1.505616024 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 340.0, cx: -0.187600831, cy: 1.118445486 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 345.0, cx: -0.184586687, cy: 1.173130155 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 350.0, cx: -0.067066694, cy: 0.842161622 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 355.0, cx: 0.016322408, cy: 0.403953086 },
            AeroCoefficient { flap_angle_deg: 0.0, angle_of_attack_deg: 360.0, cx: 0.043027872, cy: -0.059080985 },

            // Flap 10°
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 0.0, cx: 0.055206546, cy: -0.580395136 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 2.5, cx: 0.031277981, cy: -0.816382727 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 5.0, cx: -0.009046969, cy: -1.024513267 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 7.5, cx: -0.062505004, cy: -1.232990385 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 10.0, cx: -0.122881155, cy: -1.404282928 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 12.5, cx: -0.186554685, cy: -1.546506989 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 15.0, cx: -0.241948113, cy: -1.614558655 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 17.5, cx: -0.22438653, cy: -1.490078825 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 20.0, cx: -0.203739215, cy: -1.474882605 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 22.5, cx: -0.209918947, cy: -1.54658438 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 25.0, cx: -0.220956674, cy: -1.603407057 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 27.5, cx: -0.232602294, cy: -1.646482876 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 30.0, cx: -0.24066475, cy: -1.699734344 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 40.0, cx: -0.293943175, cy: -1.841349301 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 60.0, cx: -0.300736597, cy: -2.231324693 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 90.0, cx: -0.381569964, cy: -2.297229063 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 120.0, cx: -0.361166285, cy: -1.561045031 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 150.0, cx: -0.248122288, cy: -0.640481847 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 180.0, cx: -0.073984361, cy: -0.035204055 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 210.0, cx: -0.412304631, cy: 0.546712931 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 240.0, cx: -0.693752836, cy: 1.64002583 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 270.0, cx: -0.678148403, cy: 2.037322246 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 300.0, cx: -0.488390127, cy: 1.906270308 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 330.0, cx: -0.249095209, cy: 1.196310378 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 340.0, cx: -0.153837834, cy: 0.826406916 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 345.0, cx: -0.077231386, cy: 0.618107558 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 350.0, cx: 0.020687309, cy: 0.19631418 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 355.0, cx: 0.066736946, cy: -0.262002804 },
            AeroCoefficient { flap_angle_deg: 10.0, angle_of_attack_deg: 360.0, cx: 0.05417548, cy: -0.571476598 },

            // Flap 20°
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 0.0, cx: 0.090220284, cy: -1.145364847 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 2.5, cx: 0.053043535, cy: -1.313918516 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 5.0, cx: -0.006606415, cy: -1.495389584 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 7.5, cx: -0.070461227, cy: -1.676858519 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 12.5, cx: -0.207665707, cy: -1.885475085 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 15.0, cx: -0.25947501, cy: -1.929483068 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 17.5, cx: -0.203373354, cy: -1.709145108 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 20.0, cx: -0.156020024, cy: -1.724078075 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 22.5, cx: -0.159134296, cy: -1.76015483 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 25.0, cx: -0.172779018, cy: -1.793673191 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 27.5, cx: -0.117747537, cy: -1.535490208 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 30.0, cx: -0.145727856, cy: -1.743855133 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 40.0, cx: -0.170744295, cy: -2.076015426 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 60.0, cx: -0.155700101, cy: -2.240195281 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 90.0, cx: -0.198084504, cy: -2.169685745 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 120.0, cx: -0.199684056, cy: -1.495241172 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 150.0, cx: -0.070374847, cy: -0.529839709 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 180.0, cx: -0.136688783, cy: 0.084874193 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 210.0, cx: -0.612673614, cy: 0.756791963 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 240.0, cx: -0.845438675, cy: 1.580597968 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 270.0, cx: -0.798369618, cy: 1.993313423 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 300.0, cx: -0.50700535, cy: 1.672277965 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 330.0, cx: -0.139864385, cy: 0.718660545 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 340.0, cx: -0.038755542, cy: 0.388720385 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 345.0, cx: 0.064171055, cy: 0.000853896 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 350.0, cx: 0.126421556, cy: -0.422834514 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 355.0, cx: 0.12221421, cy: -0.667000061 },
            AeroCoefficient { flap_angle_deg: 20.0, angle_of_attack_deg: 360.0, cx: 0.08851562, cy: -1.126747439 },

            // Flap 30°
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 0.0, cx: 0.135976317, cy: -1.349973281 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 2.5, cx: 0.090546333, cy: -1.501606048 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 5.0, cx: 0.030382304, cy: -1.70045342 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 7.5, cx: -0.028372099, cy: -1.806175114 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 10.0, cx: -0.11161956, cy: -1.989112902 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 12.5, cx: -0.165524778, cy: -2.025322317 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 15.0, cx: -0.20722181, cy: -2.031132763 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 17.5, cx: -0.125790147, cy: -1.859254417 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 20.5, cx: -0.062105913, cy: -1.839478397 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 22.5, cx: -0.089837113, cy: -1.908947423 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 25.0, cx: -0.053026224, cy: -1.654287549 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 27.5, cx: -0.052177697, cy: -1.728423367 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 30.0, cx: -0.048238218, cy: -1.746948586 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 41.0, cx: 0.008637532, cy: -2.108906664 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 60.0, cx: -0.010880248, cy: -2.270516747 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 92.0, cx: -0.037633412, cy: -2.133780214 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 120.0, cx: -0.050357628, cy: -1.408807092 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 150.0, cx: 0.010797078, cy: -0.485519852 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 180.0, cx: -0.176488314, cy: -0.046139818 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 210.0, cx: -0.604646166, cy: 0.445447653 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 240.0, cx: -0.946925128, cy: 1.359985403 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 270.0, cx: -0.86418279, cy: 1.792420768 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 300.0, cx: -0.461103395, cy: 1.364248087 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 330.0, cx: 0.000381938, cy: 0.309370694 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 340.0, cx: 0.120819774, cy: -0.099855736 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 345.0, cx: 0.207594423, cy: -0.601885746 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 350.0, cx: 0.182710402, cy: -0.555130694 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 355.0, cx: 0.189438126, cy: -0.961856846 },
            AeroCoefficient { flap_angle_deg: 30.0, angle_of_attack_deg: 360.0, cx: 0.137155262, cy: -1.334269025 },
        ];

        Self::from_coefficients(coefficients)
    }
}

impl AeroDatabase {
    pub fn from_coefficients(coefficients: Vec<AeroCoefficient>) -> Self {
        let mut flap_set = std::collections::HashSet::new();
        let mut aoa_set = std::collections::HashSet::new();
        let mut coeff_map = std::collections::HashMap::new();

        for (idx, record) in coefficients.iter().enumerate() {
            let flap_key = (record.flap_angle_deg * 1000.0).round() as i64;
            let aoa_key = (record.angle_of_attack_deg * 1000.0).round() as i64;

            flap_set.insert(flap_key);
            aoa_set.insert(aoa_key);
            coeff_map.insert((flap_key, aoa_key), idx);
        }

        let mut flap_angles: Vec<f64> = flap_set.iter().map(|&x| x as f64 / 1000.0).collect();
        let mut aoa_values: Vec<f64> = aoa_set.iter().map(|&x| x as f64 / 1000.0).collect();
        flap_angles.sort_by(|a, b| a.partial_cmp(b).unwrap());
        aoa_values.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let flap_max_angle_deg = *flap_angles.last().unwrap_or(&0.0);

        AeroDatabase {
            data: coefficients,
            flap_angles,
            aoa_values,
            flap_max_angle_deg,
            coeff_map,
        }
    }

    pub fn interpolate(&self, aoa_deg: f64, flap_deg: f64) -> (f64, f64) {
        // Check bounds
        if flap_deg < *self.flap_angles.first().unwrap() || flap_deg > *self.flap_angles.last().unwrap() {
            panic!("Flap angle {} is out of bounds [{}, {}]",
                flap_deg, self.flap_angles.first().unwrap(), self.flap_angles.last().unwrap());
        }

        // Normalize AoA to [0, 360) range
        let mut aoa_normalized = aoa_deg % 360.0;
        if aoa_normalized < 0.0 {
            aoa_normalized += 360.0;
        }

        // Check for exact match
        let flap_key = (flap_deg * 1000.0).round() as i64;
        let aoa_key = (aoa_normalized * 1000.0).round() as i64;

        if let Some(&idx) = self.coeff_map.get(&(flap_key, aoa_key)) {
            let coeff = &self.data[idx];
            return (coeff.cx, coeff.cy);
        }

        // Find surrounding flap angles
        let flap_idx = self.flap_angles.iter().position(|&f| f >= flap_deg);
        let (flap_low, flap_high, flap_ratio) = match flap_idx {
            Some(0) => (self.flap_angles[0], self.flap_angles[0], 0.0),
            Some(i) => {
                let low = self.flap_angles[i - 1];
                let high = self.flap_angles[i];
                let ratio = (flap_deg - low) / (high - low);
                (low, high, ratio)
            }
            None => {
                let last = *self.flap_angles.last().unwrap();
                (last, last, 0.0)
            }
        };


        // Helper function to get coefficient, with linear interpolation if exact value not found
        let get_or_interpolate_coeff = |flap: f64, aoa: f64| -> (f64, f64) {
            let f_key = (flap * 1000.0).round() as i64;
            let mut a_normalized = aoa % 360.0;
            if a_normalized < 0.0 {
                a_normalized += 360.0;
            }
            let a_key = (a_normalized * 1000.0).round() as i64;

            // Try exact lookup first
            if let Some(&idx) = self.coeff_map.get(&(f_key, a_key)) {
                let coeff = &self.data[idx];
                return (coeff.cx, coeff.cy);
            }

            // If exact value doesn't exist, interpolate along AoA for this flap angle
            let aoa_values_for_flap: Vec<f64> = self.data.iter()
                .filter(|c| (c.flap_angle_deg * 1000.0).round() as i64 == f_key)
                .map(|c| c.angle_of_attack_deg)
                .collect();

            if aoa_values_for_flap.is_empty() {
                panic!("No data points found for flap={}", flap);
            }

            // Find surrounding AoA values for this specific flap
            let idx_upper = aoa_values_for_flap.iter().position(|&a| a >= a_normalized);

            let (a_low, a_high, a_ratio) = match idx_upper {
                Some(0) => {
                    // Wrap around
                    let last = aoa_values_for_flap[aoa_values_for_flap.len() - 1];
                    let first = aoa_values_for_flap[0];
                    if a_normalized < first {
                        let delta = first + (360.0 - last);
                        (last, first, (a_normalized + 360.0 - last) / delta)
                    } else {
                        (first, first, 0.0)
                    }
                }
                Some(i) => {
                    let low = aoa_values_for_flap[i - 1];
                    let high = aoa_values_for_flap[i];
                    (low, high, (a_normalized - low) / (high - low))
                }
                None => {
                    // Wrap around to first
                    let last = aoa_values_for_flap[aoa_values_for_flap.len() - 1];
                    let first = aoa_values_for_flap[0];
                    let delta = first + (360.0 - last);
                    (last, first, (a_normalized - last) / delta)
                }
            };

            // Get coefficients at the surrounding AoA values
            let low_key = (a_low * 1000.0).round() as i64;
            let high_key = (a_high * 1000.0).round() as i64;

            let c_low = self.coeff_map.get(&(f_key, low_key))
                .map(|&idx| &self.data[idx])
                .unwrap_or_else(|| panic!("No coefficient found for flap={}, aoa={}", flap, a_low));

            let c_high = self.coeff_map.get(&(f_key, high_key))
                .map(|&idx| &self.data[idx])
                .unwrap_or_else(|| panic!("No coefficient found for flap={}, aoa={}", flap, a_high));

            let cx_interp = c_low.cx * (1.0 - a_ratio) + c_high.cx * a_ratio;
            let cy_interp = c_low.cy * (1.0 - a_ratio) + c_high.cy * a_ratio;

            (cx_interp, cy_interp)
        };

        // Bilinear interpolation with per-flap AoA interpolation
        let (cx0, cy0) = get_or_interpolate_coeff(flap_low, aoa_normalized);
        let (cx1, cy1) = get_or_interpolate_coeff(flap_high, aoa_normalized);

        let cx = cx0 * (1.0 - flap_ratio) + cx1 * flap_ratio;
        let cy = cy0 * (1.0 - flap_ratio) + cy1 * flap_ratio;

        (cx, cy)
    }
}
