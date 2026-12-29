use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Serialize, Deserialize)]
pub struct PointCloud {
    pub points: Vec<[f32; 3]>,
    pub colors: Vec<[u8; 3]>,
    pub normals: Vec<[f32; 3]>,
}

impl PointCloud {
    pub fn new() -> Self {
        Self {
            points: vec![],
            colors: vec![],
            normals: vec![],
        }
    }

    pub fn from_ply(path: &std::path::Path) -> Result<Self, String> {
        use std::io::{BufRead, BufReader};
        let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut reader = BufReader::new(file);
        let mut line = String::new();
        let mut vertex_count: Option<usize> = None;
        let mut properties: Vec<String> = Vec::new();
        let mut in_vertex_element = false;

        // Parse header. Property order matters: colors are not always at
        // columns 3..6 (normals may come first), so record the order.
        loop {
            line.clear();
            let read = reader.read_line(&mut line).map_err(|e| e.to_string())?;
            if read == 0 {
                return Err("PLY: unexpected EOF before end_header".into());
            }
            let trimmed = line.trim();
            if trimmed.starts_with("format ") && !trimmed.starts_with("format ascii") {
                return Err(format!("PLY: only ASCII format is supported, got '{trimmed}'"));
            }
            if let Some(rest) = trimmed.strip_prefix("element ") {
                let mut parts = rest.split_whitespace();
                in_vertex_element = parts.next() == Some("vertex");
                if in_vertex_element {
                    vertex_count = Some(
                        parts
                            .next()
                            .ok_or("PLY: missing vertex count")?
                            .parse()
                            .map_err(|_| "PLY: invalid vertex count")?,
                    );
                }
            } else if in_vertex_element {
                if let Some(rest) = trimmed.strip_prefix("property ") {
                    if let Some(name) = rest.split_whitespace().last() {
                        properties.push(name.to_string());
                    }
                }
            }
            if trimmed == "end_header" {
                break;
            }
        }

        let vertex_count = vertex_count.ok_or("PLY: no 'element vertex' in header")?;
        let col = |name: &str| properties.iter().position(|p| p == name);
        let (xi, yi, zi) = match (col("x"), col("y"), col("z")) {
            (Some(x), Some(y), Some(z)) => (x, y, z),
            _ => return Err("PLY: missing x/y/z vertex properties".into()),
        };
        let color_cols = match (col("red"), col("green"), col("blue")) {
            (Some(r), Some(g), Some(b)) => Some((r, g, b)),
            _ => None,
        };
        let needed = [xi, yi, zi]
            .into_iter()
            .chain(color_cols.map(|(r, g, b)| [r, g, b]).into_iter().flatten())
            .max()
            .unwrap_or(0);

        let mut cloud = PointCloud::new();
        for n in 0..vertex_count {
            line.clear();
            let read = reader.read_line(&mut line).map_err(|e| e.to_string())?;
            if read == 0 {
                return Err(format!("PLY: EOF at vertex {n} of {vertex_count}"));
            }
            let vals: Vec<&str> = line.split_whitespace().collect();
            if vals.len() <= needed {
                return Err(format!("PLY: vertex {n} has {} columns, need {}", vals.len(), needed + 1));
            }
            let parse_f32 = |i: usize| {
                vals[i]
                    .parse::<f32>()
                    .map_err(|_| format!("PLY: vertex {n} column {i} is not a number: '{}'", vals[i]))
            };
            cloud.points.push([parse_f32(xi)?, parse_f32(yi)?, parse_f32(zi)?]);
            if let Some((r, g, b)) = color_cols {
                let parse_u8 = |i: usize| {
                    vals[i]
                        .parse::<u8>()
                        .map_err(|_| format!("PLY: vertex {n} color column {i} is not 0-255: '{}'", vals[i]))
                };
                cloud.colors.push([parse_u8(r)?, parse_u8(g)?, parse_u8(b)?]);
            }
        }
        Ok(cloud)
    }

    pub fn voxel_downsample(&mut self, voxel_size: f32) {
        if !(voxel_size > 0.0) {
            return;
        }
        let mut voxels: HashMap<(i32, i32, i32), (usize, [f32; 3])> = HashMap::new();

        for (i, p) in self.points.iter().enumerate() {
            let key = (
                (p[0] / voxel_size).floor() as i32,
                (p[1] / voxel_size).floor() as i32,
                (p[2] / voxel_size).floor() as i32,
            );
            voxels.entry(key).or_insert((i, *p));
        }

        let indices: Vec<usize> = voxels.values().map(|(i, _)| *i).collect();
        // Keep per-point attributes aligned; drop any that already were not.
        if self.colors.len() == self.points.len() {
            self.colors = indices.iter().map(|&i| self.colors[i]).collect();
        } else {
            self.colors.clear();
        }
        if self.normals.len() == self.points.len() {
            self.normals = indices.iter().map(|&i| self.normals[i]).collect();
        } else {
            self.normals.clear();
        }
        self.points = indices.iter().map(|&i| self.points[i]).collect();
    }

    pub fn remove_outliers(&mut self, k: usize, std_ratio: f32) {
        // Simplified: remove points far from mean
        if self.points.len() < k {
            return;
        }

        let mean: [f32; 3] = [
            self.points.iter().map(|p| p[0]).sum::<f32>() / self.points.len() as f32,
            self.points.iter().map(|p| p[1]).sum::<f32>() / self.points.len() as f32,
            self.points.iter().map(|p| p[2]).sum::<f32>() / self.points.len() as f32,
        ];

        let distances: Vec<f32> = self
            .points
            .iter()
            .map(|p| {
                ((p[0] - mean[0]).powi(2) + (p[1] - mean[1]).powi(2) + (p[2] - mean[2]).powi(2))
                    .sqrt()
            })
            .collect();

        let mean_dist = distances.iter().sum::<f32>() / distances.len() as f32;
        let std = (distances
            .iter()
            .map(|d| (d - mean_dist).powi(2))
            .sum::<f32>()
            / distances.len() as f32)
            .sqrt();
        let threshold = mean_dist + std_ratio * std;

        let mask: Vec<bool> = distances.iter().map(|d| *d < threshold).collect();
        if self.colors.len() == self.points.len() {
            self.colors = self
                .colors
                .iter()
                .zip(&mask)
                .filter(|(_, &m)| m)
                .map(|(c, _)| *c)
                .collect();
        } else {
            self.colors.clear();
        }
        if self.normals.len() == self.points.len() {
            self.normals = self
                .normals
                .iter()
                .zip(&mask)
                .filter(|(_, &m)| m)
                .map(|(n, _)| *n)
                .collect();
        } else {
            self.normals.clear();
        }
        self.points = self
            .points
            .iter()
            .zip(&mask)
            .filter(|(_, &m)| m)
            .map(|(p, _)| *p)
            .collect();
    }
}
