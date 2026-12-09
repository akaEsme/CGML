pub mod mat4 {

    use std::ops::{Mul, MulAssign};

    use crate::Vec3;

    #[derive(Debug, PartialEq, Clone)]
    pub struct Mat4 {
        pub matrix: [[f32; 4]; 4],
    }

    impl Mat4 {
        ///
        /// The 'new()' function creates a 4x4 matrix, every value is defaulted to 0.
        ///
        pub fn new() -> Mat4 {
            Mat4 {
                matrix: [[0.0; 4]; 4],
            }
        }
        ///
        /// The 'identity()' function created a 4x4 identity matrix. Multiplying
        /// any vector/matrix by the identity matrix returns the original vector/matrix
        ///
        pub fn identity() -> Mat4 {
            let mut result = Mat4::new();

            for i in 0..4 {
                result.matrix[i][i] = 1.0;
            }

            result
        }
        ///
        /// The 'translate()' function translates the matrix by a given vector.
        ///
        pub fn translate(matrix: &Mat4, rhs: &Vec3) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][3] += rhs.x;
            mat.matrix[1][3] += rhs.y;
            mat.matrix[2][3] += rhs.z;

            mat
        }
        ///
        /// The 'scale()' function scales the matrix by a given vector.
        /// Every vector/matrix multiplied by a scaled matrix will scale
        /// the vector/matrix.
        ///
        pub fn scale(matrix: &Mat4, rhs: &Vec3) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] *= rhs.x;
            mat.matrix[1][1] *= rhs.y;
            mat.matrix[2][2] *= rhs.z;

            mat
        }
        ///
        /// The 'rotate_x()' function rotates the matrix around the x axis
        ///
        /* All rotations are wrong. */
        pub fn rotate_x(matrix: &Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[1][1] = angle.cos();
            mat.matrix[2][1] = angle.sin();

            mat.matrix[1][2] = -angle.sin();
            mat.matrix[2][2] = angle.cos();

            mat
        }
        pub fn rotate_y(matrix: &Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] = angle.cos();
            mat.matrix[0][2] = -angle.sin();

            mat.matrix[2][0] = angle.sin();
            mat.matrix[2][2] = angle.cos();

            mat
        }
        pub fn rotate_z(matrix: &Mat4, angle: f32) -> Mat4 {
            let mut mat = matrix.clone();

            mat.matrix[0][0] = angle.cos();
            mat.matrix[1][0] = angle.sin();

            mat.matrix[0][1] = -angle.sin();
            mat.matrix[1][1] = angle.cos();

            mat
        }

        /*
        pub fn apply_to_vec3(&self, vec: &Vec3) -> Vec3 {
            Vec3 {
                x: self.matrix[0][0] * vec.x
                    + self.matrix[0][1] * vec.y
                    + self.matrix[0][2] * vec.z
                    + self.matrix[0][3] * self.matrix[3][3],
                y: self.matrix[1][0] * vec.x
                    + self.matrix[1][1] * vec.y
                    + self.matrix[1][2] * vec.z
                    + self.matrix[1][3] * self.matrix[3][3],
                z: self.matrix[2][0] * vec.x
                    + self.matrix[2][1] * vec.y
                    + self.matrix[2][2] * vec.z
                    + self.matrix[2][3] * self.matrix[3][3],
            }
        }
         */
    }

    impl Mul for Mat4 {
        type Output = Mat4;
        fn mul(self, rhs: Self) -> Self::Output {
            let mut result = Mat4::new();

            for i in 0..4 {
                for j in 0..4 {
                    result.matrix[i][j] += self.matrix[i][j] * rhs.matrix[j][i];
                }
            }

            result
        }
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        use std::f32;

        #[test]
        fn matrix_initialization() {
            let mat_1 = Mat4::new();
            let mat_2 = Mat4::identity();

            assert_eq!(
                mat_1,
                Mat4 {
                    matrix: [[0.0; 4]; 4]
                }
            );
            assert_eq!(
                mat_2,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0]
                    ]
                }
            );
        }

        #[test]
        fn matrix_translation() {
            let matrix = Mat4::identity();
            let translate = Vec3::new(10.0, 20.0, 30.0);
            let translated_matrix_1 = Mat4::translate(&matrix, &translate);

            assert_eq!(
                translated_matrix_1,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 10.0],
                        [0.0, 1.0, 0.0, 20.0],
                        [0.0, 0.0, 1.0, 30.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );

            let translated_matrix_2 = Mat4::translate(&translated_matrix_1, &translate);
            assert_eq!(
                translated_matrix_2,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 20.0],
                        [0.0, 1.0, 0.0, 40.0],
                        [0.0, 0.0, 1.0, 60.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );
        }

        #[test]
        fn matrix_scaling() {
            let matrix = Mat4::identity();
            let scale = Vec3::new(2.0, 2.0, 2.0);

            let scaled_matrix = Mat4::scale(&matrix, &scale);

            assert_eq!(
                scaled_matrix,
                Mat4 {
                    matrix: [
                        [2.0, 0.0, 0.0, 0.0],
                        [0.0, 2.0, 0.0, 0.0],
                        [0.0, 0.0, 2.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );

            let scaled_matrix_1 = Mat4::scale(&scaled_matrix, &scale);
            assert_eq!(
                scaled_matrix_1,
                Mat4 {
                    matrix: [
                        [4.0, 0.0, 0.0, 0.0],
                        [0.0, 4.0, 0.0, 0.0],
                        [0.0, 0.0, 4.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );
        }

        #[test]
        fn matrix_rotations() {
            let mut matrix = Mat4::identity();
            let angle = f32::consts::PI;

            matrix = Mat4::translate(&matrix, &Vec3::new(1.0, 1.0, 1.0));
            matrix = Mat4::rotate_z(&matrix, angle);

            assert_eq!(matrix, Mat4 { matrix: [] })
        }
    }
}
